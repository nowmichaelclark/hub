//! E14: where is the camera when the bear stands in a tunnel or a room?
//!
//!     cargo run --release --bin cave_camera -- 201,202
//!     cargo run --release --bin cave_camera -- named

use bf_worldgen::cave_mesh::CaveWorld;
use bf_worldgen::caves::{EdgeKind, NodeKind};
use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::camera::{add, direction, dot, mul, Camera, Mesh, Rules, P3};
use lab::ways::World;

/// All looks from one place: 24 directions at three pitches.
#[derive(Default, Clone, Copy)]
struct Seen {
    looks: u32,
    rock: u32,
    under: u32,
    touch: u32,
    hidden: u32,
    turned: u32,
    taken: u32,
    blocked: u32,
    near: f32,
    /// Looks at the wall that the bear hangs on: the camera is on the side of the air.
    at_wall: u32,
    at_wall_hidden: u32,
    at_wall_turned: u32,
}

fn look(c: &Camera, feet: P3, wall: Option<P3>) -> Seen {
    let mut s = Seen { near: f32::INFINITY, ..Default::default() };
    for pitch in [-20f32, 10.0, 45.0] {
        for k in 0..24 {
            let shot = c.rest(feet, k as f32 / 24.0 * std::f32::consts::TAU, pitch.to_radians());
            s.looks += 1;
            s.rock += shot.in_rock() as u32;
            s.under += (shot.under > 0.0) as u32;
            s.touch += shot.touch as u32;
            s.hidden += (shot.shown < 0.5) as u32;
            s.turned += (shot.swing.abs() > 5.0 || shot.lift.abs() > 5.0) as u32;
            s.taken += shot.taken() as u32;
            s.blocked += shot.blocked as u32;
            s.near = s.near.min(shot.distance);
            if wall.is_some_and(|n| dot(direction(k as f32 / 24.0 * std::f32::consts::TAU, 0.0), n) > 0.25) {
                s.at_wall += 1;
                s.at_wall_hidden += (shot.shown < 0.5) as u32;
                s.at_wall_turned += (shot.swing.abs() > 5.0 || shot.lift.abs() > 5.0) as u32;
            }
        }
    }
    s
}

fn text(s: &Seen) -> String {
    format!(
        "rock {} (under {}, touch {}) hidden {} turned {} taken {} blocked {} of {}, nearest {:.2} m; at the wall {} hidden {} turned {}",
        s.rock, s.under, s.touch, s.hidden, s.turned, s.taken, s.blocked, s.looks, s.near, s.at_wall, s.at_wall_hidden, s.at_wall_turned
    )
}

/// A place to stand under `p`: flat enough, and wide enough for the bear.
fn stand(c: &Camera, p: P3) -> Option<P3> {
    let (caves, ground) = (&c.world.caves, &c.world.ground);
    if caves.air_value(ground, p) <= 0.0 || !caves.in_cave(ground, p) || ground.sample_world(p[0], p[2]) < p[1] + 1.5 {
        return None;
    }
    let y = c.floor_at(p);
    if !y.is_finite() || p[1] - y > 20.0 {
        return None;
    }
    let mut feet = [p[0], y + 0.02, p[2]];
    // The mesh is the floor of the bear.
    if let Some(d) = c.mesh.ray(add(feet, [0.0, 0.4, 0.0]), add(feet, [0.0, -0.6, 0.0])) {
        feet[1] += 0.4 - d;
    }
    let at = |dx: f32, dz: f32| c.floor_at([feet[0] + dx, feet[1] + 0.3, feet[2] + dz]);
    let (gx, gz) = (at(0.2, 0.0) - at(-0.2, 0.0), at(0.0, 0.2) - at(0.0, -0.2));
    if (gx.hypot(gz) / 0.4).atan().to_degrees() > 50.0 {
        return None;
    }
    // On a slope the capsule stands a little higher.
    (0..4).map(|k| add(feet, [0.0, k as f32 * 0.03, 0.0])).find(|f| (0..3).all(|k| c.mesh.distance(add(*f, [0.0, 0.12 + 0.085 * k as f32, 0.0])).0 >= 0.10))
}

/// The bear beside the nearest wall, on the floor.
fn beside(c: &Camera, feet: P3) -> Option<P3> {
    let mid = add(feet, [0.0, 0.2, 0.0]);
    let (d, way) = nearest_wall(c, mid)?;
    let p = add(mid, mul(way, d - 0.13));
    stand(c, add(p, [0.0, 0.2, 0.0]))
}

/// The bear on the wall, 1.2 m over the floor, as the climb holds it.
fn on_wall(c: &Camera, feet: P3) -> Option<(P3, P3)> {
    let mid = add(feet, [0.0, 1.2, 0.0]);
    let (_, way) = nearest_wall(c, mid)?;
    let (d, n) = c.mesh.face(mid, add(mid, mul(way, 6.0)))?;
    let deg = n[1].clamp(-1.0, 1.0).acos().to_degrees();
    (50.0..=110.0).contains(&deg).then(|| (add(add(add(mid, mul(way, d)), mul(n, 0.12)), [0.0, -0.2, 0.0]), n))
}

