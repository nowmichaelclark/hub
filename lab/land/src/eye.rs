//! Pictures from the height of the bear, with no game: triangles into a depth
//! buffer, a low sun with shadows, and the haze of the world. The ground has the
//! game's own mesh of 1 m near the eye, and its own colours.

use bf_worldgen::looks::LookParams;
use bf_worldgen::props::{pebble_mesh, rock_mesh, shrub_mesh, MeshData};
use bf_worldgen::scatter::{Class, Instance, ScatterParams};
use bf_worldgen::Zone;

pub type V3 = [f32; 3];

pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn mul(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn norm(a: V3) -> V3 {
    mul(a, 1.0 / dot(a, a).sqrt().max(1e-9))
}

/// A camera that writes depth, and the color and the way of each surface.
struct Cam {
    w: usize,
    h: usize,
    eye: V3,
    axes: [V3; 3],
    /// The scale of the picture. 0: straight rays (the sun).
    f: f32,
    wide: f32,
    z: Vec<f32>,
    c: Vec<V3>,
    n: Vec<V3>,
}

impl Cam {
    fn new(w: usize, h: usize, eye: V3, ahead: V3, f: f32, wide: f32) -> Self {
        let right = norm(cross(ahead, [0.0, 1.0, 0.0]));
        let up = cross(right, ahead);
        Self {
            w,
            h,
            eye,
            axes: [right, up, ahead],
            f,
            wide,
            z: vec![f32::MAX; w * h],
            c: vec![[0.0; 3]; w * h],
            n: vec![[0.0; 3]; w * h],
        }
    }

    fn see(&self, p: V3) -> V3 {
        let d = sub(p, self.eye);
        self.axes.map(|a| dot(a, d))
    }

    /// The pixel of a place that `see` gave.
    fn put(&self, q: V3) -> [f32; 2] {
        let k = if self.f > 0.0 {
            self.f * self.h as f32 / q[2]
        } else {
            self.w as f32 / self.wide
        };
        [self.w as f32 * 0.5 + q[0] * k, self.h as f32 * 0.5 - q[1] * k]
    }

    fn triangle(&mut self, p: [V3; 3], c: [V3; 3], n: [V3; 3]) {
        const NEAR: f32 = 0.05;
        let q = p.map(|p| self.see(p));
        if self.f <= 0.0 {
            return self.fill(q, c, n);
        }
        let inside: Vec<usize> = (0..3).filter(|i| q[*i][2] > NEAR).collect();
        if inside.len() == 3 {
            return self.fill(q, c, n);
        }
        // Cut at the near plane.
        let mut poly: Vec<(V3, V3, V3)> = Vec::new();
        for i in 0..3 {
            let j = (i + 1) % 3;
            if q[i][2] > NEAR {
                poly.push((q[i], n[i], c[i]));
            }
            if (q[i][2] > NEAR) != (q[j][2] > NEAR) {
                let t = (NEAR - q[i][2]) / (q[j][2] - q[i][2]);
                poly.push((
                    add(q[i], mul(sub(q[j], q[i]), t)),
                    add(n[i], mul(sub(n[j], n[i]), t)),
                    add(c[i], mul(sub(c[j], c[i]), t)),
                ));
            }
        }
        for i in 1..poly.len().saturating_sub(1) {
            self.fill(
                [poly[0].0, poly[i].0, poly[i + 1].0],
                [poly[0].2, poly[i].2, poly[i + 1].2],
                [poly[0].1, poly[i].1, poly[i + 1].1],
            );
        }
    }

    fn fill(&mut self, q: [V3; 3], c: [V3; 3], n: [V3; 3]) {
        let s = q.map(|q| self.put(q));
        let area = (s[1][0] - s[0][0]) * (s[2][1] - s[0][1])
            - (s[2][0] - s[0][0]) * (s[1][1] - s[0][1]);
        if area.abs() < 1e-9 {
            return;
        }
        let lo = |k: usize| s.iter().map(|s| s[k]).fold(f32::MAX, f32::min);
        let hi = |k: usize| s.iter().map(|s| s[k]).fold(f32::MIN, f32::max);
        let (x0, x1) = (lo(0).floor().max(0.0), hi(0).ceil().min(self.w as f32));
        let (y0, y1) = (lo(1).floor().max(0.0), hi(1).ceil().min(self.h as f32));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let iz = q.map(|q| if self.f > 0.0 { 1.0 / q[2] } else { q[2] });
        for y in y0 as usize..y1 as usize {
            for x in x0 as usize..x1 as usize {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let e = |a: usize, b: usize| {
                    ((s[b][0] - s[a][0]) * (py - s[a][1]) - (px - s[a][0]) * (s[b][1] - s[a][1]))
                        / area
                };
                let (u, v, w) = (e(1, 2), e(2, 0), e(0, 1));
                if u < 0.0 || v < 0.0 || w < 0.0 {
                    continue;
                }
                let k = u * iz[0] + v * iz[1] + w * iz[2];
                let (z, [u, v, w]) = if self.f > 0.0 {
                    (1.0 / k, [u * iz[0] / k, v * iz[1] / k, w * iz[2] / k])
                } else {
                    (k, [u, v, w])
                };
                let at = y * self.w + x;
                if z < self.z[at] {
                    self.z[at] = z;
                    self.c[at] = add(add(mul(c[0], u), mul(c[1], v)), mul(c[2], w));
                    self.n[at] = add(add(mul(n[0], u), mul(n[1], v)), mul(n[2], w));
                }
            }
        }
    }
}

/// One thing to draw.
pub struct Tri {
    pub p: [V3; 3],
    pub c: [V3; 3],
    pub n: [V3; 3],
}

fn turn(i: &Instance, p: V3) -> V3 {
    // As the game: first the size, then the leans on Z and X, then the turn.
    let p = [p[0] * i.scale[0], p[1] * i.scale[1], p[2] * i.scale[2]];
    let (s, c) = i.tilt[1].sin_cos();
    let p = [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]];
    let (s, c) = i.tilt[0].sin_cos();
    let p = [p[0], c * p[1] - s * p[2], s * p[1] + c * p[2]];
    let (s, c) = i.yaw.sin_cos();
    add(i.pos, [c * p[0] + s * p[2], p[1], -s * p[0] + c * p[2]])
}

