//! E23: a picture inside a great hall, of the longest row of stones under a
//! tunnel. `cargo run --release --bin hall_view 101 /tmp/hall.png`
//! The orange ball is 1.2 m wide, about as large as the bear.

use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use rayon::prelude::*;

const W: usize = 960;
const H: usize = 600;

fn main() {
    let seed: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let g = game_zone_of(&ZoneRecipe::plain(seed, &Base::default()));
    let c = &g.caves;
    // The stones of one row stand one after the other in the list.
    let mut best: Vec<[f32; 4]> = Vec::new();
    for s in &c.systems {
        let mut row: Vec<[f32; 4]> = Vec::new();
        for r in &s.rocks {
            let stone = r.path.len() == 2 && (r.radii[0] - r.radii[1] - 0.22 * (r.path[1][1] - r.path[0][1])).abs() < 1e-3;
            let p = [r.path[r.path.len() - 1][0], r.path[r.path.len() - 1][1], r.path[r.path.len() - 1][2], r.path[0][1]];
            if !stone || row.last().is_some_and(|q| (p[0] - q[0]).hypot(p[2] - q[2]) > 12.0) {
                row.clear();
            }
            if stone {
                row.push(p);
                if row.len() > best.len() { best = row.clone() }
            }
        }
    }
    let (first, last) = (best[0], best[best.len() - 1]);
    println!("seed {seed}: {} stones in a row, from {:.0} m to {:.0} m over the foot", best.len(), first[1] - last[3], last[1] - last[3]);
    let mid = [(first[0] + last[0]) / 2.0, (first[1] + last[3]) / 2.0, (first[2] + last[2]) / 2.0];
    let d = [last[0] - first[0], last[2] - first[2]];
    let l = d[0].hypot(d[1]).max(1.0);
    let back = (first[1] - last[3]).max(l) * 1.1 + 12.0;
    // The place in the air that sees the most tops, not from the ends.
    let clear = |a: [f32; 3], b: [f32; 3]| {
        let l = (b[0] - a[0]).hypot(b[2] - a[2]).hypot(b[1] - a[1]);
        (0..l as usize).all(|k| c.cave_value([0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k as f32 / l)) < 0.0)
    };
    let mut eye = (f32::MIN, mid);
    for a in (0..24).map(|k| k as f32 * std::f32::consts::TAU / 24.0) {
        for (far, up) in [(0.5, 0.1), (0.75, 0.1), (1.0, 0.1), (0.5, 0.35), (0.75, 0.35), (1.0, 0.35)] {
            let e = [mid[0] + a.cos() * back * far, mid[1] + back * up, mid[2] + a.sin() * back * far];
            if c.cave_value(e) > -1.5 { continue }
            let seen = best.iter().filter(|p| clear(e, [p[0], p[1] + 1.5, p[2]])).count() as f32 / best.len() as f32;
            let side = (a.cos() * d[1] / l - a.sin() * d[0] / l).abs();
            let good = seen + 0.4 * side + 0.2 * far;
            if good > eye.0 { eye = (good, e) }
        }
    }
    let eye = eye.1;
    let norm = |v: [f32; 3]| { let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(); v.map(|x| x / l) };
    let f = norm([mid[0] - eye[0], mid[1] - eye[1], mid[2] - eye[2]]);
    let r = norm([-f[2], 0.0, f[0]]);
    let u = [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]];
    let bear = best.get(best.len() / 2).map(|p| [p[0], p[1] + 0.8, p[2]]).unwrap();
    let mut img = vec![0u8; W * H * 3];
    img.par_chunks_mut(3).enumerate().for_each(|(i, px)| {
        let (x, y) = ((i % W) as f32 / H as f32 * 2.0 - W as f32 / H as f32, 1.0 - (i / W) as f32 / H as f32 * 2.0);
        let v = norm([0, 1, 2].map(|k| f[k] + 0.75 * (x * r[k] + y * u[k])));
        let mut t = 0.2;
        let at = |t: f32| [0, 1, 2].map(|k| eye[k] + v[k] * t);
        let ball = |p: [f32; 3]| ((p[0] - bear[0]).powi(2) + (p[1] - bear[1]).powi(2) + (p[2] - bear[2]).powi(2)).sqrt() - 0.6;
        let mut hit = false;
        let mut orange = false;
        for _ in 0..600 {
            let p = at(t);
            let (a, b) = (-c.cave_value(p), ball(p));
            if a < 0.03 || b < 0.03 { hit = true; orange = b < a; break }
            t += (a.min(b) * 0.6).clamp(0.05, 2.0);
            if t > 300.0 { break }
        }
        let mut col = [14.0, 16.0, 22.0];
        if hit {
            let p = at(t);
            let e = 0.15;
            let val = |q: [f32; 3]| if orange { ball(q) } else { -c.cave_value(q) };
            let n = norm([0, 1, 2].map(|k| { let (mut a, mut b) = (p, p); a[k] += e; b[k] -= e; val(a) - val(b) }));
            let light = norm([0.35 * r[0] - f[0] * 0.4, 0.8, 0.35 * r[2] - f[2] * 0.4]);
            let sun = (n[0] * light[0] + n[1] * light[1] + n[2] * light[2]).max(0.0);
            let lamp = -(n[0] * v[0] + n[1] * v[1] + n[2] * v[2]).min(0.0);
            // Air near the rock: dark in the corners.
            let open = (-c.cave_value([0, 1, 2].map(|k| p[k] + n[k] * 1.5)) / 1.5).clamp(0.0, 1.0);
            let b = (0.12 + 0.75 * sun + 0.3 * lamp) * (0.45 + 0.55 * open);
            let base = if orange { [255.0, 140.0, 30.0] } else { [196.0, 180.0, 158.0] };
            let fog = (-t / 220.0f32).exp();
            col = [0, 1, 2].map(|k| base[k] * b * fog + [60.0, 70.0, 88.0][k] * (1.0 - fog));
        }
        for k in 0..3 { px[k] = (col[k].clamp(0.0, 255.0) / 255.0).powf(0.8).mul_add(255.0, 0.0) as u8 }
    });
    image::save_buffer(std::env::args().nth(2).unwrap(), &img, W as u32, H as u32, image::ColorType::Rgb8).unwrap();
}
