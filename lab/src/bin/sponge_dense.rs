//! E15: sponge rooms with more rock, in the game's own field.
//!
//!     cargo run --release --bin sponge_dense -- 7,34
//!
//! The chance of a sponge room is 1. Needs patches 10, 11, 14 and 15. For smaller
//! holes (E33): `sponge_dense -- 7,34 0.26 small`.

use bf_worldgen::audit::{audit_part, RULES};
use bf_worldgen::caves::EdgeKind;
use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::camera::{look, stand, Camera, Mesh, Rules};
use lab::caves::{best, look as air_of};
use lab::space::{widest_ways, Grid, Join};
use lab::ways::{Kind, World};

fn main() {
    let most = std::env::args().nth(2).map_or(0.45, |a| a.parse::<f32>().expect("a part"));
    // Only the two new kinds.
    let new = std::env::args().nth(3).is_some_and(|a| a == "new");
    // E33: a third word `small` tests smaller holes, with today's share of rock.
    let small = std::env::args().nth(3).is_some_and(|a| a == "small");
    for seed in lab::seeds(&[7]) {
        for (name, rock, noise) in [("today", 0.0, false), ("pattern", most, false), ("noise", most, true)] {
            if new && name == "today" {
                continue;
            }
            let mut r = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
            r.caves.forms.sponge_chance = 1.0;
            r.caves.forms.sponge_rock = rock;
            r.caves.forms.sponge_noise = noise;
            r.caves.forms.sponge_small = small;
            let g = game_zone_of(&r);
            if !g.caves.systems.iter().any(|s| s.extra.rooms.iter().any(|r| r.kind.name() == "sponge")) {
                break;
            }
            let (t_caves, _) = lab::ms(|| bf_worldgen::caves::Caves::generate(&g.zone, &r.smoke, &r.caves));
            let a = audit_part(seed, &g, 0.0, Some("ways"));
            let bad: Vec<String> = RULES.iter().zip(&a.findings)
                .filter(|(r, _)| ["cave_way_closed", "cave_room_shut"].contains(&r.id))
                .map(|(r, f)| format!("{} {}{}", r.id, f.list.len(), f.list.iter().map(|p| format!(" [{:.1} m {} {:.0} {:.0}]", p.0, p.1.note, p.1.x, p.1.z)).collect::<String>()))
                .collect();
            let w = World::of(g, 0.0);
            let caves = &w.g.caves;
            println!("{seed} {name}: {}; triangles {}, caves in {t_caves:.0} ms, meshes in {:.0} ms", bad.join(", "), w.tri.len(), w.ms[1]);
            for s in &caves.systems {
                for (gi, sp) in s.extra.sponges.iter().enumerate() {
                    let Some(c) = s.extra.rooms.iter().filter(|r| r.kind.name() == "sponge").nth(gi).map(|r| s.nodes[r.node]) else {
                        continue;
                    };
                    let inside = |p: [f32; 3], part: f32| {
                        let d: [f32; 3] = std::array::from_fn(|a| p[a] - c.pos[a]);
                        (d[0].hypot(d[2]) / c.radius_m).hypot(d[1] / c.half_height_m) < part
                    };
                    // The part that is rock, and the doors.
                    let lo = [c.pos[0] - sp.rx - 6.0, c.floor_y - 6.0, c.pos[2] - sp.rx - 6.0];
                    let hi = [c.pos[0] + sp.rx + 6.0, c.pos[1] + sp.hy + 6.0, c.pos[2] + sp.rx + 6.0];
                    let grid = Grid { n: std::array::from_fn(|a| (hi[a] - lo[a]) as usize + 1), origin: lo, step: 1.0 };
                    let l = air_of(caves, &w.g.zone.heights, &grid, 6.0);
                    let (mut all, mut solid) = (0usize, 0usize);
                    for i in 0..grid.cells() {
                        let p = grid.at(i);
                        if inside(p, 0.9) && p[1] > c.floor_y + 1.0 {
                            all += 1;
                            solid += !l.air[i] as usize;
                        }
                    }
                    let mut doors: Vec<([f32; 3], f32)> = Vec::new();
                    for e in s.edges.iter().filter(|e| e.kind != EdgeKind::Inside) {
                        for k in [0, e.path.len() - 1] {
                            if inside(e.path[k], 1.2) {
                                doors.push((e.path[k], e.radii[k]));
                            }
                        }
                    }
                    let marks: Vec<usize> = doors.iter().filter_map(|(q, r)| best(&grid, &l.air, &l.d2, *q, r * 0.7)).collect();
                    let joined = |least: f32| {
                        let k = (least + 0.5).powi(2).ceil() as i32;
                        let mut j = Join::new(marks.len());
                        for sp in widest_ways(&grid, &l.d2, &l.air, &marks).iter().filter(|sp| sp.d2 >= k) {
                            j.join(sp.a, sp.b);
                        }
                        let roots: Vec<usize> = (0..marks.len()).map(|i| j.root(i)).collect();
                        roots.iter().map(|a| roots.iter().filter(|b| *b == a).count()).max().unwrap_or(0)
                    };
                    // On foot, from the floor at the doors.
                    let from: Vec<u32> = doors.iter().filter_map(|(q, _)| w.floor_under(*q)).collect();
                    let floor: Vec<u32> = (w.ground..w.pos.len())
                        .filter(|&i| w.kind[i] == Kind::Rest && inside(w.pos[i], 0.97) && w.pos[i][1] > c.floor_y - 2.0)
                        .map(|i| i as u32)
                        .collect();
                    let share = |cap: f32| {
                        let mut cost = vec![f32::INFINITY; w.pos.len()];
                        w.spread(&mut cost, &from, false, cap);
                        let sum = |f: &dyn Fn(u32) -> bool| floor.iter().filter(|i| f(**i)).map(|i| w.area[*i as usize]).sum::<f32>();
                        (sum(&|i| cost[i as usize].is_finite()) / sum(&|_| true).max(1e-3), cost)
                    };
                    let (climb, cost) = share(1.0);
                    let (legs, _) = share(1e-6);
                    // The camera, at 60 places on the floor that the bear reaches.
                    let mesh = Mesh::new(&w.tri);
                    let cam = Camera { world: &w.cave, mesh: &mesh, rules: Rules::default() };
                    let open: Vec<u32> = floor.iter().copied().filter(|i| cost[*i as usize].is_finite()).collect();
                    let (mut n, mut rock, mut hidden, mut quarter, mut looks, mut near) = (0, 0, 0, 0, 0, 0.0);
                    for k in 0..240u64 {
                        if n == 60 || open.is_empty() {
                            break;
                        }
                        let i = open[(lab::mix(u64::from(seed) << 20 | k) % open.len() as u64) as usize] as usize;
                        let Some(feet) = stand(&cam, [w.pos[i][0], w.pos[i][1] + 0.3, w.pos[i][2]]) else { continue };
                        let q = look(&cam, feet, None);
                        n += 1;
                        rock += q.rock;
                        hidden += q.hidden;
                        looks += q.looks;
                        quarter += (q.taken * 4 >= q.looks) as u32;
                        near += q.near;
                    }
                    // The openings that the bear sees from the inner half of the floor.
                    let eyes: Vec<[f32; 3]> = {
                        let mid: Vec<u32> = open.iter().copied().filter(|i| {
                            let p = w.pos[*i as usize];
                            (p[0] - c.pos[0]).hypot(p[2] - c.pos[2]) < 0.5 * c.radius_m
                        }).collect();
                        (0..12u64).filter(|_| !mid.is_empty())
                            .map(|k| w.pos[mid[(lab::mix(77 << 20 | k) % mid.len() as u64) as usize] as usize])
                            .map(|p| [p[0], p[1] + 1.1, p[2]]).collect()
                    };
                    let seen = eyes.iter().map(|e| openings(&w, *e)).sum::<usize>() as f32 / eyes.len().max(1) as f32;
                    println!(
                        "  {seed} {name} openings {seen:.1} | room {:.0} x {:.0} m, cell {:.0}, mix {:.2}, level {:.2} | rock {:.1} % | doors {} joined 1 m {} 0.5 m {} | on foot {:.1} %, on legs {:.1} % of {:.0} m2 | camera {n} places rock {rock} hidden {hidden} of {looks}, a quarter taken {quarter}, nearest {:.2}",
                        c.radius_m * 2.0, c.pos[1] + c.half_height_m - c.floor_y, sp.cell_m, sp.mix, sp.level,
                        100.0 * solid as f64 / all.max(1) as f64, marks.len(), joined(1.0), joined(0.5),
                        climb * 100.0, legs * 100.0, floor.iter().map(|i| w.area[*i as usize]).sum::<f32>(), near / n.max(1) as f32
                    );
                }
            }
        }
    }
}

