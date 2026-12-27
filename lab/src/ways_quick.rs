//! E20: the same question with the caves alone. It takes for granted that the
//! bear can go anywhere on the open ground, and asks for each place in a cave:
//! is there a way to a mouth? No ground node, no search for the main land.

use crate::ways::{climb_cost, CAVE_GRIP, HOLD_DEG, JUMP_OVER_M, JUMP_UP_M, SMOKE_M, SWIM_M, WALK_DEG};
use bf_worldgen::cave_mesh::CaveWorld;
use rayon::prelude::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

type P3 = [f32; 3];

pub struct Quick {
    pub area_m2: f32,
    /// The lowest place, and the middle of the trap in x and z.
    pub at: P3,
    pub nodes: Vec<u32>,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Rest,
    Climb,
    Bare,
}

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Lists by number: where the list of each number starts, and the lists.
fn lists(n: usize, pairs: &[(u32, u32)]) -> (Vec<u32>, Vec<u32>) {
    let mut start = vec![0u32; n + 1];
    for p in pairs {
        start[p.0 as usize + 1] += 1;
    }
    for i in 0..n {
        start[i + 1] += start[i];
    }
    let mut fill = start.clone();
    let mut out = vec![0u32; pairs.len()];
    for p in pairs {
        out[fill[p.0 as usize] as usize] = p.1;
        fill[p.0 as usize] += 1;
    }
    (start, out)
}

