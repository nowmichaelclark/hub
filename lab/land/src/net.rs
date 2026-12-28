//! E31: a net of ways between the places of a world, from one search.
//!
//! The grid has a node for each 2 m of ground. The bear walks up to 50 degrees
//! and climbs what is steeper, at a much higher effort, so a way climbs only where
//! no walk goes round. One
//! search starts at all places at once, so each node learns its nearest place
//! and the way to it. Where two of these parts touch, the two half ways make a
//! link between their places. The links with the least effort that join all
//! places are the net (Mehlhorn 1988: at most twice as long as the best one). A
//! further link comes in where the way over the net is much longer than it.

use bf_worldgen::HeightMap;

/// The game: `max_slope_degrees` of the bear, as rise over run (50 degrees).
pub const STEEPEST: f32 = 1.19;
pub const CELL_M: f32 = 2.0;
/// The bear can go this far from the middle.
pub const ROOM_M: f32 = 584.0;
const FAR: f32 = f32::INFINITY;

/// The effort to go one metre on a slope, in joules for each kilogram: the mean
/// of up and down of the formula of Minetti and others (2002). It holds up to a
/// slope of 0.45, and from there it goes on along its last slope.
pub fn effort(slope: f32) -> f32 {
    let i = slope.abs().min(0.45);
    let c = |i: f32| ((((280.5 * i - 58.7) * i - 76.8) * i + 51.9) * i + 19.6) * i + 2.5;
    0.5 * (c(i) + c(-i)) + 24.0 * (slope.abs() - 0.45).max(0.0)
}

pub struct Grid {
    pub n: usize,
    pub half: f32,
    /// The height of each node, and NAN where there is no way.
    pub y: Vec<f32>,
    /// Where the bear stands on its feet, and does not climb.
    pub foot: Vec<bool>,
    /// Where the bear swims.
    pub swim: Vec<bool>,
    /// If the ways may climb, and how high in one go, in metres.
    pub climb: bool,
    pub highest: f32,
    /// For the baseline: how worn the ground is, 0 to 1.
    pub wear: Vec<f32>,
}

/// The sixteen steps: (x, z).
const STEPS: [(i32, i32); 16] = [
    (1, 0), (-1, 0), (0, 1), (0, -1),
    (1, 1), (1, -1), (-1, 1), (-1, -1),
    (2, 1), (2, -1), (-2, 1), (-2, -1),
    (1, 2), (1, -2), (-1, 2), (-1, -2),
];

impl Grid {
    /// `level`: the height of water that is too deep to walk. `closed`: no way.
    pub fn new(
        h: &HeightMap,
        level: impl Fn(f32, f32) -> Option<f32>,
        closed: impl Fn(f32, f32) -> bool,
    ) -> Self {
        let n = (2.0 * ROOM_M / CELL_M) as usize;
        let half = n as f32 * 0.5;
        let mut y = vec![f32::NAN; n * n];
        let mut foot = vec![false; n * n];
        let mut swim = foot.clone();
        let mid = h.size as f32 * 0.5;
        for j in 1..n - 1 {
            for i in 1..n - 1 {
                let (x, z) = ((i as f32 - half) * CELL_M, (j as f32 - half) * CELL_M);
                if x * x + z * z > ROOM_M * ROOM_M {
                    continue;
                }
                if closed(x, z) {
                    continue;
                }
                let (a, b) = ((x / h.spacing + mid) as usize, (z / h.spacing + mid) as usize);
                let g = |i: usize, j: usize| h.data[(b + j - 1) * h.size + a + i - 1];
                let slope = 0.5 * (g(2, 1) - g(0, 1)).hypot(g(1, 2) - g(1, 0)) / h.spacing;
                let c = j * n + i;
                match level(x, z) {
                    Some(l) => (y[c], swim[c]) = (l, true),
                    None => (y[c], foot[c]) = (g(1, 1), slope <= STEEPEST),
                }
            }
        }
        Self { n, half, y, foot, swim, climb: true, highest: FAR, wear: Vec::new() }
    }

    /// True where the bear has to climb.
    pub fn hard(&self, c: usize) -> bool {
        !self.foot[c] && !self.swim[c]
    }

