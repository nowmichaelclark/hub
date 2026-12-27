//! E20, check 1: the game's own climbing code (`climb.rs`) tries to get out of
//! the traps, and out of hard places that count as no trap.
//! `cargo run --release --bin way_climb [seeds] [tries] [plain] [stones]`. With
//! `stones` it tries the short climbs on the stones of the great halls (E23).

use bf_worldgen::recipe::{Base, ZoneRecipe};
use climb::{find_grab, stamina_drain, wall_axes, Climb, ClimbParams, Hit, Step, Surface};
use glam::{Vec2, Vec3};
use lab::ways::{Kind, World};
use lab::Rng;
use std::collections::HashMap;

#[allow(dead_code)]
#[path = "../../work/bf/rust/game/src/climb.rs"]
mod climb;

const DT: f32 = 1.0 / 60.0;

/// The triangles of the world near a place, for the rays of the bear.
struct Rock<'a> {
    w: &'a World,
    bins: HashMap<[i32; 3], Vec<u32>>,
}

fn v(p: [f32; 3]) -> Vec3 {
    Vec3::from_array(p)
}

impl<'a> Rock<'a> {
    fn new(w: &'a World) -> Self {
        let mut bins: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
        for (i, t) in w.tri.iter().enumerate() {
            let lo: [i32; 3] = std::array::from_fn(|k| (t[0][k].min(t[1][k]).min(t[2][k]) / 2.0).floor() as i32);
            let hi: [i32; 3] = std::array::from_fn(|k| (t[0][k].max(t[1][k]).max(t[2][k]) / 2.0).floor() as i32);
            for z in lo[2]..=hi[2] {
                for y in lo[1]..=hi[1] {
                    for x in lo[0]..=hi[0] {
                        bins.entry([x, y, z]).or_default().push(i as u32);
                    }
                }
            }
        }
        Self { w, bins }
    }
}

fn ray(from: Vec3, d: Vec3, t: [Vec3; 3]) -> Option<(f32, Vec3)> {
    // Clockwise seen from the air: the front is on the side of (c-a) x (b-a).
    let (e1, e2) = (t[2] - t[0], t[1] - t[0]);
    let n = e1.cross(e2);
    if n.dot(d) >= 0.0 {
        return None;
    }
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-12 {
        return None;
    }
    let s = from - t[0];
    let u = s.dot(p) / det;
    let q = s.cross(e1);
    let w = d.dot(q) / det;
    let at = e2.dot(q) / det;
    (u >= -1e-4 && w >= -1e-4 && u + w <= 1.0001 && (0.0..=1.0).contains(&at)).then(|| (at, n.normalize_or_zero()))
}

impl Surface for Rock<'_> {
    fn cast(&mut self, from: Vec3, to: Vec3) -> Option<Hit> {
        let d = to - from;
        let mut best: Option<(f32, Vec3)> = None;
        let mut see = |t: [Vec3; 3]| {
            if let Some(h) = ray(from, d, t) {
                if best.is_none_or(|b| h.0 < b.0) {
                    best = Some(h);
                }
            }
        };
        let (lo, hi) = (from.min(to), from.max(to));
        let c = |a: f32| (a / 2.0).floor() as i32;
        for z in c(lo.z)..=c(hi.z) {
            for y in c(lo.y)..=c(hi.y) {
                for x in c(lo.x)..=c(hi.x) {
                    for &i in self.bins.get(&[x, y, z]).into_iter().flatten() {
                        see(self.w.tri[i as usize].map(v));
                    }
                }
            }
        }
        // The ground.
        let n = self.w.n;
        let half = n as f32 * 0.5;
        let (x0, x1) = ((lo.x + half).floor() as usize, (hi.x + half).floor() as usize);
        let (z0, z1) = ((lo.z + half).floor() as usize, (hi.z + half).floor() as usize);
        let h = &self.w.g.zone.heights;
        for z in z0..=z1.min(n - 2) {
            for x in x0..=x1.min(n - 2) {
                let i = z * n + x;
                if [i, i + 1, i + n, i + n + 1].iter().any(|&j| self.w.cave.mask[j] != 0) {
                    continue;
                }
                let p = |i: usize| Vec3::new((i % n) as f32 - half, h.data[i], (i / n) as f32 - half);
                let (a, b, cc, dd) = (p(i), p(i + 1), p(i + n), p(i + n + 1));
                see([a, b, cc]);
                see([b, dd, cc]);
            }
        }
        best.map(|(t, normal)| Hit { point: from + d * t, normal, id: 0 })
    }
    fn grip(&mut self, hit: &Hit) -> f32 {
        let y = self.w.g.zone.heights.sample_world(hit.point.x, hit.point.z);
        if (y - hit.point.y).abs() < 0.3 && self.w.cave.rim.at(hit.point.x, hit.point.z) > 1 {
            self.w.g.zone.ground_at(hit.point.x, hit.point.z).grip(1.0, 0.45, 0.8, 0.1)
        } else {
            0.85
        }
    }
}

