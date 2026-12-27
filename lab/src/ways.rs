//! E20: where can the bear go, and from where can it come back?
//!
//! The nodes are the ground samples of a zone and the triangles of its cave
//! mesh. A node is ground to stand on, a wall to climb, or rock that cannot
//! be held. A step up a wall costs stamina, a step down costs none.

use bf_worldgen::cave_mesh::{band_field, surface, CaveMeshParams, CaveWorld, ChunkInput};
use bf_worldgen::fingerprint::{game_zone_of, GameZone};
use bf_worldgen::recipe::ZoneRecipe;
use rayon::prelude::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub type P3 = [f32; 3];

// The limits of the bear (rust/game/src/bear.rs, climb.rs, terrain.rs, caves.rs).
pub const WALK_DEG: f32 = 50.0;
pub const HOLD_DEG: f32 = 110.0;
pub const CLIMB_SPEED: f32 = 0.7;
pub const DRAIN: f32 = 1.0 / 30.0;
pub const GENTLE: f32 = 0.3;
pub const FIRM: f32 = 0.7;
pub const LOOSE: f32 = 0.25;
pub const SLOW_SLIDE: f32 = 0.35;
pub const CAVE_GRIP: f32 = 0.85;
/// Deeper water than this floats the bear.
pub const SWIM_M: f32 = 0.25;
/// The feet of a floating bear are this far under the water line.
pub const FLOAT_M: f32 = 0.18;
/// The smoke wall stands at this mean distance from the middle: the ground
/// behind it does not count.
pub const SMOKE_M: f32 = 758.0;
/// A jump: up, and over flat ground (0.55 m high, 3.2 m/s).
pub const JUMP_UP_M: f32 = 0.5;
pub const JUMP_OVER_M: f32 = 1.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Not a place (the ground over a cave mouth).
    None,
    Rest,
    Climb,
    Bare,
}

pub struct World {
    pub g: GameZone,
    pub cave: CaveWorld,
    pub n: usize,
    /// The number of ground nodes (n * n). Cave nodes come after them.
    pub ground: usize,
    pub pos: Vec<P3>,
    pub deg: Vec<f32>,
    pub kind: Vec<Kind>,
    pub grip: Vec<f32>,
    pub wet: Vec<bool>,
    pub area: Vec<f32>,
    /// The corners of the cave triangles.
    pub tri: Vec<[P3; 3]>,
    pub normal: Vec<P3>,
    pub corner: Vec<[u32; 3]>,
    /// The triangles at each welded corner (CSR).
    vstart: Vec<u32>,
    vtri: Vec<u32>,
    /// Links between ground nodes and cave nodes at the mouths.
    links: HashMap<u32, Vec<u32>>,
    /// The faces that look up, in columns of 1 m: (column) -> triangles.
    columns: HashMap<(i32, i32), Vec<u32>>,
    pub falls: Vec<(u32, u32)>,
    fall_from: HashMap<u32, Vec<u32>>,
    fall_to: HashMap<u32, Vec<u32>>,
    pub start: u32,
    /// A place in the main land: the largest part whose places can all reach each other.
    pub home: u32,
    /// The bear starts on a rock that it can leave and not climb again.
    pub perch: bool,
    /// Milliseconds: the zone, the cave mesh, the graph.
    pub ms: [f64; 3],
}

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn len(a: P3) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// The stamina of one metre of climb along `up` (the part of the way that goes
/// up the wall, -1 to 1), on a face with this slope and grip.
pub fn climb_cost(deg: f32, grip: f32, up: f32) -> f32 {
    if grip <= LOOSE {
        return f32::INFINITY;
    }
    let steep = ((deg - WALK_DEG) / (90.0 - WALK_DEG)).clamp(0.0, 1.0);
    let drain = DRAIN * (GENTLE + (1.0 - GENTLE) * steep);
    let s = if grip >= FIRM { 0.0 } else { SLOW_SLIDE * (FIRM - grip) / (FIRM - LOOSE) };
    let v = (CLIMB_SPEED * CLIMB_SPEED - s * s + s * s * up * up).sqrt() - s * up;
    drain / v
}

