//! Measures on a grid of air and rock: the distance to the rock, the widest
//! way between two places, and the number of pieces and loops.
//!
//! The cells are in x, then y, then z. "Air" means cells that a body can be
//! in; "rock" is what it must stay away from. A cell can be neither (the
//! open sky).

/// The size of a grid, and its place in the world.
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    pub n: [usize; 3],
    pub origin: [f32; 3],
    pub step: f32,
}

impl Grid {
    pub fn cells(&self) -> usize {
        self.n[0] * self.n[1] * self.n[2]
    }
    pub fn index(&self, c: [usize; 3]) -> usize {
        c[0] + self.n[0] * (c[1] + self.n[1] * c[2])
    }
    pub fn cell(&self, i: usize) -> [usize; 3] {
        let (nx, ny) = (self.n[0], self.n[1]);
        [i % nx, i / nx % ny, i / (nx * ny)]
    }
    pub fn at(&self, i: usize) -> [f32; 3] {
        let c = self.cell(i);
        std::array::from_fn(|a| self.origin[a] + c[a] as f32 * self.step)
    }
    pub fn near(&self, p: [f32; 3]) -> Option<[usize; 3]> {
        let c: [f32; 3] = std::array::from_fn(|a| ((p[a] - self.origin[a]) / self.step).round());
        (0..3)
            .all(|a| c[a] >= 0.0 && c[a] < self.n[a] as f32)
            .then(|| c.map(|v| v as usize))
    }
}

/// The square of the distance to the nearest rock, in cells: exact, by one
/// pass for each axis (Felzenszwalb and Huttenlocher). `far` is a limit:
/// a larger distance reads as `far`.
pub fn clearance2(g: &Grid, rock: &[bool], far: i32) -> Vec<i32> {
    let far2 = far * far;
    let mut d: Vec<i32> = rock.iter().map(|r| if *r { 0 } else { far2 }).collect();
    // Along x the distance is a plain count.
    for row in d.chunks_exact_mut(g.n[0]) {
        for back in [false, true] {
            let mut run = far;
            for k in 0..row.len() {
                let i = if back { row.len() - 1 - k } else { k };
                run = if row[i] == 0 { 0 } else { (run + 1).min(far) };
                row[i] = row[i].min(run * run);
            }
        }
    }
    let (nx, ny, nz) = (g.n[0], g.n[1], g.n[2]);
    for (count, stride, starts) in [
        (ny, nx, (0..nz).flat_map(|z| (0..nx).map(move |x| x + nx * ny * z)).collect::<Vec<_>>()),
        (nz, nx * ny, (0..nx * ny).collect()),
    ] {
        let mut line = vec![0i32; count];
        for s in starts {
            let mut all_far = true;
            for k in 0..count {
                line[k] = d[s + k * stride];
                all_far &= line[k] == far2;
            }
            if all_far {
                continue;
            }
            // The limit is small, so a look at the cells in reach is quicker
            // than the envelope of parabolas, and it needs no fractions.
            for k in 0..count {
                let mut best = line[k];
                let mut r = 1usize;
                while (r * r) < best as usize {
                    let rr = (r * r) as i32;
                    if k >= r {
                        best = best.min(line[k - r] + rr);
                    }
                    if k + r < count {
                        best = best.min(line[k + r] + rr);
                    }
                    r += 1;
                }
                d[s + k * stride] = best;
            }
        }
    }
    d
}

/// Groups that can be joined.
pub struct Join(Vec<u32>);

impl Join {
    pub fn new(n: usize) -> Self {
        Self((0..n as u32).collect())
    }
    pub fn root(&mut self, i: usize) -> usize {
        let mut i = i as u32;
        while self.0[i as usize] != i {
            let up = self.0[self.0[i as usize] as usize];
            self.0[i as usize] = up;
            i = up;
        }
        i as usize
    }
    /// The smaller number is the root, so the order of the calls does not
    /// change the result.
    pub fn join(&mut self, a: usize, b: usize) -> bool {
        let (a, b) = (self.root(a), self.root(b));
        self.0[a.max(b)] = a.min(b) as u32;
        a != b
    }
}

/// How two places are joined: the narrowest cell of the widest way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub a: usize,
    pub b: usize,
    /// The cell, and the square of its clearance.
    pub cell: usize,
    pub d2: i32,
}