/// The triangles of the props of a class.
pub fn props(list: &[Instance], class: Class, params: &ScatterParams, out: &mut Vec<Tri>) {
    let meshes: Vec<MeshData> = (0..2u8)
        .map(|v| match class {
            Class::Rock => match &params.stones[usize::from(v)] {
                Some(s) => bf_worldgen::stones::stone_mesh(s),
                None => rock_mesh(v),
            },
            Class::Pebble => pebble_mesh(0),
            Class::Shrub => match &params.plants[usize::from(v)] {
                Some(p) => bf_worldgen::plants::plant_mesh(p),
                None => shrub_mesh(v),
            },
            Class::Reed => match &params.reeds[usize::from(v)] {
                Some(p) => bf_worldgen::plants::plant_mesh(p),
                None => MeshData::default(),
            },
        })
        .collect();
    let mix = |t: [V3; 2], k: f32| [0, 1, 2].map(|i| t[0][i] + (t[1][i] - t[0][i]) * k);
    for i in list {
        let m = &meshes[usize::from(i.variant).min(1)];
        let own = match class {
            Class::Rock => mix(params.rock_tones, i.tone),
            Class::Pebble => mix(params.pebble_tones, i.tone),
            Class::Shrub if params.plants[usize::from(i.variant) % 2].is_none() => {
                [0.33, 0.27, 0.21]
            }
            _ => [1.0; 3],
        };
        for t in 0..m.triangle_count() {
            let p = [0, 1, 2].map(|k| turn(i, m.positions[3 * t + k]));
            let c = m.colours[3 * t];
            let n = norm(cross(sub(p[2], p[0]), sub(p[1], p[0])));
            out.push(Tri {
                p,
                c: [[0, 1, 2].map(|k| own[k] * i.shade * c[k]); 3],
                n: [n; 3],
            });
        }
    }
}