/// Is the way straight down from `p` to the height `to` free of rock? The next
/// floor below can belong to another cave, with rock between the two.
pub fn free_fall(cave: &CaveWorld, p: P3, to: f32) -> bool {
    let mut y = p[1] - 0.25;
    while y > to + 0.25 {
        if cave.caves.air_value(&cave.ground, [p[0], y, p[2]]) < -0.5 {
            return false;
        }
        y -= 0.25;
    }
    true
}

/// The height of a triangle over a place, if the place is in it.
pub fn over(t: &[P3; 3], x: f32, z: f32) -> Option<f32> {
    let (a, b, c) = (t[0], t[1], t[2]);
    let d = (b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2]);
    if d.abs() < 1e-9 {
        return None;
    }
    let u = ((x - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (z - a[2])) / d;
    let v = ((b[0] - a[0]) * (z - a[2]) - (x - a[0]) * (b[2] - a[2])) / d;
    (u >= -1e-4 && v >= -1e-4 && u + v <= 1.0001).then(|| a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1]))
}

impl World {
    pub fn new(recipe: &ZoneRecipe) -> Self {
        let (t0, g) = crate::ms(|| game_zone_of(recipe));
        Self::of(g, t0)
    }

    pub fn of(g: GameZone, t0: f64) -> Self {
        let n = g.zone.heights.size;
        let (t1, (cave, tri)) = crate::ms(|| {
            let cave = CaveWorld::new(g.caves.clone(), g.zone.heights.clone(), g.zone.ground_colours());
            let tri = Self::cave_triangles(&cave);
            (cave, tri)
        });
        let (t2, mut w) = crate::ms(|| Self::graph(g, cave, n, tri));
        w.ms = [t0, t1, t2];
        w
    }

    /// All triangles of the caves and of the ground close to a mouth.
    pub fn cave_triangles(world: &CaveWorld) -> Vec<[P3; 3]> {
        let params = CaveMeshParams::default();
        let input = ChunkInput {
            caves: &world.caves,
            ground: &world.ground,
            colours: &world.colours,
            rim: &world.rim,
            edge: &world.edge,
            params: &params,
            water: Some(&world.water),
        };
        let mut keys = world.wall_chunks.clone();
        keys.extend(&world.rim_chunks);
        keys.sort_unstable();
        keys.dedup();
        let parts: Vec<Vec<[P3; 3]>> = keys
            .par_iter()
            .map(|&k| {
                let raw = surface(&band_field(&input, k).0, bf_worldgen::cave_mesh::chunk_origin(k));
                raw.indices
                    .chunks_exact(3)
                    .map(|t| [t[0], t[1], t[2]].map(|i| raw.positions[i as usize]))
                    .filter(|t| {
                        // The ground itself, away from a mouth, is left to the ground nodes.
                        let c: P3 = std::array::from_fn(|k| (t[0][k] + t[1][k] + t[2][k]) / 3.0);
                        world.rim.at(c[0], c[2]) <= 3 || world.ground.sample_world(c[0], c[2]) - c[1] > 1.0
                    })
                    .collect()
            })
            .collect();
        parts.concat()
    }