/// The openings that an eye sees: patches of far rock with a rim of near rock.
fn openings(w: &World, eye: [f32; 3]) -> usize {
    const ACROSS: usize = 180;
    const UP: usize = 50;
    let far: Vec<f32> = (0..ACROSS * UP).map(|i| {
        let (yaw, up) = (((i % ACROSS) as f32 * 2.0).to_radians(), ((i / ACROSS) as f32 * 2.0 - 25.0).to_radians());
        let d = [yaw.cos() * up.cos(), up.sin(), yaw.sin() * up.cos()];
        w.g.caves.ray_hit(&w.g.zone.heights, eye, d, 80.0).unwrap_or(80.0)
    }).collect();
    let next = |i: usize| {
        let (x, y) = (i % ACROSS, i / ACROSS);
        [
            Some(y * ACROSS + (x + 1) % ACROSS),
            Some(y * ACROSS + (x + ACROSS - 1) % ACROSS),
            (y + 1 < UP).then_some(i + ACROSS),
            y.checked_sub(1).map(|y| y * ACROSS + x),
        ]
    };
    let mut done = vec![false; far.len()];
    let mut n = 0;
    for s in 0..far.len() {
        if std::mem::replace(&mut done[s], true) {
            continue;
        }
        let (mut stack, mut size, mut rim, mut nearer) = (vec![s], 0, 0, 0);
        while let Some(i) = stack.pop() {
            size += 1;
            for o in next(i).into_iter().flatten() {
                if (far[i] / far[o]).max(far[o] / far[i]) < 1.35 {
                    if !std::mem::replace(&mut done[o], true) {
                        stack.push(o);
                    }
                } else {
                    rim += 1;
                    nearer += usize::from(far[o] < far[i]);
                }
            }
        }
        n += usize::from(size >= 6 && nearer * 10 >= rim * 6 && rim > 0);
    }
    n
}