    pub fn place(&self, c: usize) -> [f32; 2] {
        [((c % self.n) as f32 - self.half) * CELL_M, ((c / self.n) as f32 - self.half) * CELL_M]
    }

    /// The nearest node to stand on within 14 m.
    pub fn node(&self, x: f32, z: f32) -> Option<usize> {
        let (i, j) = ((x / CELL_M + self.half).round() as i32, (z / CELL_M + self.half).round() as i32);
        let mut best = (i32::MAX, 0);
        for b in -7..=7 {
            for a in -7..=7 {
                let (p, q) = (i + a, j + b);
                if p < 1 || q < 1 || p >= self.n as i32 - 1 || q >= self.n as i32 - 1 {
                    continue;
                }
                let c = q as usize * self.n + p as usize;
                if self.foot[c] && a * a + b * b < best.0 {
                    best = (a * a + b * b, c);
                }
            }
        }
        (best.0 < i32::MAX).then_some(best.1)
    }

    /// The effort of one step, or infinity. The long steps go between two nodes
    /// that both have to be ground to walk on.
    fn step(&self, c: usize, (a, b): (i32, i32)) -> (usize, f32, bool) {
        let n = self.n as i32;
        let to = c as i32 + b * n + a;
        if to < 0 || to >= n * n {
            return (0, FAR, true);
        }
        let to = to as usize;
        let (from, up) = (self.y[c], self.y[to]);
        if up.is_nan() {
            return (to, FAR, true);
        }
        // Every node that the step passes, and its slope, must be good to walk on.
        let on_foot = |k: usize| self.foot[k] || self.swim[k];
        let mut hard = !on_foot(to) || !on_foot(c);
        let mut long = 1.0;
        let mut sum = 0.0;
        if a.abs() + b.abs() == 3 {
            let (p, q) = if a.abs() == 2 { ((a / 2, 0), (a / 2, b)) } else { ((0, b / 2), (a, b / 2)) };
            let index = |(a, b): (i32, i32)| (c as i32 + b * n + a) as usize;
            let (p, q) = (index(p), index(q));
            hard |= !on_foot(p) || !on_foot(q);
            let mid = 0.5 * (self.y[p] + self.y[q]);
            if mid.is_nan() {
                return (to, FAR, true);
            }
            let half = 0.5 * CELL_M * 5f32.sqrt();
            for (u, v) in [(from, mid), (mid, up)] {
                let s = (v - u) / half;
                hard |= s.abs() > STEEPEST;
                sum += half * effort(s) * (1.0 + s * s).sqrt();
            }
        } else {
            if a != 0 && b != 0 {
                long = std::f32::consts::SQRT_2;
                let index = |k: i32| (c as i32 + k) as usize;
                let (p, q) = (index(a), index(b * n));
                if (self.y[p] + self.y[q]).is_nan() {
                    return (to, FAR, true);
                }
                hard |= !on_foot(p) || !on_foot(q);
            }
            long *= CELL_M;
            let s = (up - from) / long;
            hard |= s.abs() > STEEPEST;
            sum = long * effort(s) * (1.0 + s * s).sqrt();
        }
        if hard && !self.climb {
            return (to, FAR, true);
        }
        // Walls are the last way, and a swim is worth a walk round of three times
        // its length.
        if self.swim[to] || self.swim[c] {
            sum *= 3.0;
        } else if hard {
            sum *= 2.0;
        }
        if !self.wear.is_empty() {
            sum *= 1.0 - 0.45 * self.wear[to];
        }
        (to, sum, hard)
    }