/// Joins the marked cells through the air, the widest cells first. Gives one
/// spot for each time that two groups of marks meet: these spots are a tree,
/// and the narrowest spot between any two marks is the narrowest on its way
/// in the tree. Marks that never meet are in no common tree.
pub fn widest_ways(g: &Grid, d2: &[i32], air: &[bool], marks: &[usize]) -> Vec<Spot> {
    let far = d2.iter().copied().max().unwrap_or(0) as usize;
    let mut first = vec![0u32; far + 2];
    for (d, a) in d2.iter().zip(air) {
        if *a {
            first[far - *d as usize + 1] += 1;
        }
    }
    for k in 1..first.len() {
        first[k] += first[k - 1];
    }
    let mut order = vec![0u32; first[far + 1] as usize];
    // The place of a cell in the order is its number in the groups.
    let mut place = vec![u32::MAX; d2.len()];
    for (i, (d, a)) in d2.iter().zip(air).enumerate() {
        if *a {
            let k = far - *d as usize;
            place[i] = first[k];
            order[first[k] as usize] = i as u32;
            first[k] += 1;
        }
    }
    let mut join = Join::new(order.len());
    let mut mark = vec![u32::MAX; order.len()];
    for (m, c) in marks.iter().enumerate().rev() {
        if place[*c] != u32::MAX {
            mark[place[*c] as usize] = m as u32;
        }
    }
    let mut spots = Vec::new();
    // Two marks in one cell meet there.
    for (m, c) in marks.iter().enumerate() {
        let p = place[*c];
        if p != u32::MAX && mark[p as usize] != m as u32 {
            let a = mark[p as usize] as usize;
            spots.push(Spot { a, b: m, cell: *c, d2: d2[*c] });
        }
    }
    let stride = [1, g.n[0], g.n[0] * g.n[1]];
    for k in 0..order.len() {
        let i = order[k] as usize;
        let c = g.cell(i);
        for a in 0..3 {
            for up in [false, true] {
                if if up { c[a] + 1 >= g.n[a] } else { c[a] == 0 } {
                    continue;
                }
                let o = if up { i + stride[a] } else { i - stride[a] };
                let p = place[o];
                if p == u32::MAX || p as usize > k {
                    continue;
                }
                let (ra, rb) = (join.root(k), join.root(p as usize));
                if ra == rb {
                    continue;
                }
                let (ma, mb) = (mark[ra], mark[rb]);
                join.join(ra, rb);
                mark[ra.min(rb)] = ma.min(mb);
                if ma != u32::MAX && mb != u32::MAX {
                    let (a, b) = (ma.min(mb) as usize, ma.max(mb) as usize);
                    spots.push(Spot { a, b, cell: i, d2: d2[i] });
                }
            }
        }
    }
    spots
}

/// The shortest way from one cell to another through the air with at least
/// this clearance (squared): the cells in order.
pub fn way(g: &Grid, d2: &[i32], air: &[bool], from: usize, to: usize, least: i32) -> Vec<usize> {
    let mut back = vec![u32::MAX; air.len()];
    back[to] = to as u32;
    let mut now = vec![to];
    let stride = [1, g.n[0], g.n[0] * g.n[1]];
    while back[from] == u32::MAX && !now.is_empty() {
        let mut next = Vec::new();
        for i in now {
            let c = g.cell(i);
            for a in 0..3 {
                for (ok, o) in [
                    (c[a] > 0, i.wrapping_sub(stride[a])),
                    (c[a] + 1 < g.n[a], i + stride[a]),
                ] {
                    if ok && back[o] == u32::MAX && air[o] && d2[o] >= least {
                        back[o] = i as u32;
                        next.push(o);
                    }
                }
            }
        }
        now = next;
    }
    let mut out = Vec::new();
    if back[from] != u32::MAX {
        out.push(from);
        while *out.last().expect("a cell") != to {
            out.push(back[*out.last().expect("a cell")] as usize);
        }
    }
    out
}

/// Joins the places where a body can stand: a cell of air with rock under it.
/// One step goes to one of the eight cells beside it, and at most one cell up
/// or down (45 degrees).
pub fn walks(g: &Grid, air: &[bool], rock: &[bool]) -> (Join, impl Fn(usize) -> bool) {
    let sy = g.n[0];
    let stand: Vec<bool> = (0..air.len()).map(|i| i >= sy && air[i] && g.cell(i)[1] > 0 && rock[i - sy]).collect();
    let mut join = Join::new(air.len());
    for i in (0..air.len()).filter(|i| stand[*i]) {
        let c = g.cell(i).map(|v| v as i64);
        for (dx, dz) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
            for dy in -1..=1 {
                let q = [c[0] + dx, c[1] + dy, c[2] + dz];
                if (0..3).all(|a| q[a] >= 0 && q[a] < g.n[a] as i64) {
                    let o = g.index(q.map(|v| v as usize));
                    if stand[o] {
                        join.join(i, o);
                    }
                }
            }
        }
    }
    (join, move |i| stand[i])
}

/// The pieces, the loops and the closed hollows of a set of cells that join
/// through their faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub pieces: i64,
    pub loops: i64,
    pub islands: i64,
}