    fn graph(g: GameZone, cave: CaveWorld, n: usize, tri: Vec<[P3; 3]>) -> Self {
        let zone = &g.zone;
        let half = n as f32 * 0.5;
        let h = &zone.heights;
        let ground = n * n;
        let total = ground + tri.len();
        // The ground.
        let rows: Vec<(P3, f32, Kind, f32, bool)> = (0..ground)
            .into_par_iter()
            .map(|i| {
                let (x, z) = ((i % n) as isize, (i / n) as isize);
                let y = h.data[i];
                let level = zone.water.level_at_sample(x as usize, z as usize).unwrap_or(f32::NEG_INFINITY);
                let wet = level - y > SWIM_M;
                // A floating bear is at the water line and not on the bed.
                let p = [x as f32 - half, if wet { level - FLOAT_M } else { y }, z as f32 - half];
                let gx = (h.get(x + 1, z) - h.get(x - 1, z)) * 0.5;
                let gz = (h.get(x, z + 1) - h.get(x, z - 1)) * 0.5;
                let deg = gx.hypot(gz).atan().to_degrees();
                let grip = zone.ground_at_sample(x as usize, z as usize).grip(1.0, 0.45, 0.8, 0.1);
                let kind = if cave.mask[i] != 0 || p[0].hypot(p[2]) > SMOKE_M {
                    Kind::None
                } else if wet || deg <= WALK_DEG {
                    Kind::Rest
                } else if grip > LOOSE {
                    Kind::Climb
                } else {
                    Kind::Bare
                };
                (p, deg, kind, grip, wet)
            })
            .collect();
        let mut pos = Vec::with_capacity(total);
        let (mut deg, mut kind, mut grip, mut wet) =
            (Vec::with_capacity(total), Vec::with_capacity(total), Vec::with_capacity(total), Vec::with_capacity(total));
        for r in rows {
            pos.push(r.0);
            deg.push(r.1);
            kind.push(r.2);
            grip.push(r.3);
            wet.push(r.4);
        }
        let mut area = vec![1.0f32; ground];
        // The caves. The corners of neighbour chunks are welded.
        let key = |p: P3| p.map(|v| (v * 64.0).round() as i32);
        let mut weld: HashMap<[i32; 3], u32> = HashMap::with_capacity(tri.len());
        let mut corner = Vec::with_capacity(tri.len());
        for t in &tri {
            corner.push(t.map(|p| {
                let next = weld.len() as u32;
                *weld.entry(key(p)).or_insert(next)
            }));
        }
        let mut normal = Vec::with_capacity(tri.len());
        for t in &tri {
            let c: P3 = std::array::from_fn(|k| (t[0][k] + t[1][k] + t[2][k]) / 3.0);
            // Clockwise seen from the air.
            let m = cross(sub(t[2], t[0]), sub(t[1], t[0]));
            let l = len(m).max(1e-12);
            let nn = m.map(|v| v / l);
            let d = nn[1].clamp(-1.0, 1.0).acos().to_degrees();
            let level = cave.water.at(c[0], c[1], c[2], 0.0).map_or(f32::NEG_INFINITY, |w| w.level);
            let w = level - c[1] > SWIM_M;
            let gr = CAVE_GRIP;
            kind.push(if w || d <= WALK_DEG {
                Kind::Rest
            } else if d <= HOLD_DEG {
                Kind::Climb
            } else {
                Kind::Bare
            });
            pos.push(if w { [c[0], level - FLOAT_M, c[2]] } else { c });
            deg.push(d);
            grip.push(gr);
            wet.push(w);
            area.push(l * 0.5);
            normal.push(nn);
        }
        let nv = weld.len();
        drop(weld);
        let mut vstart = vec![0u32; nv + 1];
        for c in &corner {
            for &v in c {
                vstart[v as usize + 1] += 1;
            }
        }
        for v in 0..nv {
            vstart[v + 1] += vstart[v];
        }
        let mut fill = vstart.clone();
        let mut vtri = vec![0u32; corner.len() * 3];
        for (i, c) in corner.iter().enumerate() {
            for &v in c {
                vtri[fill[v as usize] as usize] = i as u32;
                fill[v as usize] += 1;
            }
        }
        // Links at the mouths: the two copies of the ground there.
        let mut links: HashMap<u32, Vec<u32>> = HashMap::new();
        let mut columns: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (i, t) in tri.iter().enumerate() {
            let c = pos[ground + i];
            if cave.rim.at(c[0], c[2]) <= 3 && (h.sample_world(c[0], c[2]) - c[1]).abs() < 0.8 {
                let (x, z) = ((c[0] + half).round() as usize, (c[2] + half).round() as usize);
                let j = z.min(n - 1) * n + x.min(n - 1);
                if kind[j] != Kind::None {
                    links.entry(j as u32).or_default().push((ground + i) as u32);
                    links.entry((ground + i) as u32).or_default().push(j as u32);
                }
            }
            if normal[i][1] > 0.02 {
                let lo = [0, 2].map(|k| t.iter().map(|p| p[k]).fold(f32::INFINITY, f32::min).floor() as i32);
                let hi = [0, 2].map(|k| t.iter().map(|p| p[k]).fold(f32::NEG_INFINITY, f32::max).floor() as i32);
                for cz in lo[1]..=hi[1] {
                    for cx in lo[0]..=hi[0] {
                        columns.entry((cx, cz)).or_default().push(i as u32);
                    }
                }
            }
        }
        let (sx, sz) = zone.start_point();
        let start = ((sz + half).round() as usize * n + (sx + half).round() as usize) as u32;
        let mut w = Self {
            g, cave, n, ground, pos, deg, kind, grip, wet, area, tri, normal, corner, vstart, vtri, links, columns,
            falls: Vec::new(), fall_from: HashMap::new(), fall_to: HashMap::new(), start, home: start, perch: false, ms: [0.0; 3],
        };
        let falls: Vec<(u32, u32)> = (ground..total)
            .into_par_iter()
            .filter_map(|i| {
                if w.kind[i] == Kind::Bare || w.wet[i] {
                    return None;
                }
                let m = w.normal[i - ground];
                if w.kind[i] == Kind::Rest {
                    let mut edge = false;
                    w.near(i as u32, |j| edge |= w.kind[j as usize] == Kind::Bare || w.kind[j as usize] == Kind::Climb);
                    if !edge {
                        return None;
                    }
                }
                let c = w.pos[i];
                let l = m[0].hypot(m[2]).max(1e-6);
                let out = if w.kind[i] == Kind::Climb { 0.25 } else { 0.0 };
                let p = [c[0] + m[0] / l * out, c[1] - 0.05, c[2] + m[2] / l * out];
                let j = w.floor_under(p)?;
                let to = over(&w.tri[j as usize - ground], p[0], p[2])?;
                (j as usize != i && free_fall(&w.cave, p, to)).then_some((i as u32, j))
            })
            .collect();
        for &(a, b) in &falls {
            w.fall_from.entry(a).or_default().push(b);
            w.fall_to.entry(b).or_default().push(a);
        }
        w.falls = falls;
        w.find_home();
        w
    }

