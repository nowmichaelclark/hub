//! E10 and E11: the narrowest spot between the mouths of each cave system,
//! and its number of pieces and loops, from the game's own field.
//!
//!     cargo run --release --bin cave_ways -- 1,2,3 [step] [system]

use bf_worldgen::caves::{CaveSystem, Caves, EdgeKind, RockKind};
use bf_worldgen::audit::{audit_part, RULES};
use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::heightmap::HeightMap;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::caves::{best, look, Look};
use lab::space::{shape_of, way, widest_ways, Grid, Join};
use lab::ms;

/// The bounds of all air of a system, with a margin of rock.
fn bounds(s: &CaveSystem) -> ([f32; 3], [f32; 3]) {
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    let mut put = |p: [f32; 3], r: f32| {
        for a in 0..3 {
            lo[a] = lo[a].min(p[a] - r - 9.0);
            hi[a] = hi[a].max(p[a] + r + 9.0);
        }
    };
    for n in &s.nodes {
        put(n.pos, n.radius_m.max(n.half_height_m));
    }
    for e in &s.edges {
        for (p, r) in e.path.iter().zip(&e.radii) {
            put(*p, *r);
        }
    }
    for f in &s.air {
        let (a, b) = f.duct.bounds();
        put(a, 0.0);
        put(b, 0.0);
    }
    lo[1] = lo[1].min(s.lowest_y - 6.0);
    (lo, hi)
}

/// The radius of the largest ball that gets through the narrowest part of a
/// way, looked at again on a fine grid: the narrowest stretches of the way,
/// each in a box of its own. 0: closed.
fn fine(caves: &Caves, h: &HeightMap, g: &Grid, d2: &[i32], line: &[usize], step: f32) -> (f32, [f32; 3]) {
    let least = line.iter().map(|i| d2[*i]).min().unwrap_or(0);
    let mut worst = (f32::MAX, [0.0; 3]);
    let ahead = (3.0 / g.step) as usize;
    // The stretches at the least clearance, joined where they are near.
    let mut parts: Vec<(usize, usize)> = Vec::new();
    for k in (0..line.len()).filter(|k| d2[line[*k]] == least) {
        match parts.last_mut() {
            Some((from, to)) if k <= *to + ahead && k <= *from + 3 * ahead => *to = k,
            _ => parts.push((k, k)),
        }
    }
    // A maze has the same width everywhere: eight places are enough there.
    let count = parts.len();
    for (k, end) in (0..count.min(8)).map(|k| parts[k * count / count.min(8)]) {
        let part = &line[k.saturating_sub(ahead)..(end + ahead + 1).min(line.len())];
        let pts: Vec<[f32; 3]> = part.iter().map(|i| g.at(*i)).collect();
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in &pts {
            for a in 0..3 {
                lo[a] = lo[a].min(p[a] - 2.0);
                hi[a] = hi[a].max(p[a] + 2.0);
            }
        }
        let n = std::array::from_fn(|a| ((hi[a] - lo[a]) / step) as usize + 1);
        let f = Grid { n, origin: lo, step };
        let Look { air, d2: fd, .. } = look(caves, h, &f, 2.0);
        let ends = [pts[0], pts[pts.len() - 1]].map(|p| best(&f, &air, &fd, p, g.step * 0.6));
        let got = match ends {
            [Some(a), Some(b)] => widest_ways(&f, &fd, &air, &[a, b])
                .first()
                .map_or((0.0, pts[0]), |s| (((s.d2 as f32).sqrt() - 0.5) * step, f.at(s.cell))),
            _ => (0.0, pts[0]),
        };
        if got.0 < worst.0 {
            worst = got;
        }
    }
    worst
}

/// A spot with less room than this gets a second look on the fine grid.
const NARROW_M: f32 = 1.3;