pub fn quick(cave: &CaveWorld, tri: &[[P3; 3]]) -> Vec<Quick> {
    let n = tri.len();
    let t0 = std::time::Instant::now();
    let mark = |w: &str| if std::env::var("LAB_TIMES").is_ok() { eprintln!("  {w} {:.0} ms", t0.elapsed().as_secs_f64() * 1e3) };
    let size = cave.ground.size;
    let half = size as f32 * 0.5;
    // Each triangle by itself: its middle, kind, slope, area, and if the open
    // ground is there.
    let face: Vec<(P3, Kind, f32, f32, bool, bool, P3)> = tri
        .par_iter()
        .map(|t| {
            let c: P3 = std::array::from_fn(|k| (t[0][k] + t[1][k] + t[2][k]) / 3.0);
            let (a, b) = (sub(t[2], t[0]), sub(t[1], t[0]));
            let m = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
            let l = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt().max(1e-12);
            let m = m.map(|v| v / l);
            let deg = m[1].clamp(-1.0, 1.0).acos().to_degrees();
            let level = cave.water.at(c[0], c[1], c[2], 0.0).map_or(f32::NEG_INFINITY, |w| w.level);
            let wet = level - c[1] > SWIM_M;
            let kind = if wet || deg <= WALK_DEG { Kind::Rest } else if deg <= HOLD_DEG { Kind::Climb } else { Kind::Bare };
            let open = cave.rim.at(c[0], c[2]) <= 3 && (cave.ground.sample_world(c[0], c[2]) - c[1]).abs() < 0.8 && c[0].hypot(c[2]) <= SMOKE_M && {
                let at = |v: f32| ((v + half).round() as usize).min(size - 1);
                cave.mask[at(c[2]) * size + at(c[0])] == 0
            };
            (if wet { [c[0], level - 0.18, c[2]] } else { c }, kind, deg, l * 0.5, open, wet, m)
        })
        .collect();
    mark("faces");
    // Weld the corners: sort them by place.
    let mut keys: Vec<(u64, u32)> = tri
        .par_iter()
        .enumerate()
        .flat_map_iter(|(i, t)| {
            t.iter().enumerate().map(move |(k, p)| {
                let q = p.map(|v| ((v * 64.0).round() as i64 + (1 << 20)) as u64 & 0x1F_FFFF);
                (q[0] << 42 | q[1] << 21 | q[2], (i * 3 + k) as u32)
            })
        })
        .collect();
    keys.par_sort_unstable();
    let mut corner = vec![0u32; n * 3];
    let mut first = Vec::with_capacity(n);
    for (i, k) in keys.iter().enumerate() {
        if i == 0 || keys[i - 1].0 != k.0 {
            first.push(i as u32);
        }
        corner[k.1 as usize] = first.len() as u32 - 1;
    }
    first.push(keys.len() as u32);
    let near = |i: u32, f: &mut dyn FnMut(u32)| {
        for v in &corner[i as usize * 3..][..3] {
            for k in &keys[first[*v as usize] as usize..first[*v as usize + 1] as usize] {
                let j = k.1 / 3;
                if j != i {
                    f(j);
                }
            }
        }
    };
    mark("weld");
    // Straight falls: columns of 1 m of the faces that look up.
    let cell = |x: i32, z: i32| ((x + (1 << 15)) as u32) << 16 | (z + (1 << 15)) as u32;
    let mut columns: Vec<(u32, u32)> = (0..n)
        .into_par_iter()
        .filter(|&i| face[i].6[1] > 0.02)
        .flat_map_iter(|i| {
            let lo = [0, 2].map(|k| tri[i].iter().map(|p| p[k]).fold(f32::INFINITY, f32::min).floor() as i32);
            let hi = [0, 2].map(|k| tri[i].iter().map(|p| p[k]).fold(f32::NEG_INFINITY, f32::max).floor() as i32);
            (lo[1]..=hi[1]).flat_map(move |z| (lo[0]..=hi[0]).map(move |x| (cell(x, z), i as u32)))
        })
        .collect();
    columns.par_sort_unstable();
    let under = |p: P3| -> Option<u32> {
        let c = cell(p[0].floor() as i32, p[2].floor() as i32);
        let from = columns.partition_point(|e| e.0 < c);
        let mut best: Option<(f32, u32)> = None;
        for e in columns[from..].iter().take_while(|e| e.0 == c) {
            if let Some(y) = crate::ways::over(&tri[e.1 as usize], p[0], p[2]) {
                if y < p[1] && best.is_none_or(|b| y > b.0) {
                    best = Some((y, e.1));
                }
            }
        }
        best.map(|b| b.1)
    };
    let falls: Vec<(u32, u32)> = (0..n)
        .into_par_iter()
        .filter_map(|i| {
            let (c, kind, _, _, _, wet, m) = face[i];
            if kind == Kind::Bare || wet {
                return None;
            }
            if kind == Kind::Rest {
                let mut edge = false;
                near(i as u32, &mut |j| edge |= face[j as usize].1 != Kind::Rest);
                if !edge {
                    return None;
                }
            }
            let l = m[0].hypot(m[2]).max(1e-6);
            let out = if kind == Kind::Climb { 0.25 } else { 0.0 };
            let p = [c[0] + m[0] / l * out, c[1] - 0.05, c[2] + m[2] / l * out];
            let j = under(p)?;
            let to = crate::ways::over(&tri[j as usize], p[0], p[2])?;
            (j as usize != i && crate::ways::free_fall(cave, p, to)).then_some((i as u32, j))
        })
        .collect();
    mark("falls");
    let (from_start, from) = lists(n, &falls);
    let back: Vec<(u32, u32)> = falls.iter().map(|f| (f.1, f.0)).collect();
    let (to_start, to) = lists(n, &back);
    let step = |a: u32, b: u32| -> f32 {
        let (p, q) = (&face[a as usize], &face[b as usize]);
        if p.5 && q.5 {
            return 0.0;
        }
        let d = sub(q.0, p.0);
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if d[1] < 0.0 && p.1 != Kind::Bare && q.1 != Kind::Bare {
            return 0.0;
        }
        let part = |f: &(P3, Kind, f32, f32, bool, bool, P3)| match f.1 {
            Kind::Rest => 0.0,
            Kind::Climb => climb_cost(f.2, CAVE_GRIP, (d[1] / l.max(1e-6)).clamp(-1.0, 1.0)) * l * 0.5,
            Kind::Bare => f32::INFINITY,
        };
        part(p) + part(q)
    };
    let search = |cost: &mut Vec<f32>, start: &[u32], home: bool| {
        let mut free = start.to_vec();
        for &s in start {
            cost[s as usize] = 0.0;
        }
        let mut q: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
        let mut done = vec![false; first.len()];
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
                if !(v < 1.0) {
                    return;
                }
                if face[j as usize].1 == Kind::Rest {
                    v = 0.0;
                }
                if v < cost[j as usize] {
                    cost[j as usize] = v;
                    if v == 0.0 { free.push(j) } else { q.push(Reverse((v.to_bits(), j))) }
                }
            };
            if face[i as usize].1 == Kind::Rest {
                // Flat ground costs nothing: the first face to come to a corner
                // speaks to all the other flat faces round it.
                for &v in &corner[i as usize * 3..][..3] {
                    let old = std::mem::replace(&mut done[v as usize], true);
                    for k in &keys[first[v as usize] as usize..first[v as usize + 1] as usize] {
                        let j = k.1 / 3;
                        if j != i && !(old && face[j as usize].1 == Kind::Rest) {
                            go(j, if home { step(j, i) } else { step(i, j) });
                        }
                    }
                }
            } else {
                near(i, &mut |j| go(j, if home { step(j, i) } else { step(i, j) }));
            }
            let (s, l) = if home { (&to_start, &to) } else { (&from_start, &from) };
            for &j in &l[s[i as usize] as usize..s[i as usize + 1] as usize] {
                go(j, 0.0);
            }
        }
    };
    mark("lists");
    let mouths: Vec<u32> = (0..n as u32).filter(|&i| face[i as usize].4 && face[i as usize].1 != Kind::Bare).collect();
    let (mut ahead, mut home) = (vec![f32::INFINITY; n], vec![f32::INFINITY; n]);
    rayon::join(|| search(&mut ahead, &mouths, false), || search(&mut home, &mouths, true));
    let stuck = |home: &[f32], i: usize| face[i].1 == Kind::Rest && ahead[i].is_finite() && !home[i].is_finite();
    mark("search");
    // A jump from a trap to a place with a way back opens it.
    loop {
        let open: Vec<u32> = (0..n)
            .into_par_iter()
            .filter(|&i| stuck(&home, i) && !face[i].5)
            .filter(|&i| {
                let p = face[i].0;
                let c = [(p[0] - JUMP_OVER_M).floor() as i32, (p[0] + JUMP_OVER_M).floor() as i32, (p[2] - JUMP_OVER_M).floor() as i32, (p[2] + JUMP_OVER_M).floor() as i32];
                (c[2]..=c[3]).any(|z| {
                    (c[0]..=c[1]).any(|x| {
                        let k = cell(x, z);
                        let from = columns.partition_point(|e| e.0 < k);
                        columns[from..].iter().take_while(|e| e.0 == k).any(|e| {
                            let j = e.1 as usize;
                            let d = sub(face[j].0, p);
                            home[j].is_finite() && face[j].1 != Kind::Bare && d[1] <= JUMP_UP_M && d[1] > -30.0 && d[0].hypot(d[2]) <= JUMP_OVER_M && {
                                let top = p[1].max(face[j].0[1]) + 0.35;
                                (0..=6).all(|s| {
                                    let t = s as f32 / 6.0;
                                    cave.caves.air_value(&cave.ground, [p[0] + d[0] * t, top, p[2] + d[2] * t]) > 0.1
                                })
                            }
                        })
                    })
                })
            })
            .map(|i| i as u32)
            .collect();
        if open.is_empty() {
            break;
        }
        search(&mut home, &open, true);
    }
    mark("jumps");
    // The parts that hang together.
    let mut seen = vec![false; n];
    let mut out = Vec::new();
    for s in 0..n {
        if seen[s] || !stuck(&home, s) {
            continue;
        }
        seen[s] = true;
        let mut todo = vec![s as u32];
        let mut t = Quick { area_m2: 0.0, at: [0.0, f32::INFINITY, 0.0], nodes: Vec::new() };
        while let Some(i) = todo.pop() {
            let f = &face[i as usize];
            t.nodes.push(i);
            if f.1 == Kind::Rest {
                t.area_m2 += f.3;
                t.at[0] += f.0[0] * f.3;
                t.at[2] += f.0[2] * f.3;
                t.at[1] = t.at[1].min(f.0[1]);
            }
            near(i, &mut |j| {
                let k = j as usize;
                if !seen[k] && ahead[k].is_finite() && !home[k].is_finite() {
                    seen[k] = true;
                    todo.push(j);
                }
            });
        }
        t.at[0] /= t.area_m2.max(1e-6);
        t.at[2] /= t.area_m2.max(1e-6);
        out.push(t);
    }
    out.sort_by(|a, b| b.area_m2.total_cmp(&a.area_m2));
    out
}