/// The wish on the wall towards a node a little ahead on the way. `ahead_m`
/// and `lean` make two tries differ, as the hands of a player do.
#[allow(clippy::too_many_arguments)]
fn follow(w: &World, way: &[u32], at: &mut usize, c: Vec3, right: Vec3, up: Vec3, ahead_m: f32, lean: f32) -> Vec2 {
    while *at + 1 < way.len() && v(w.pos[way[*at] as usize]).distance(c) < ahead_m {
        *at += 1;
    }
    let d = v(w.pos[way[*at] as usize]) - c;
    let i = Vec2::new(d.dot(right), d.dot(up));
    if d.length() < ahead_m && *at + 1 == way.len() {
        return Vec2::new(lean, 1.0);
    }
    (if i.length() > 0.05 { i.normalize() } else { Vec2::Y }) + Vec2::new(lean, 0.0)
}

enum End {
    Up(Vec3),
    /// Where it lost the wall, and why.
    Fell(Vec3, &'static str),
}

/// One climb from the foot of a wall. `aim` gives the wish on the wall
/// (right, up) for a place and the axes of the wall.
fn one_climb(rock: &mut Rock, feet: Vec3, wish: Vec3, aim: &mut impl FnMut(Vec3, Vec3, Vec3) -> Vec2) -> Option<(End, f32)> {
    let p = ClimbParams::default();
    // From the ground, or from the top of a jump.
    let hit = [0.2, 0.45, 0.7].iter().find_map(|&h| find_grab(rock, feet + Vec3::Y * h, wish, &p))?;
    let mut c = Climb::start(rock, hit, Vec3::ZERO, &p);
    let mut stamina = 1.0f32;
    let mut t = 0.0;
    while t < 200.0 {
        let (right, up) = wall_axes(c.normal);
        let input = aim(c.centre, right, up).clamp_length_max(1.0);
        match c.step(rock, input, DT, &p) {
            Step::Hold => {}
            Step::Ground { feet } => return Some((End::Up(feet), 1.0 - stamina)),
            Step::LetGo { .. } => {
                let why = if c.slide_speed > p.let_go_slide_speed {
                    "slid"
                } else if rock.cast(c.centre, c.centre - c.normal * 0.6).is_some_and(|h| climb::slope_angle(h.normal) > p.max_angle) {
                    "overhang"
                } else {
                    "lost the wall"
                };
                return Some((End::Fell(c.centre, why), 1.0 - stamina));
            }
        }
        stamina -= stamina_drain(c.angle, input.length() > 0.05, c.slide_speed > 0.0, &p) * DT;
        if stamina <= 0.0 {
            return Some((End::Fell(c.centre, "tired"), 1.0));
        }
        t += DT;
    }
    Some((End::Fell(c.centre, "time"), 1.0 - stamina))
}

/// The nearest place to stand to a point, if there is one within 1.5 m.
fn stand(w: &World, bins: &HashMap<[i32; 3], Vec<u32>>, p: Vec3) -> Option<u32> {
    let c = [(p.x / 2.0).floor() as i32, (p.y / 2.0).floor() as i32, (p.z / 2.0).floor() as i32];
    let mut best: Option<(f32, u32)> = None;
    for z in -1..=1 {
        for y in -1..=1 {
            for x in -1..=1 {
                for &i in bins.get(&[c[0] + x, c[1] + y, c[2] + z]).into_iter().flatten() {
                    let d = v(w.pos[i as usize]).distance(p);
                    if d < 1.5 && best.is_none_or(|b| d < b.0) {
                        best = Some((d, i));
                    }
                }
            }
        }
    }
    best.map(|b| b.1)
}

fn main() {
    let arg = std::env::args().nth(1).unwrap_or("1-3".into());
    let seeds: Vec<u32> = match arg.split_once('-') {
        Some((a, b)) => (a.parse().unwrap()..=b.parse().unwrap()).collect(),
        None => arg.split(',').map(|s| s.parse().unwrap()).collect(),
    };
    let tries: usize = std::env::args().nth(2).map_or(300, |s| s.parse().unwrap());
    let word = |w: &str| std::env::args().any(|a| a == w);
    let (plain, stones) = (word("plain"), word("stones"));
    let base = Base::default();
    let (mut held, mut opened, mut easy_ok, mut easy_bad) = (0, 0, 0, 0);
    for seed in seeds {
        let w = World::new(&if plain { ZoneRecipe::plain(seed, &base) } else { ZoneRecipe::seeded(seed, 0, 0, &base) });
        let (ahead, back, traps) = w.traps();
        let mut rock = Rock::new(&w);
        let mut rests: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
        for i in 0..w.pos.len() {
            if w.kind[i] == Kind::Rest && ahead[i].is_finite() {
                rests.entry(w.pos[i].map(|a| (a / 2.0).floor() as i32)).or_default().push(i as u32);
            }
        }
        // The way out for a bear that never tires.
        let mut free = vec![f32::INFINITY; w.pos.len()];
        let known: Vec<u32> = (0..back.len()).filter(|&i| back[i] == 0.0).map(|i| i as u32).collect();
        let mut climbs = HashMap::new();
        w.spread_by(&mut free, &known, true, f32::INFINITY, Some((0.02, &mut climbs)));
        let mut rng = Rng(seed as u64 * 1000);
        for t in traps.iter().filter(|t| t.rest_m2 >= 4.0).take(12) {
            // The feet of the walls: places to stand beside a wall.
            let feet: Vec<(u32, u32)> = t
                .nodes
                .iter()
                .filter(|&&i| w.kind[i as usize] == Kind::Rest)
                .flat_map(|&i| {
                    let mut l = Vec::new();
                    w.near(i, |j| if w.kind[j as usize] == Kind::Climb && w.pos[j as usize][1] > w.pos[i as usize][1] - 0.2 { l.push((i, j)) });
                    l
                })
                .collect();
            let (mut n_up, mut n_out, mut best_up, mut ways) = (0, 0, 0.0f32, 0);
            let mut out_at = None;
            // The easiest climbs out that the graph calls too long.
            let mut starts: Vec<u32> = t.nodes.iter().copied().filter(|i| climbs.get(i).is_some_and(|c| c.used >= 1.0)).collect();
            starts.sort_by(|a, b| climbs[a].used.total_cmp(&climbs[b].used));
            let least = starts.first().map_or(f32::INFINITY, |i| climbs[i].used);
            if !feet.is_empty() {
                for k in 0..tries {
                    // Half of the tries go along the way out, half go up at random.
                    let guided = k % 2 == 0;
                    let (i, mut j) = if guided && !starts.is_empty() {
                        let i = starts[(rng.next() % starts.len().min(40) as u64) as usize];
                        (i, climbs[&i].way[1])
                    } else {
                        feet[(rng.next() % feet.len() as u64) as usize]
                    };
                    if w.kind[j as usize] != Kind::Climb { j = i; }
                    let from = v(w.pos[i as usize]);
                    let to = v(w.pos[j as usize]);
                    let m = w.normal_of(j);
                    let wish = Vec3::new(-m[0], 0.0, -m[2]).normalize_or_zero();
                    if wish == Vec3::ZERO {
                        continue;
                    }
                    // Stand close to the wall.
                    let near = from.lerp(to, 0.5);
                    let foot = Vec3::new(near.x, from.y.max(near.y), near.z) - wish * 0.1;
                    let lean = rng.unit() as f32 * 1.6 - 0.8;
                    // The own way out of this place, and its first wall.
                    let own = if guided { climbs.get(&i) } else { None };
                    let ahead = 0.7 + 1.5 * rng.unit() as f32;
                    let mut at = 1usize;
                    let mut swing = 0.0f32;
                    let mut r2 = Rng(rng.next());
                    let run = one_climb(&mut rock, foot, wish, &mut |c, right, up| {
                        if let Some(own) = own {
                            follow(&w, &own.way, &mut at, c, right, up, ahead, lean * 0.6)
                        } else {
                            if r2.unit() < 0.01 {
                                swing = r2.unit() as f32 * 1.6 - 0.8;
                            }
                            Vec2::new(lean + swing, 1.0).normalize()
                        }
                    });
                    let Some((end, _)) = run else { continue };
                    ways += 1;
                    if let End::Up(p) = end {
                        n_up += 1;
                        best_up = best_up.max(p.y - from.y);
                        if let Some(s) = stand(&w, &rests, p) {
                            if back[s as usize].is_finite() {
                                n_out += 1;
                                out_at.get_or_insert((from.to_array(), p.to_array()));
                            }
                        }
                    }
                }
            }
            if n_out > 0 { opened += 1 } else { held += 1 }
            println!(
                "seed {seed} trap {:.0} m2 {:?} at ({:.0}, {:.0}, {:.0}) high {:.0}: {ways} climbs, {n_up} came up on a ledge, {n_out} OUT, highest {best_up:.1} m, the graph says {least:.2} breaths {:?}",
                t.rest_m2, t.why, (t.lo[0] + t.hi[0]) / 2.0, t.lo[1], (t.lo[2] + t.hi[2]) / 2.0, t.hi[1] - t.lo[1], out_at
            );
        }
        // Hard places that count as no trap: the way back starts with a long climb.
        let mut c1 = vec![f32::INFINITY; w.pos.len()];
        let mut long = HashMap::new();
        w.spread_by(&mut c1, &[w.home], true, 1.0, Some((if stones { 0.04 } else { 0.3 }, &mut long)));
        let mut hard: Vec<u32> = long.keys().copied().filter(|&i| ahead[i as usize].is_finite() && long[&i].used < 0.95).collect();
        hard.sort_unstable();
        if stones {
            // The rows of stones: one foot, one top, wider by 0.22 each metre.
            let rows: Vec<[f32; 5]> = w.cave.caves.systems.iter().enumerate().flat_map(|(si, s)| s.rocks.iter().filter(|r| {
                r.path.len() == 2 && (r.radii[0] - r.radii[1] - 0.22 * (r.path[1][1] - r.path[0][1])).abs() < 1e-3
            }).map(move |r| [r.path[1][0], r.path[1][1], r.path[1][2], r.path[0][1], si as f32])).collect();
            hard.retain(|&i| {
                let p = w.pos[i as usize];
                rows.iter().any(|r| (p[0] - r[0]).hypot(p[2] - r[2]) < 5.0 && p[1] < r[1] + 2.0 && p[1] > r[3])
            });
            // How much of the caves is open to a bear with a third of a breath.
            let little = w.reach(true, 0.35);
            let area = |f: &dyn Fn(usize) -> bool| (w.ground..w.pos.len()).filter(|&i| w.kind[i] == Kind::Rest && ahead[i].is_finite() && f(i)).map(|i| w.area[i]).sum::<f32>();
            println!("seed {seed}: {} stones, {} climbs on them | caves {:.0} m2, no way back {:.0}, with a third of a breath {:.0}", rows.len(), hard.len(), area(&|_| true), area(&|i| !back[i].is_finite()), area(&|i| !little[i].is_finite()));
        }
        // One for each place: not two that are neighbours.
        let mut taken: Vec<Vec3> = Vec::new();
        hard.retain(|&i| {
            let p = v(w.pos[i as usize]);
            let far = taken.iter().all(|q| q.distance(p) > if stones { 2.0 } else { 15.0 });
            if far { taken.push(p); }
            far
        });
        for &i in hard.iter().take(40) {
            let own = &long[&i];
            let end = v(w.pos[*own.way.last().unwrap() as usize]);
            let (mut ok, mut least) = (false, 1.0f32);
            let mut fell = (0.0f32, "never started");
            for k in 0..60 {
                let k = k % 12;
                let (ahead, lean) = (0.7 + 1.5 * rng.unit() as f32, 0.6 * (rng.unit() as f32 - 0.5));
                let j = own.way[1];
                let m = w.normal_of(if w.kind[j as usize] == Kind::Climb { j } else { i });
                let wish = Vec3::new(-m[0], 0.0, -m[2]).normalize_or_zero();
                let near = v(w.pos[i as usize]).lerp(v(w.pos[j as usize]), 0.2 + 0.07 * k as f32);
                let mut at = 1usize;
                let run = one_climb(&mut rock, near - wish * 0.1, wish, &mut |c, right, up| follow(&w, &own.way, &mut at, c, right, up, ahead, lean));
                if let Some((End::Fell(p, why), _)) = &run {
                    if p.y - w.pos[i as usize][1] > fell.0 {
                        fell = (p.y - w.pos[i as usize][1], why);
                    }
                }
                if let Some((End::Up(p), used)) = run {
                    if p.distance(end) < 2.5 || p.y > end.y - 1.0 {
                        ok = true;
                        least = least.min(used);
                    }
                }
            }
            if ok { easy_ok += 1 } else { easy_bad += 1 }
            println!("  hard place at {:?}, {:.1} m up: the graph says {:.2}, the bear {}", w.pos[i as usize].map(|v| v.round()), end.y - w.pos[i as usize][1], own.used, if ok { format!("{least:.2}") } else { format!("fell at {:.1} m: {}", fell.0, fell.1) });
        }
    }
    println!("traps: {held} held, {opened} opened | hard places that count as open: {easy_ok} climbed, {easy_bad} not");
}
