//! E12: the ways that the pattern of a sponge room already has.
//!
//!     cargo run --release --bin sponge_ways -- 1,2,3
//!
//! The chance of a sponge room is set to 1, so that each world that can have
//! one has one. Everything else is the game's. Needs patch 03.

use bf_worldgen::caves::{Caves, EdgeKind, SpongeWays};
use bf_worldgen::heightmap::HeightMap;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::caves::{best, closed_tunnels, look};
use lab::space::{walks, widest_ways, Grid, Join};

/// True if a ball fits: 42 points on it, on two shells, and its middle.
fn fits(caves: &Caves, h: &HeightMap, p: [f32; 3], r: f32) -> bool {
    let air = |q: [f32; 3]| q[1] >= h.sample_world(q[0], q[2]) || caves.cave_value(q) < 0.0;
    air(p)
        && (0..42).all(|k| {
            let y = 1.0 - 2.0 * (k as f32 + 0.5) / 42.0;
            let (s, a) = ((1.0 - y * y).sqrt(), k as f32 * 2.399_963);
            let d = [s * a.cos(), y, s * a.sin()];
            [r, r * 0.5].iter().all(|r| air(std::array::from_fn(|i| p[i] + d[i] * r)))
        })
}

fn main() {
    for seed in lab::seeds(&[1]) {
        let mut r = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
        let by_nature = r.caves.forms.sponge_chance;
        let zone = bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands);
        r.caves.forms.sponge_chance = 1.0;
        let all: Vec<Caves> = [SpongeWays::Lanes, SpongeWays::Rooms, SpongeWays::Tunnels, SpongeWays::Nothing]
            .iter()
            .map(|w| {
                r.caves.forms.sponge_ways = *w;
                Caves::generate(&zone, &r.smoke, &r.caves)
            })
            .collect();
        if all[0].systems.iter().all(|s| s.extra.sponges.is_empty()) {
            continue;
        }
        println!("# seed {seed}: chance by nature {by_nature:.2}");
        for (si, s) in all[0].systems.iter().enumerate() {
            for (gi, g) in s.extra.sponges.iter().enumerate() {
                let Some(c) = s.extra.rooms.iter().filter(|r| r.kind.name() == "sponge").nth(gi).map(|r| s.nodes[r.node]) else {
                    continue; // The thin sponge round a passage of another kind.
                };
                let h = &zone.heights;
                // Method A: the straight ways between the rooms of the net.
                let inside = |p: [f32; 3], part: f32| {
                    let d: [f32; 3] = std::array::from_fn(|a| p[a] - c.pos[a]);
                    let e = (d[0].hypot(d[2]) / c.radius_m).hypot(d[1] / c.half_height_m);
                    e < part && p[1] > c.floor_y + 2.0
                };
                let mut rooms = Vec::new();
                let reach = (g.rx.max(g.hy) / g.cell_m / 0.85).ceil() as i32 + 1;
                let mid = g.cell_of(c.pos).map(f32::floor);
                for z in -reach..=reach {
                    for y in -reach..=reach {
                        for x in -reach..=reach {
                            for q in g.rooms() {
                                let cell = [mid[0] + x as f32 + q[0], mid[1] + y as f32 + q[1], mid[2] + z as f32 + q[2]];
                                if inside(g.place_of(cell), 0.85) {
                                    rooms.push(cell);
                                }
                            }
                        }
                    }
                }
                let apart = if g.mix >= 0.5 { 1.0 } else { 0.354 };
                let bare = {
                    let mut b = (**g).clone();
                    b.lanes.clear();
                    b
                };
                let (mut ways, mut fit1, mut fit05, mut fit02, mut other) = (0, 0, 0, 0, 0);
                for (i, a) in rooms.iter().enumerate() {
                    for b in &rooms[i + 1..] {
                        let d: [f32; 3] = std::array::from_fn(|k| b[k] - a[k]);
                        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                        if (l - apart).abs() > 0.01 {
                            continue;
                        }
                        ways += 1;
                        let line: Vec<[f32; 3]> = (0..=20)
                            .map(|t| bare.place_of(std::array::from_fn(|k| a[k] + d[k] * t as f32 / 20.0)))
                            .collect();
                        // The world without lanes: the pattern alone.
                        let ok = |r: f32| line.iter().all(|p| fits(&all[3], h, *p, r));
                        let (o1, o05, o02) = (ok(1.0), ok(0.5), ok(0.2));
                        fit1 += o1 as i32;
                        fit05 += o05 as i32;
                        fit02 += o02 as i32;
                        // Closed by something that is not the pattern.
                        other += (!o1 && line.iter().all(|p| fits(&all[3], h, *p, 1.0) || bare.dist(*p) > 2.6)) as i32;
                    }
                }
                println!(
                    "{seed} {si} room {:.0} x {:.0} m, cell {:.1}, level {:.2}, mix {:.2} | rooms {} ways {ways}, open for 1 m {fit1}, 0.5 m {fit05}, 0.2 m {fit02}; closed by other rock {other}",
                    c.radius_m * 2.0, c.pos[1] + c.half_height_m - c.floor_y, g.cell_m, g.level, g.mix, rooms.len()
                );
                // Method B: the doors, with each kind of lanes.
                let lo = [c.pos[0] - g.rx - 6.0, c.floor_y - 6.0, c.pos[2] - g.rx - 6.0];
                let hi = [c.pos[0] + g.rx + 6.0, c.pos[1] + g.hy + 6.0, c.pos[2] + g.rx + 6.0];
                let step = 1.0;
                let grid = Grid { n: std::array::from_fn(|a| ((hi[a] - lo[a]) / step) as usize + 1), origin: lo, step };
                let mut doors: Vec<([f32; 3], f32)> = Vec::new();
                for e in s.edges.iter().filter(|e| e.kind != EdgeKind::Inside) {
                    for k in [0, e.path.len() - 1] {
                        let q = e.path[k];
                        let d: [f32; 3] = std::array::from_fn(|a| q[a] - c.pos[a]);
                        if (d[0].hypot(d[2]) / c.radius_m).hypot(d[1] / c.half_height_m) < 1.2 {
                            doors.push((q, e.radii[k]));
                        }
                    }
                }
                // For the next test (`sponge_random`).
                println!(
                    "room {seed} {:.1} {:.1} {:.1} {} {} {} {}{}",
                    c.radius_m, c.half_height_m, c.floor_y - c.pos[1], g.cell_m, g.level, g.mix, doors.len(),
                    doors.iter().map(|(q, r)| format!(" {:.1} {:.1} {:.1} {r:.1}", q[0] - c.pos[0], q[1] - c.pos[1], q[2] - c.pos[2])).collect::<String>()
                );
                let mut line = format!("   doors {}", doors.len());
                for (caves, name) in all.iter().zip(["lanes", "rooms", "tunnels", "nothing"]) {
                    let l = look(caves, h, &grid, 6.0);
                    let shut = closed_tunnels(caves, si, h);
                    let marks: Vec<Option<usize>> = doors.iter().map(|(q, r)| best(&grid, &l.air, &l.d2, *q, r * 0.7)).collect();
                    let found: Vec<usize> = marks.iter().flatten().copied().collect();
                    let joined = |least: f32| {
                        let k = ((least / step + 0.5).powi(2)).ceil() as i32;
                        let mut j = Join::new(found.len());
                        for sp in widest_ways(&grid, &l.d2, &l.air, &found) {
                            if sp.d2 >= k {
                                j.join(sp.a, sp.b);
                            }
                        }
                        largest(&mut j, found.len())
                    };
                    let (mut w, stand) = walks(&grid, &l.air, &l.rock);
                    // The floor under each door.
                    let feet: Vec<usize> = found
                        .iter()
                        .filter_map(|i| (0..14).map(|k| i.wrapping_sub(k * grid.n[0])).find(|o| *o < l.air.len() && stand(*o)))
                        .map(|i| w.root(i))
                        .collect();
                    let walk = feet.iter().map(|a| feet.iter().filter(|b| *b == a).count()).max().unwrap_or(0);
                    let (mut solid, mut cut) = (0usize, 0usize);
                    for i in 0..grid.cells() {
                        let p = grid.at(i);
                        if inside(p, 0.95) && bare.dist(p) < -0.5 {
                            solid += 1;
                            cut += l.air[i] as usize;
                        }
                    }
                    line += &format!(
                        " | {name}: found {} ball1 {} ball02 {} walk {walk} cut {:.1} % shut {}/{:.1}m",
                        found.len(), joined(1.0), joined(0.2), cut as f64 * 100.0 / solid.max(1) as f64, shut.0, shut.1
                    );
                }
                println!("{line}");
            }
        }
    }
}

/// The size of the largest group.
fn largest(j: &mut Join, n: usize) -> usize {
    let roots: Vec<usize> = (0..n).map(|i| j.root(i)).collect();
    roots.iter().map(|a| roots.iter().filter(|b| *b == a).count()).max().unwrap_or(0)
}