    /// The least effort from the nearest of some places to each node.
    pub fn search(&self, from: &[usize], reach: f32) -> Search {
        let mut out = Search {
            cost: vec![FAR; self.n * self.n],
            back: vec![u32::MAX; self.n * self.n],
            own: vec![u8::MAX; self.n * self.n],
            high: vec![0.0; self.n * self.n],
        };
        // Buckets as wide as the shortest step, so a node that leaves its
        // bucket has its last value, and no heap is needed.
        const WIDE: f32 = CELL_M * 2.4;
        let mut rings: Vec<Vec<u32>> = Vec::new();
        for (k, c) in from.iter().enumerate() {
            out.cost[*c] = 0.0;
            out.own[*c] = k as u8;
        }
        rings.push(from.iter().map(|c| *c as u32).collect());
        let mut at = 0;
        while at < rings.len() {
            let ring = std::mem::take(&mut rings[at]);
            for c in ring {
                let c = c as usize;
                if (out.cost[c] / WIDE) as usize != at {
                    continue;
                }
                for s in STEPS {
                    let (to, sum, hard) = self.step(c, s);
                    let cost = out.cost[c] + sum;
                    let up = if hard && sum < FAR { out.high[c] + (self.y[to] - self.y[c]).abs() } else { 0.0 };
                    if up <= self.highest && cost < reach && cost < out.cost[to] {
                        out.cost[to] = cost;
                        out.high[to] = up;
                        out.back[to] = c as u32;
                        out.own[to] = out.own[c];
                        let ring = (cost / WIDE) as usize;
                        while rings.len() <= ring {
                            rings.push(Vec::new());
                        }
                        rings[ring].push(to as u32);
                    }
                }
            }
            at += 1;
        }
        out
    }
}

pub struct Search {
    pub cost: Vec<f32>,
    pub back: Vec<u32>,
    pub own: Vec<u8>,
    /// How high the climb is that a way is in the middle of.
    pub high: Vec<f32>,
}

impl Search {
    /// The nodes from here back to the start of the search.
    pub fn way(&self, mut c: usize) -> Vec<usize> {
        let mut out = vec![c];
        while self.back[c] != u32::MAX {
            c = self.back[c] as usize;
            out.push(c);
        }
        out
    }
}

#[derive(Clone, Debug)]
pub struct Link {
    pub ends: [usize; 2],
    pub effort: f32,
    pub way: Vec<usize>,
}

/// The net between some nodes. `round`: a link comes in too where the way over
/// the net has more than this many times its effort.
pub fn net(g: &Grid, from: &[usize], round: f32) -> Vec<Link> {
    let s = g.search(from, FAR);
    let k = from.len();
    // The cheapest crossing between each two parts.
    let mut best = vec![(FAR, 0usize, 0usize); k * k];
    for c in 0..s.cost.len() {
        let own = s.own[c];
        if own == u8::MAX {
            continue;
        }
        for step in [STEPS[0], STEPS[2], STEPS[4], STEPS[5], STEPS[8], STEPS[9], STEPS[12], STEPS[13]] {
            let (to, sum, hard) = g.step(c, step);
            // Two half climbs that meet are one climb.
            if sum < FAR && hard && s.high[c] + (g.y[to] - g.y[c]).abs() + s.high[to] > g.highest {
                continue;
            }
            if sum == FAR || s.own[to] == own || s.own[to] == u8::MAX {
                continue;
            }
            let (a, b) = (usize::from(own), usize::from(s.own[to]));
            let (key, ends) = if a < b { (a * k + b, (c, to)) } else { (b * k + a, (to, c)) };
            let all = s.cost[c] + sum + s.cost[to];
            if all < best[key].0 {
                best[key] = (all, ends.0, ends.1);
            }
        }
    }
    let mut list: Vec<(f32, usize)> =
        best.iter().enumerate().filter(|(_, b)| b.0 < FAR).map(|(i, b)| (b.0, i)).collect();
    list.sort_by(|a, b| a.0.total_cmp(&b.0));
    // From the cheapest on: a link comes in if the net has no way, or only a
    // long way round. This gives the shortest tree and some loops.
    let mut over = vec![FAR; k * k];
    for i in 0..k {
        over[i * k + i] = 0.0;
    }
    let mut out = Vec::new();
    for (all, key) in list {
        let (a, b) = (key / k, key % k);
        if over[a * k + b] <= round * all {
            continue;
        }
        for i in 0..k {
            for j in 0..k {
                let via = (over[i * k + a] + over[b * k + j]).min(over[i * k + b] + over[a * k + j]);
                over[i * k + j] = over[i * k + j].min(via + all);
            }
        }
        let (_, p, q) = best[key];
        let mut way = s.way(p);
        way.reverse();
        way.extend(s.way(q));
        out.push(Link { ends: [a, b], effort: all, way });
    }
    out
}