    /// Finds the main land. The start may be on a rock above it.
    fn find_home(&mut self) {
        let ahead = self.reach(false, 1.0);
        let lands: Vec<u32> = (0..self.ground)
            .filter(|&i| self.kind[i] == Kind::Rest && !self.wet[i] && ahead[i].is_finite())
            .map(|i| i as u32)
            .collect();
        let size = |w: &Self| {
            let b = w.reach(true, 1.0);
            lands.iter().filter(|&&i| b[i as usize].is_finite()).count()
        };
        let mut best = size(self);
        // A few places in a fixed order; most worlds stop at once.
        for k in 0..12u64 {
            if best * 2 > lands.len() {
                break;
            }
            let old = self.home;
            self.home = lands[(crate::mix(k) % lands.len() as u64) as usize];
            let now = size(self);
            if now > best {
                best = now;
            } else {
                self.home = old;
            }
        }
        self.perch = !self.reach(true, 1.0)[self.start as usize].is_finite() || self.home != self.start && {
            let mut c = vec![f32::INFINITY; self.pos.len()];
            self.spread(&mut c, &[self.home], false, 1.0);
            !c[self.start as usize].is_finite()
        };
    }

    /// The normal of a node.
    pub fn normal_of(&self, i: u32) -> P3 {
        let k = i as usize;
        if k >= self.ground {
            return self.normal[k - self.ground];
        }
        let h = &self.g.zone.heights;
        let (x, z) = ((k % self.n) as isize, (k / self.n) as isize);
        let m = [(h.get(x - 1, z) - h.get(x + 1, z)) * 0.5, 1.0, (h.get(x, z - 1) - h.get(x, z + 1)) * 0.5];
        let l = len(m);
        m.map(|v| v / l)
    }

