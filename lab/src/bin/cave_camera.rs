//! E14: where is the camera when the bear stands in a tunnel or a room?
//!
//!     cargo run --release --bin cave_camera -- 201,202
//!     cargo run --release --bin cave_camera -- named

use bf_worldgen::cave_mesh::CaveWorld;
use bf_worldgen::caves::{EdgeKind, NodeKind};
use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::camera::{add, direction, look, mul, stand, Camera, Mesh, Rules, P3};
use lab::ways::World;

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
            println!("{what}: air {:.2} at the point, floor {:.2}; {}", w.caves.air_value(&w.ground, p), feet[1], look(&c, feet, None));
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
                println!("{seed} room {r:.1} | {}", look(&c, feet, None));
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
                        println!("{seed} {what} {si} {ei} {:?} {r:.2} high {high:.2} at {:.2} {:.2} {:.2} | {}", s.kind, feet[0], feet[1], feet[2], q);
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