fn main() {
    let arg = |k: usize, or: f32| std::env::args().nth(k).map_or(or, |v| v.parse().expect("a number"));
    let step = arg(2, 1.0);
    println!("seed sys kind mouths nodes ways cells_M air_k fill_ms clear_ms ways_ms count_ms | plan_loops pieces loops islands | loops05 loops10 | narrowest_m at | to a room | pillars | cut_off");
    for seed in lab::seeds(&[1]) {
        let r = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
        let (tz, world) = ms(|| game_zone_of(&r));
        let (zone, caves) = (&world.zone, world.caves.clone());
        // The game's own check of the ways.
        let (ta, a) = ms(|| audit_part(seed, &world, 0.0, Some("ways")));
        let f = RULES.iter().zip(&a.findings).find(|(r, _)| r.id == "cave_way_closed").map(|(_, f)| f).expect("the rule");
        let place = f.place.as_ref().map_or(String::new(), |p| format!("{} at {:.0}, {:.0}", p.note, p.x, p.z));
        let said = a.facts.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join("; ");
        println!("# seed {seed}: world {tz:.0} ms, {} systems; the game's check, {ta:.0} ms: {said}, longest {:.1} m, {place}", caves.systems.len(), f.worst);
        for (si, s) in caves.systems.iter().enumerate() {
            if arg(3, -1.0) >= 0.0 && si != arg(3, -1.0) as usize {
                continue;
            }
            let (lo, hi) = bounds(s);
            let n: [usize; 3] = std::array::from_fn(|a| ((hi[a] - lo[a]) / step).ceil() as usize + 1);
            let g = Grid { n, origin: lo, step };
            let (t2, Look { air, d2, fill_ms: t1, .. }) = ms(|| look(&caves, &zone.heights, &g, 8.0));
            let t2 = t2 - t1;
            // A mark for each mouth (the first point of its way that is in
            // the ground) and for each room and joint.
            let best = |p, r| best(&g, &air, &d2, p, r);
            let mut marks = Vec::new();
            let mut lost = Vec::new();
            for (mi, m) in s.mouths.iter().enumerate() {
                let way = s.edges.iter().find(|e| (e.a == m.node || e.b == m.node) && e.path.len() > 1);
                let hit = way.and_then(|e| {
                    let mut path: Vec<_> = e.path.iter().copied().zip(e.radii.iter().copied()).collect();
                    if e.a != m.node {
                        path.reverse();
                    }
                    path.windows(2).find_map(|w| {
                        let (r, w) = (w[0].1, [w[0].0, w[1].0]);
                        (0..8).find_map(|k| {
                            let t = k as f32 / 8.0;
                            let p: [f32; 3] = std::array::from_fn(|a| w[0][a] + (w[1][a] - w[0][a]) * t);
                            let deep = p[1] + r * 0.5 < zone.heights.sample_world(p[0], p[2]);
                            deep.then(|| best(p, r * 0.6)).flatten()
                        })
                    })
                });
                match hit {
                    Some(c) => marks.push(c),
                    None => lost.push(format!("mouth{mi}({:?})", m.kind)),
                }
            }
            let mouths = marks.len();
            for (ni, q) in s.nodes.iter().enumerate() {
                if s.mouths.iter().any(|m| m.node == ni) {
                    continue;
                }
                match best(q.pos, (q.radius_m * 0.6).min(6.0)) {
                    Some(c) => marks.push(c),
                    None => lost.push(format!("no air at {:?} {ni} {:.0?}", q.kind, q.pos)),
                }
            }
            let (t3, spots) = ms(|| widest_ways(&g, &d2, &air, &marks));
            // The narrowest spot between any two mouths: the mouths joined
            // in the order of the spots.
            let mut join = Join::new(marks.len());
            let mut has = vec![0usize; marks.len()];
            has[..mouths].iter_mut().for_each(|v| *v = 1);
            let (mut narrow, mut tight) = (None, None);
            for sp in &spots {
                let (a, b) = (join.root(sp.a), join.root(sp.b));
                join.join(a, b);
                // The spots come from wide to narrow.
                tight = Some(*sp);
                if has[a] > 0 && has[b] > 0 {
                    narrow = Some(*sp);
                }
                has[a.min(b)] = has[a] + has[b];
            }
            let home = if mouths > 0 { join.root(0) } else { 0 };
            for k in 0..marks.len() {
                if join.root(k) != home {
                    let p = g.at(marks[k]);
                    lost.push(format!("{} at {:.0},{:.0},{:.0}", if k < mouths { "mouth" } else { "room" }, p[0], p[1], p[2]));
                }
            }
            let (t4, all) = ms(|| shape_of(&g, &air));
            let at = |m: f32| {
                let k = ((m / step + 0.5).powi(2)) as i32;
                let a: Vec<bool> = air.iter().zip(&d2).map(|(a, d)| *a && *d >= k).collect();
                shape_of(&g, &a)
            };
            let mut plan = Join::new(s.nodes.len());
            let mut loops = 0;
            for e in &s.edges {
                loops += !plan.join(e.a, e.b) as i32;
            }
            let forms = s.extra.rooms.iter().map(|r| r.kind.name()).collect::<Vec<_>>().join("+");
            // The narrow spots again, on a grid of 0.2 m.
            let again = |sp: Option<lab::space::Spot>| {
                let Some(sp) = sp else { return "-".into() };
                let r = ((sp.d2 as f32).sqrt() - 0.5) * step;
                let line = way(&g, &d2, &air, marks[sp.a], marks[sp.b], sp.d2);
                let (r2, p) = if r < NARROW_M {
                    fine(&caves, &zone.heights, &g, &d2, &line, 0.2)
                } else {
                    (r, g.at(sp.cell))
                };
                format!("{r:.2} {r2:.2} at {:.0},{:.0},{:.0}", p[0], p[1], p[2])
            };
            let pillars = s.rocks.iter().filter(|r| matches!(r.kind, RockKind::Column | RockKind::Arch | RockKind::Bridge)).count()
                + s.stones.len();
            let tunnels = s.edges.iter().filter(|e| e.kind == EdgeKind::Tunnel).count();
            println!(
                "{seed} {si} {:?}[{forms}] {} {} {tunnels} {:.1} {:.0} {t1:.0} {t2:.0} {t3:.0} {t4:.0} | {loops} {} {} {} | {} {} | {} | {} | {pillars} | {}",
                s.kind,
                s.mouths.len(),
                s.nodes.len(),
                g.cells() as f64 / 1e6,
                air.iter().filter(|a| **a).count() as f64 / 1e3,
                all.pieces,
                all.loops,
                all.islands,
                at(0.5).loops,
                at(1.0).loops,
                again(narrow),
                again(tight),
                if lost.is_empty() { "none".into() } else { lost.join(" ") },
            );
        }
    }
}
