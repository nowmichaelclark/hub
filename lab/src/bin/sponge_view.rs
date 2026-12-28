//! E15: what the player sees in a sponge room: today, more rock with the
//! pattern, more rock with noise. One row for each place.
//!
//!     cargo run --release --bin sponge_view -- 7 out.png [part of rock] [places] [small]
//!
//! With `small` (E33) the holes have 0.4 of their size, for a part of 0.26. Needs patch 15.

use bf_worldgen::cave_mesh::CaveWorld;
use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::camera::{add, direction, dot, len, mul, stand, sub, Camera, Mesh, Rules, P3};
use lab::ways::World;

const W: usize = 480;
const H: usize = 270;

fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn shade(w: &CaveWorld, at: P3, dir: P3, feet: P3) -> f32 {
    let caves = &w.caves;
    // The bear: a small ball, for the size.
    let head = add(feet, [0.0, 0.25, 0.0]);
    let o = sub(at, head);
    let (b, c) = (dot(o, dir), dot(o, o) - 0.15 * 0.15);
    let bear = (b * b - c >= 0.0 && -b > 0.0).then(|| -b - (b * b - c).sqrt());
    let far = caves.ray_hit(&w.ground, at, dir, 90.0);
    if let Some(d) = bear.filter(|d| far.is_none_or(|f| *d < f)) {
        let n = mul(sub(add(at, mul(dir, d)), head), 1.0 / 0.15);
        return 0.75 + 0.25 * n[1];
    }
    let Some(d) = far else { return 0.0 };
    let p = add(at, mul(dir, d - 0.02));
    let v = |q: P3| caves.air_value(&w.ground, q);
    let e = 0.25;
    let g: P3 = std::array::from_fn(|a| {
        let mut q = p;
        q[a] += e;
        let hi = v(q);
        q[a] -= 2.0 * e;
        hi - v(q)
    });
    let n = mul(g, 1.0 / len(g).max(1e-6));
    // Light from the camera and a little from above; corners are darker.
    let open = (v(add(p, mul(n, 1.5))) / 1.5).clamp(0.0, 1.0);
    let face = (-dot(n, dir)).max(0.0);
    let light = 0.55 * face + 0.25 * (0.5 + 0.5 * n[1]) + 0.2 * (n[0] * 0.6 + n[2] * 0.3).max(0.0);
    let fog = (-d / 38.0).exp();
    (light * (0.45 + 0.55 * open) * fog + 0.10 * (1.0 - fog)).clamp(0.0, 1.0)
}

fn main() {
    let arg = |k: usize| std::env::args().nth(k);
    let seed: u32 = arg(1).expect("a seed").parse().expect("a number");
    let most: f32 = arg(3).map_or(0.45, |a| a.parse().expect("a part"));
    let rows: usize = arg(4).map_or(3, |a| a.parse().expect("a number"));
    let small = arg(5).is_some_and(|a| a == "small");
    let kinds: Vec<(CaveWorld, Mesh)> = [(0.0, false), (most, false), (most, true)]
        .iter()
        .map(|(rock, noise)| {
            let mut r = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
            r.caves.forms.sponge_chance = 1.0;
            r.caves.forms.sponge_rock = *rock;
            r.caves.forms.sponge_noise = *noise;
            r.caves.forms.sponge_small = small;
            let g = game_zone_of(&r);
            let w = CaveWorld::new(g.caves.clone(), g.zone.heights.clone(), g.zone.ground_colours());
            let m = Mesh::new(&World::cave_triangles(&w));
            (w, m)
        })
        .collect();
    let c = kinds[0].0.caves.systems.iter().flat_map(|s| s.extra.rooms.iter().filter(|r| r.kind.name() == "sponge").map(|r| s.nodes[r.node])).next().expect("a sponge room");
    let mut out = vec![0.0f32; W * 3 * H * rows];
    let mut row = 0;
    for k in 0..400u64 {
        if row == rows {
            break;
        }
        let mut rng = lab::Rng(u64::from(seed) << 24 | k);
        let (a, r) = (rng.unit() as f32 * std::f32::consts::TAU, rng.unit().sqrt() as f32 * 0.5 * c.radius_m + 0.3 * c.radius_m);
        let p = [c.pos[0] + r * a.cos(), c.floor_y + 1.2, c.pos[2] + r * a.sin()];
        let cams: Vec<Camera> = kinds.iter().map(|(w, m)| Camera { world: w, mesh: m, rules: Rules::default() }).collect();
        // A place that is free in all three, with the full distance behind.
        // The player looks to the middle of the room, or a little past it.
        let yaw = a + (rng.unit() as f32 - 0.5) * 1.2;
        let shots: Vec<_> = cams.iter().filter_map(|c| stand(c, p).map(|f| (f, c.rest(f, yaw, -0.05)))).collect();
        if shots.len() < 3 || shots.iter().any(|s| s.1.distance < 1.5) {
            continue;
        }
        for (i, (feet, s)) in shots.iter().enumerate() {
            let ahead = s.ahead;
            let right = cross(ahead, [0.0, 1.0, 0.0]);
            let right = mul(right, 1.0 / len(right));
            let up = cross(right, ahead);
            let t = (37.5f32).to_radians().tan();
            for y in 0..H {
                for x in 0..W {
                    let u = ((x as f32 + 0.5) / W as f32 * 2.0 - 1.0) * t * 16.0 / 9.0;
                    let v = (1.0 - (y as f32 + 0.5) / H as f32 * 2.0) * t;
                    let d = add(ahead, add(mul(right, u), mul(up, v)));
                    out[((row * H + y) * 3 + i) * W + x] = shade(&kinds[i].0, s.at, mul(d, 1.0 / len(d)), *feet).powf(0.6);
                }
            }
        }
        println!("{seed} row {row}: {:.0} {:.0} {:.0}, look {:.0}", p[0], p[1], p[2], (direction(yaw, 0.0)[0]).atan2(direction(yaw, 0.0)[2]).to_degrees());
        row += 1;
    }
    lab::gray(&arg(2).expect("a file"), W * 3, &out, 0.0, 1.0);
}