pub struct View {
    pub x: f32,
    pub z: f32,
    /// As the game: 0 looks to -Z, 90 to -X.
    pub yaw: f32,
    pub pitch: f32,
    /// The eye over the ground, or over the water.
    pub up: f32,
}

/// Draws a zone with its props. The colors are the ones of `ground_colours_in`.
pub fn picture(
    zone: &Zone,
    looks: &LookParams,
    colours: &[[u8; 3]],
    things: &[Tri],
    view: &View,
    w: usize,
    h: usize,
) -> Vec<[u8; 3]> {
    const FINE: usize = 2;
    let hm = &zone.heights;
    let half = hm.size as f32 * 0.5;
    let (sy, cy) = view.yaw.to_radians().sin_cos();
    let (sp, cp) = view.pitch.to_radians().sin_cos();
    let ahead = [-sy * cp, sp, -cy * cp];
    let ground = hm.sample_world(view.x, view.z);
    let level = zone.water.at(hm, view.x, view.z).map_or(ground, |w| w.level.max(ground));
    let eye = [view.x, level + view.up, view.z];
    let mut cam = Cam::new(w * FINE, h * FINE, eye, ahead, 0.62, 0.0);
    // The sun stands 34 degrees high, over the right shoulder.
    let a = (view.yaw + 128.0).to_radians();
    let to_sun = norm([-a.sin() * 0.83, 0.56, -a.cos() * 0.83]);
    const SHADE: usize = 3072;
    const WIDE: f32 = 180.0;
    let mid = add(eye, mul([ahead[0], 0.0, ahead[2]], 70.0));
    let from = add(mid, mul(to_sun, 700.0));
    let mut sun = Cam::new(SHADE, SHADE, from, mul(to_sun, -1.0), 0.0, WIDE);

    let node = |x: usize, z: usize| {
        [
            (x as f32 - half) * hm.spacing,
            hm.data[z * hm.size + x],
            (z as f32 - half) * hm.spacing,
        ]
    };
    let slope = |x: usize, z: usize, s: usize| {
        let g = |a: isize, b: isize| {
            hm.get(x as isize + a * s as isize, z as isize + b * s as isize)
        };
        let k = 0.5 / (s as f32 * hm.spacing);
        norm([(g(-1, 0) - g(1, 0)) * k, 1.0, (g(0, -1) - g(0, 1)) * k])
    };
    // Rings of ground, coarser with the distance.
    const TILE: usize = 32;
    for tz in 0..hm.size / TILE {
        for tx in 0..hm.size / TILE {
            let m = node(tx * TILE + TILE / 2, tz * TILE + TILE / 2);
            let d = (m[0] - eye[0]).hypot(m[2] - eye[2]);
            let front = (m[0] - eye[0]) * ahead[0] + (m[2] - eye[2]) * ahead[2];
            let step = match d {
                d if d < 150.0 => 1,
                d if d < 330.0 => 2,
                d if d < 700.0 => 4,
                _ => 8,
            };
            let seen = front > -40.0;
            for j in (0..TILE).step_by(step) {
                for i in (0..TILE).step_by(step) {
                    let (x, z) = (tx * TILE + i, tz * TILE + j);
                    let (x1, z1) = ((x + step).min(hm.size - 1), (z + step).min(hm.size - 1));
                    if x1 == x || z1 == z {
                        continue;
                    }
                    let p = [node(x, z), node(x1, z), node(x, z1), node(x1, z1)];
                    let col = |x: usize, z: usize| {
                        let c = colours[z * hm.size + x];
                        [0, 1, 2].map(|k| f32::from(c[k]) / 255.0)
                    };
                    let c = [col(x, z), col(x1, z), col(x, z1), col(x1, z1)];
                    let n = [
                        slope(x, z, step),
                        slope(x1, z, step),
                        slope(x, z1, step),
                        slope(x1, z1, step),
                    ];
                    for t in [[0, 2, 1], [1, 2, 3]] {
                        if seen {
                            cam.triangle(t.map(|k| p[k]), t.map(|k| c[k]), t.map(|k| n[k]));
                        }
                        if d < 260.0 {
                            sun.triangle(t.map(|k| p[k]), t.map(|k| c[k]), t.map(|k| n[k]));
                        }
                    }
                }
            }
        }
    }
    for t in things {
        cam.triangle(t.p, t.c, t.n);
        sun.triangle(t.p, t.c, t.n);
    }

    let haze = looks.haze;
    let lin = |c: V3| c.map(|v| v.max(0.0).powf(2.2));
    let (haze_l, sky_l) = (lin(haze), lin(looks.sky_top));
    let far = 0.0011 * looks.fog_scale * looks.clear;
    let big = (w * FINE, h * FINE);
    let mut sum = vec![[0.0f32; 3]; w * h];
    for y in 0..big.1 {
        for x in 0..big.0 {
            let at = y * big.0 + x;
            let k = 1.0 / (cam.f * big.1 as f32);
            let ray = add(
                cam.axes[2],
                add(
                    mul(cam.axes[0], (x as f32 + 0.5 - big.0 as f32 * 0.5) * k),
                    mul(cam.axes[1], (big.1 as f32 * 0.5 - y as f32 - 0.5) * k),
                ),
            );
            let long = dot(ray, ray).sqrt();
            let z = cam.z[at];
            let up = (ray[1] / long).clamp(0.0, 1.0);
            let sky = add(mul(haze_l, 1.0 - up.sqrt()), mul(sky_l, up.sqrt()));
            let mut c = sky;
            let mut dist = 4000.0;
            if z < f32::MAX {
                dist = z * long;
                let p = add(eye, mul(ray, z));
                let n = norm(cam.n[at]);
                let q = sun.see(add(p, mul(n, 0.12)));
                let s = sun.put(q);
                let mut lit = 0.0;
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)] {
                    let (a, b) = (s[0] as i32 + dx, s[1] as i32 + dy);
                    if a < 0 || b < 0 || a >= SHADE as i32 || b >= SHADE as i32 {
                        lit += 0.2;
                    } else if sun.z[b as usize * SHADE + a as usize] > q[2] - 0.1 {
                        lit += 0.2;
                    }
                }
                let day = dot(n, to_sun).max(0.0) * lit * 1.05;
                // A little grain, so that the ground has a scale.
                let g = |m: f32, s: u32| {
                    bf_worldgen::noise::gradient_noise(p[0] / m, (p[2] + 0.7 * p[1]) / m, s).value
                };
                let near = (1.0 - dist / 60.0).max(0.0);
                let grain = 1.0 + 0.10 * g(2.3, 1) + near * (0.12 * g(0.4, 2) + 0.10 * g(0.11, 3));
                let base = mul(lin(cam.c[at]), grain);
                let amb = 0.40 + 0.25 * n[1];
                c = [0, 1, 2].map(|k| {
                    base[k] * (day * [1.0, 0.94, 0.84][k] + amb * (0.6 + 0.4 * sky_l[k]))
                });
            }
            // The water is a level sheet: the haze shows in it.
            if ray[1] < 0.0 {
                let mut t = 0.5;
                while t < dist.min(500.0) {
                    let p = add(eye, mul(ray, t / long));
                    if let Some(l) = zone.water.at(hm, p[0], p[2]) {
                        if p[1] < l.level {
                            let k = 0.55 + 0.35 * (1.0 + ray[1] / long).powi(4);
                            c = add(mul(c, 1.0 - k), mul(mul(haze_l, 0.62), k));
                            dist = t;
                            break;
                        }
                    }
                    t += 0.4 + t * 0.03;
                }
            }
            if z < f32::MAX {
                let k = 1.0 - (-dist * far).exp();
                c = add(mul(c, 1.0 - k), mul(haze_l, k));
            }
            let o = &mut sum[(y / FINE) * w + x / FINE];
            *o = add(*o, mul(c, 1.0 / (FINE * FINE) as f32));
        }
    }
    sum.iter()
        .map(|c| c.map(|v| (v.max(0.0).powf(1.0 / 2.2) * 255.0).min(255.0) as u8))
        .collect()
}

pub fn save(path: &str, w: usize, rows: &[u8]) {
    let h = rows.len() / 3 / w;
    image::save_buffer(path, rows, w as u32, h as u32, image::ColorType::Rgb8).unwrap();
}