    /// The first cave face under a place that looks up.
    pub fn floor_under(&self, p: P3) -> Option<u32> {
        let mut best: Option<(f32, u32)> = None;
        for &i in self.columns.get(&(p[0].floor() as i32, p[2].floor() as i32))? {
            if let Some(y) = over(&self.tri[i as usize], p[0], p[2]) {
                if y < p[1] && best.is_none_or(|b| y > b.0) {
                    best = Some((y, i));
                }
            }
        }
        best.map(|b| b.1 + self.ground as u32)
    }

    /// Calls `f` for each neighbour along the surface.
    pub fn near(&self, i: u32, mut f: impl FnMut(u32)) {
        let k = i as usize;
        if k < self.ground {
            let (x, z) = ((k % self.n) as i32, (k / self.n) as i32);
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (a, b) = (x + dx, z + dz);
                if a >= 0 && b >= 0 && a < self.n as i32 && b < self.n as i32 {
                    let j = b as usize * self.n + a as usize;
                    if self.kind[j] != Kind::None {
                        f(j as u32);
                    }
                }
            }
        } else {
            for v in self.corner[k - self.ground] {
                for t in self.vstart[v as usize]..self.vstart[v as usize + 1] {
                    let j = self.vtri[t as usize] + self.ground as u32;
                    if j != i {
                        f(j);
                    }
                }
            }
        }
        if let Some(l) = self.links.get(&i) {
            l.iter().for_each(|&j| f(j));
        }
    }

    /// The stamina of a step along the surface from `a` to `b`.
    pub fn step(&self, a: u32, b: u32) -> f32 {
        let (i, j) = (a as usize, b as usize);
        if self.wet[i] && self.wet[j] {
            return 0.0;
        }
        let d = sub(self.pos[j], self.pos[i]);
        let l = len(d);
        // Down the wall: the bear lets go.
        if d[1] < 0.0 && self.kind[i] != Kind::Bare && self.kind[j] != Kind::Bare {
            return 0.0;
        }
        let half = |k: usize| match self.kind[k] {
            Kind::Rest => 0.0,
            Kind::Climb => {
                // Between two samples of the ground the wall is as steep as the step.
                let own = if k < self.ground { (d[1].abs() / d[0].hypot(d[2]).max(1e-6)).atan().to_degrees() } else { self.deg[k] };
                climb_cost(self.deg[k].max(own), self.grip[k], (d[1] / l.max(1e-6)).clamp(-1.0, 1.0)) * l * 0.5
            }
            _ => f32::INFINITY,
        };
        let c = half(i) + half(j);
        // Two resting samples with a cliff between them.
        if i < self.ground && j < self.ground && c == 0.0 {
            let deg = (d[1].abs() / d[0].hypot(d[2]).max(1e-6)).atan().to_degrees();
            if deg > WALK_DEG {
                return climb_cost(deg, self.grip[i].min(self.grip[j]), 1.0) * l;
            }
        }
        c
    }

    /// The least stamina used at each node since the last rest: from the
    /// start (`back` false) or to the start (`back` true). `cap` is the
    /// stamina of the bear (1), or infinity to see what else is in the way.
    pub fn reach(&self, back: bool, cap: f32) -> Vec<f32> {
        let mut cost = vec![f32::INFINITY; self.pos.len()];
        self.spread(&mut cost, &[if back { self.home } else { self.start }], back, cap);
        cost
    }

    /// Goes on from more places that count as reached.
    pub fn spread(&self, cost: &mut [f32], from: &[u32], back: bool, cap: f32) {
        self.spread_by(cost, from, back, cap, None);
    }

    /// The same, and it keeps the climb that starts at each place to stand and
    /// uses more than `least` stamina: the nodes in order, up to the next
    /// place to stand.
    pub fn spread_by(&self, cost: &mut [f32], from: &[u32], back: bool, cap: f32, mut keep: Option<(f32, &mut HashMap<u32, Climbed>)>) {
        let mut next = vec![u32::MAX; if keep.is_some() { cost.len() } else { 0 }];
        let mut q: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
        // Most steps cost nothing: a plain list for them.
        let mut free: Vec<u32> = from.to_vec();
        for &s in from {
            cost[s as usize] = 0.0;
        }
        loop {
            let (c, i) = match free.pop() {
                Some(i) => (0.0, i),
                None => match q.pop() {
                    Some(Reverse((c, i))) => (f32::from_bits(c), i),
                    None => break,
                },
            };
            if c > cost[i as usize] {
                continue;
            }
            let mut go = |j: u32, w: f32| {
                let mut v = c + w;
                if !(v < cap) {
                    return;
                }
                let used = v;
                if self.kind[j as usize] == Kind::Rest {
                    v = 0.0;
                }
                if v < cost[j as usize] {
                    cost[j as usize] = v;
                    if let Some((least, map)) = &mut keep {
                        next[j as usize] = i;
                        if self.kind[j as usize] == Kind::Rest && used > *least {
                            let mut way = vec![j, i];
                            let mut at = i;
                            while self.kind[at as usize] != Kind::Rest && next[at as usize] != u32::MAX && way.len() < 5000 {
                                at = next[at as usize];
                                way.push(at);
                            }
                            map.insert(j, Climbed { way, used });
                        }
                    }
                    if v == 0.0 {
                        free.push(j);
                    } else {
                        q.push(Reverse((v.to_bits(), j)));
                    }
                }
            };
            self.near(i, |j| go(j, if back { self.step(j, i) } else { self.step(i, j) }));
            let falls = if back { &self.fall_to } else { &self.fall_from };
            if let Some(l) = falls.get(&i) {
                l.iter().for_each(|&j| go(j, 0.0));
            }
        }
    }

    /// The nodes by columns of 2 m, for the jumps.
    fn bins(&self, take: impl Fn(usize) -> bool) -> HashMap<(i32, i32), Vec<u32>> {
        let mut m: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for i in 0..self.pos.len() {
            if take(i) {
                let p = self.pos[i];
                m.entry(((p[0] / 2.0).floor() as i32, (p[2] / 2.0).floor() as i32)).or_default().push(i as u32);
            }
        }
        m
    }

    /// The traps: places to stand that can be entered and not left. A jump
    /// from a trap to a place with a way back opens it.
    pub fn traps(&self) -> (Vec<f32>, Vec<f32>, Vec<Trap>) {
        let ahead = self.reach(false, 1.0);
        let mut back = self.reach(true, 1.0);
        loop {
            let stuck: Vec<u32> = (0..self.pos.len())
                .filter(|&i| self.kind[i] == Kind::Rest && ahead[i].is_finite() && !back[i].is_finite())
                .map(|i| i as u32)
                .collect();
            if stuck.is_empty() {
                break;
            }
            let mut want: HashMap<(i32, i32), ()> = HashMap::new();
            for &i in &stuck {
                let p = self.pos[i as usize];
                let c = ((p[0] / 2.0).floor() as i32, (p[2] / 2.0).floor() as i32);
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        want.insert((c.0 + dx, c.1 + dz), ());
                    }
                }
            }
            let free = self.bins(|i| {
                back[i].is_finite() && matches!(self.kind[i], Kind::Rest | Kind::Climb) && {
                    let p = self.pos[i];
                    want.contains_key(&((p[0] / 2.0).floor() as i32, (p[2] / 2.0).floor() as i32))
                }
            });
            let open: Vec<u32> = stuck
                .par_iter()
                .copied()
                .filter(|&i| !self.wet[i as usize] && self.jump_to(i, &free))
                .collect();
            if open.is_empty() {
                break;
            }
            self.spread(&mut back, &open, true, 1.0);
        }
        let traps = self.regions(&ahead, &back);
        (ahead, back, traps)
    }

    fn jump_to(&self, i: u32, free: &HashMap<(i32, i32), Vec<u32>>) -> bool {
        let p = self.pos[i as usize];
        let c = ((p[0] / 2.0).floor() as i32, (p[2] / 2.0).floor() as i32);
        for dz in -1..=1 {
            for dx in -1..=1 {
                for &j in free.get(&(c.0 + dx, c.1 + dz)).into_iter().flatten() {
                    let q = self.pos[j as usize];
                    let d = sub(q, p);
                    if d[1] > JUMP_UP_M || d[1] < -30.0 || d[0].hypot(d[2]) > JUMP_OVER_M {
                        continue;
                    }
                    // The way through the air: up first, then over.
                    let top = p[1].max(q[1]) + 0.35;
                    let air = |a: P3| self.cave.caves.air_value(&self.cave.ground, a) > 0.1;
                    if (0..=6).all(|k| {
                        let t = k as f32 / 6.0;
                        air([p[0] + d[0] * t, top, p[2] + d[2] * t])
                    }) {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn regions(&self, ahead: &[f32], back: &[f32]) -> Vec<Trap> {
        let inside = |i: usize| ahead[i].is_finite() && !back[i].is_finite() && self.kind[i] != Kind::None;
        let mut seen = vec![false; self.pos.len()];
        let mut out = Vec::new();
        for s in 0..self.pos.len() {
            if seen[s] || !inside(s) || self.kind[s] != Kind::Rest {
                continue;
            }
            let mut todo = vec![s as u32];
            seen[s] = true;
            let mut t = Trap { nodes: Vec::new(), rest_m2: 0.0, lo: [f32::INFINITY; 3], hi: [f32::NEG_INFINITY; 3], cave: 0, why: Why::Rock, breaths: f32::INFINITY };
            while let Some(i) = todo.pop() {
                let k = i as usize;
                t.nodes.push(i);
                if self.kind[k] == Kind::Rest {
                    t.rest_m2 += self.area[k];
                    for a in 0..3 {
                        t.lo[a] = t.lo[a].min(self.pos[k][a]);
                        t.hi[a] = t.hi[a].max(self.pos[k][a]);
                    }
                }
                t.cave += (k >= self.ground) as usize;
                self.near(i, |j| {
                    let j = j as usize;
                    if !seen[j] && inside(j) {
                        seen[j] = true;
                        todo.push(j as u32);
                    }
                });
            }
            out.push(t);
        }
        // Would a bear that never tires get out?
        let mut free = vec![f32::INFINITY; back.len()];
        let known: Vec<u32> = (0..back.len()).filter(|&i| back[i] == 0.0).map(|i| i as u32).collect();
        let mut hard = HashMap::new();
        if !out.is_empty() {
            self.spread_by(&mut free, &known, true, f32::INFINITY, Some((1.0, &mut hard)));
        }
        for t in &mut out {
            t.breaths = t.nodes.iter().filter_map(|i| hard.get(i)).map(|c| c.used).fold(f32::INFINITY, f32::min);
            if t.nodes.iter().any(|&i| self.kind[i as usize] == Kind::Rest && free[i as usize].is_finite()) {
                t.why = Why::Stamina;
            }
        }
        out.sort_by(|a, b| b.rest_m2.total_cmp(&a.rest_m2));
        out
    }
}

/// One climb from a place to stand to the next one.
pub struct Climbed {
    pub way: Vec<u32>,
    /// The stamina, where 1 is all that the bear has.
    pub used: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// The wall is too high for one breath.
    Stamina,
    /// An overhang or loose ground is in the way.
    Rock,
}

pub struct Trap {
    pub nodes: Vec<u32>,
    /// The area to stand on.
    pub rest_m2: f32,
    pub lo: P3,
    pub hi: P3,
    /// How many of the nodes are in a cave.
    pub cave: usize,
    pub why: Why,
    /// The stamina of the easiest climb out, where 1 is all that the bear has.
    pub breaths: f32,
}