fn nearest_wall(c: &Camera, p: P3) -> Option<(f32, P3)> {
    (0..16)
        .filter_map(|k| {
            let way = direction(k as f32 / 16.0 * std::f32::consts::TAU, 0.0);
            c.mesh.ray(p, add(p, mul(way, 6.0))).map(|d| (d, way))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

fn main() {
    let base = Base::default();
    // Only the bear on a wall.
    let walls = std::env::args().nth(2).is_some_and(|a| a == "walls");
    let named = std::env::args().nth(1).is_some_and(|a| a == "named");
    let world = |r: &ZoneRecipe| {
        let g = game_zone_of(r);
        let w = CaveWorld::new(g.caves.clone(), g.zone.heights.clone(), g.zone.ground_colours());
        let m = Mesh::new(&World::cave_triangles(&w));
        (w, m)
    };
    if named {
        for (what, r, p) in [
            ("plain 1", ZoneRecipe::plain(1, &base), [-221.5, 55.0, -371.5]),
            ("plain 7", ZoneRecipe::plain(7, &base), [240.0, 102.4, -209.5]),
            ("seeded 29", ZoneRecipe::seeded(29, 0, 0, &base), [272.9, -206.6, 150.7]),
            ("plain 12", ZoneRecipe::plain(12, &base), [238.3, 148.1, 304.4]),
        ] {
            let (w, m) = world(&r);
            let c = Camera { world: &w, mesh: &m, rules: Rules::default() };
            let feet = [p[0], c.floor_at(add(p, [0.0, 0.1, 0.0])).max(p[1] - 1.0), p[2]];
            println!("{what}: air {:.2} at the point, floor {:.2}; {}", w.caves.air_value(&w.ground, p), feet[1], text(&look(&c, feet, None)));
        }
        return;
    }
    for seed in lab::seeds(&[201]) {
        let (w, m) = world(&ZoneRecipe::seeded(seed, 0, 0, &base));
        let c = Camera { world: &w, mesh: &m, rules: Rules::default() };
        // The widest rooms, as the game's own check has them.
        let mut rooms: Vec<(f32, P3)> = w.caves.systems.iter().flat_map(|s| &s.nodes)
            .filter(|n| n.kind == NodeKind::Chamber && n.pos[0].hypot(n.pos[2]) < 600.0)
            .map(|n| (n.radius_m, [n.pos[0], n.floor_y + 2.0, n.pos[2]]))
            .collect();
        rooms.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (r, p) in rooms.iter().take(4) {
            if let Some(feet) = stand(&c, *p) {
                println!("{seed} room {r:.1} | {}", text(&look(&c, feet, None)));
            }
        }
        for (si, s) in w.caves.systems.iter().enumerate() {
            for (ei, e) in s.edges.iter().enumerate().filter(|(_, e)| e.kind == EdgeKind::Tunnel) {
                // Every 6 m, and the narrowest place of the plan.
                let mut at = Vec::new();
                let mut next = 3.0f32;
                let mut along = 0.0f32;
                let thin = e.radii.iter().enumerate().min_by(|a, b| a.1.total_cmp(b.1)).map(|a| a.0);
                for k in 1..e.path.len() {
                    let (a, b) = (e.path[k - 1], e.path[k]);
                    let l = lab::camera::len(lab::camera::sub(b, a));
                    while next <= along + l {
                        let t = (next - along) / l.max(1e-6);
                        at.push((std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t), e.radii[k - 1] + (e.radii[k] - e.radii[k - 1]) * t, false));
                        next += 6.0;
                    }
                    along += l;
                }
                if let Some(k) = thin {
                    at.push((e.path[k], e.radii[k], true));
                }
                for (k, (p, r, thin)) in at.into_iter().enumerate() {
                    let Some(feet) = stand(&c, p) else {
                        println!("{seed} none {si} {ei} {r:.2}");
                        continue;
                    };
                    let high = w.caves.ray_hit(&w.ground, add(feet, [0.0, 0.3, 0.0]), [0.0, 1.0, 0.0], 30.0).unwrap_or(30.0) + 0.3;
                    let say = |what: &str, feet: P3, wall: Option<P3>| {
                        let q = look(&c, feet, wall);
                        println!("{seed} {what} {si} {ei} {:?} {r:.2} high {high:.2} at {:.2} {:.2} {:.2} | {}", s.kind, feet[0], feet[1], feet[2], text(&q));
                    };
                    if !walls {
                        say(if thin { "thin" } else { "way" }, feet, None);
                    }
                    // At a wall and on it: at every third place, and at the narrowest.
                    if thin || k % 3 == 0 {
                        if let Some(f) = beside(&c, feet).filter(|_| !walls) {
                            say("wall", f, None);
                        }
                        if let Some((f, n)) = on_wall(&c, feet) {
                            say("climb", f, Some(n));
                        }
                    }
                }
            }
        }
    }
}