pub fn shape_of(g: &Grid, air: &[bool]) -> Shape {
    let [nx, ny, nz] = g.n;
    let (sy, sz) = (nx, nx * ny);
    let mut chi = 0i64;
    let mut inside = Join::new(air.len());
    let mut outside = Join::new(air.len() + 1);
    let sky = air.len();
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let i = x + sy * y + sz * z;
                let (bx, by, bz) = (x + 1 < nx, y + 1 < ny, z + 1 < nz);
                if !air[i] {
                    if x == 0 || y == 0 || z == 0 || !bx || !by || !bz {
                        outside.join(i, sky);
                    }
                    // Rock joins also over edges and corners: 13 of the 26
                    // neighbours, the others see this cell.
                    for (dx, dy, dz) in BEFORE {
                        let (a, b, c) = (x as i64 + dx, y as i64 + dy, z as i64 + dz);
                        if a < 0 || b < 0 || c < 0 || a >= nx as i64 || b >= ny as i64 {
                            continue;
                        }
                        let o = a as usize + sy * b as usize + sz * c as usize;
                        if !air[o] {
                            outside.join(i, o);
                        }
                    }
                    continue;
                }
                let on = |a: usize, b: usize, c: usize| air[i + a + b * sy + c * sz];
                let (x1, y1, z1) = (bx && on(1, 0, 0), by && on(0, 1, 0), bz && on(0, 0, 1));
                for (yes, o) in [(x1, i + 1), (y1, i + sy), (z1, i + sz)] {
                    if yes {
                        inside.join(i, o);
                    }
                }
                let xy = x1 && y1 && on(1, 1, 0);
                let xz = x1 && z1 && on(1, 0, 1);
                let yz = y1 && z1 && on(0, 1, 1);
                let all = xy && xz && yz && on(1, 1, 1);
                chi += 1 - (x1 as i64 + y1 as i64 + z1 as i64) + (xy as i64 + xz as i64 + yz as i64)
                    - all as i64;
            }
        }
    }
    let pieces = (0..air.len()).filter(|i| air[*i] && inside.root(*i) == *i).count() as i64;
    let out = outside.root(sky);
    let islands = (0..air.len())
        .filter(|i| !air[*i] && outside.root(*i) == *i && *i != out)
        .count() as i64;
    Shape { pieces, loops: pieces + islands - chi, islands }
}

const BEFORE: [(i64, i64, i64); 13] = [
    (-1, 0, 0),
    (-1, -1, 0),
    (0, -1, 0),
    (1, -1, 0),
    (-1, -1, -1),
    (0, -1, -1),
    (1, -1, -1),
    (-1, 0, -1),
    (0, 0, -1),
    (1, 0, -1),
    (-1, 1, -1),
    (0, 1, -1),
    (1, 1, -1),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(n: usize) -> Grid {
        Grid { n: [n; 3], origin: [0.0; 3], step: 1.0 }
    }

    /// A ring, a ball with a hollow, and two balls.
    #[test]
    fn known_shapes() {
        let g = grid(40);
        let make = |f: &dyn Fn(f32, f32, f32) -> bool| -> Shape {
            let air: Vec<bool> = (0..g.cells())
                .map(|i| {
                    let p = g.at(i);
                    f(p[0] - 19.5, p[1] - 19.5, p[2] - 19.5)
                })
                .collect();
            shape_of(&g, &air)
        };
        let ring = make(&|x, y, z| ((x * x + z * z).sqrt() - 11.0).hypot(y) < 4.0);
        assert_eq!(ring, Shape { pieces: 1, loops: 1, islands: 0 });
        let shell = make(&|x, y, z| (7.0..14.0).contains(&(x * x + y * y + z * z).sqrt()));
        assert_eq!(shell, Shape { pieces: 1, loops: 0, islands: 1 });
        let two = make(&|x, y, z| ((x.abs() - 9.0).powi(2) + y * y + z * z).sqrt() < 6.0);
        assert_eq!(two, Shape { pieces: 2, loops: 0, islands: 0 });
    }

    /// Two rooms with a wide way and a narrow way: the wide one counts.
    #[test]
    fn narrowest_spot() {
        let g = grid(48);
        let air: Vec<bool> = (0..g.cells())
            .map(|i| {
                let p = g.at(i);
                let room = |x: f32| (p[0] - x).hypot(p[1] - 24.0).hypot(p[2] - 24.0) < 9.0;
                let way = |y: f32, r: f32| {
                    (10.0..38.0).contains(&p[0]) && (p[1] - y).hypot(p[2] - 24.0) < r
                };
                room(10.0) || room(38.0) || way(20.0, 1.6) || way(28.0, 3.6)
            })
            .collect();
        let rock: Vec<bool> = air.iter().map(|a| !a).collect();
        let d2 = clearance2(&g, &rock, 16);
        let marks = [g.index([10, 24, 24]), g.index([38, 24, 24])];
        let s = widest_ways(&g, &d2, &air, &marks);
        assert_eq!(s.len(), 1);
        let r = (s[0].d2 as f32).sqrt() - 0.5;
        assert!((r - 3.6).abs() < 0.6, "{r}");
        assert_eq!(g.cell(s[0].cell)[1], 28);
    }
}
