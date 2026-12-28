//! E31: the net of ways of a world. `ways 301-340` prints one line for each
//! world, `ways 304 PLAN.png` also draws it.
use lab_land::{eye, list, net, world};
use net::{Grid, CELL_M};
use std::collections::HashSet;
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    for seed in list(&a[0]) {
        let g = world(seed);
        let (z, h) = (&g.zone, &g.zone.heights);
        let rocks = bf_worldgen::rocks::place(z, Some(&g.caves), &g.obstacles, &g.recipe);
        let holes = g.caves.hole_mask(h, 2);
        let deep = |x: f32, y: f32| z.water.at(h, x, y).filter(|w| w.depth > 0.25).map(|w| w.level);
        let half = h.size as f32 * 0.5;
        let hole = |x: f32, y: f32| holes[(y + half) as usize * h.size + (x + half) as usize];
        let t = Instant::now();
        let mut grid = Grid::new(h, deep, |x, y| hole(x, y) != 0);
        let grid_ms = t.elapsed().as_secs_f32() * 1000.0;

        // The places, the best first.
        let mut want: Vec<(&str, f32, f32)> = Vec::new();
        let (sx, sz) = z.start_point();
        want.push(("start", sx, sz));
        let near = |x: f32, y: f32| x.hypot(y) < 560.0;
        let mut few = |name: &'static str, most: usize, all: Vec<[f32; 2]>| {
            let mut n = 0;
            for p in all {
                if n < most && near(p[0], p[1])
                    && want.iter().all(|w| (w.1 - p[0]).hypot(w.2 - p[1]) > 60.0)
                {
                    want.push((name, p[0], p[1]));
                    n += 1;
                }
            }
        };
        few("cave", 4, g.caves.mouths().map(|m| [m.pos[0] - 6.0 * m.facing[0], m.pos[2] - 6.0 * m.facing[1]]).collect());
        few("giant", 3, rocks.giants.list.iter().filter(|g| !g.cave).map(|g| {
            let (x, y) = (g.origin[0], g.origin[2]);
            let d = (sx - x).hypot(sz - y).max(1.0);
            let r = 0.5 * g.reach_m.min(20.0);
            [x + (sx - x) / d * r, y + (sz - y) / d * r]
        }).collect());
        let mut falls: Vec<_> = z.water.falls.iter().collect();
        falls.sort_by(|a, b| b.height_m.total_cmp(&a.height_m));
        few("fall", 2, falls.iter().map(|f| { let p = f.bottom(); [p[0], p[2]] }).collect());
        // The shores of the lakes, where they are nearest to the start.
        let mut shore = std::collections::BTreeMap::new();
        for c in 0..grid.y.len() {
            if grid.y[c].is_nan() {
                continue;
            }
            let [x, y] = grid.place(c);
            if let Some(b) = z.water.body_at(x + 2.0, y).or(z.water.body_at(x, y + 2.0)) {
                if b.area_m2 > 900.0 {
                    let d = (x - sx).hypot(y - sz);
                    let e = shore.entry(b.number).or_insert((d, [x, y], b.area_m2));
                    if d < e.0 {
                        *e = (d, [x, y], b.area_m2);
                    }
                }
            }
        }
        let mut shore: Vec<_> = shore.into_values().collect();
        shore.sort_by(|a, b| b.2.total_cmp(&a.2));
        few("shore", 2, shore.iter().map(|s| s.1).collect());
        let top = (0..grid.y.len()).filter(|c| grid.foot[*c]).max_by(|a, b| grid.y[*a].total_cmp(&grid.y[*b]));
        few("top", 1, top.map(|c| grid.place(c)).into_iter().collect());

        // What the bear reaches on foot from the start, and with climbs.
        let start = grid.node(sx, sz).expect("the start is ground to stand on");
        grid.climb = false;
        let walked = grid.search(&[start], f32::INFINITY);
        grid.climb = true;
        // Full stamina lasts for 21 m of wall (`climb.rs`).
        grid.highest = 18.0;
        let all = grid.search(&[start], f32::INFINITY);
        let dry = (0..grid.y.len()).filter(|c| grid.y[*c].is_finite() && !grid.swim[*c]).count();
        let ground = grid.foot.iter().filter(|f| **f).count();
        let on_foot = (0..grid.y.len()).filter(|c| grid.foot[*c] && walked.cost[*c].is_finite()).count();
        let mut nodes = Vec::new();
        let mut names = Vec::new();
        let mut off = Vec::new();
        let mut places_on_foot = 0;
        for (name, x, y) in &want {
            match grid.node(*x, *y).filter(|c| all.cost[*c].is_finite()) {
                Some(c) if !nodes.contains(&c) => {
                    places_on_foot += usize::from(walked.cost[c].is_finite());
                    nodes.push(c);
                    names.push(*name);
                }
                Some(_) => {}
                None => off.push(*name),
            }
        }
        let t = Instant::now();
        let links = net::net(&grid, &nodes, 1.4);
        let ms = t.elapsed().as_secs_f32() * 1000.0;

        // Against the best direct ways.
        let k = nodes.len();
        let mut over = vec![f32::INFINITY; k * k];
        for i in 0..k {
            over[i * k + i] = 0.0;
        }
        for l in &links {
            let [a, b] = l.ends;
            over[a * k + b] = over[a * k + b].min(l.effort);
            over[b * k + a] = over[a * k + b];
        }
        for m in 0..k {
            for i in 0..k {
                for j in 0..k {
                    over[i * k + j] = over[i * k + j].min(over[i * k + m] + over[m * k + j]);
                }
            }
        }
        let (mut sum, mut worst, mut pairs) = (0.0, 0.0f32, 0.0);
        for i in 0..k {
            let s = grid.search(&[nodes[i]], f32::INFINITY);
            for j in i + 1..k {
                let r = over[i * k + j] / s.cost[nodes[j]];
                sum += r;
                worst = worst.max(r);
                pairs += 1.0;
            }
        }
        let (n, middle) = (grid.n, grid.half);
        let at = move |c: usize| [((c % n) as f32 - middle) * CELL_M, ((c / n) as f32 - middle) * CELL_M];
        let long = |ways: &mut dyn Iterator<Item = &Vec<usize>>| {
            let mut seen = HashSet::new();
            let mut m = 0.0;
            for w in ways {
                for p in w.windows(2) {
                    if seen.insert((p[0].min(p[1]), p[0].max(p[1]))) {
                        let (a, b) = (at(p[0]), at(p[1]));
                        m += (a[0] - b[0]).hypot(a[1] - b[1]);
                    }
                }
            }
            m
        };
        let net_m = long(&mut links.iter().map(|l| &l.way));

        // The slope of the ground under the ways, each 0.25 m.
        let mut steep_m = 0.0f32;
        let mut swum = 0;
        let (mut climbs, mut climbed_m, mut highest) = (0, 0.0f32, 0.0f32);
        let mut steepest = 0.0f32;
        for l in &links {
            let mut last = grid.y[l.way[0]];
            let mut run = 0.0;
            // One climb: from the last place on foot to the next one.
            let mut low = f32::NAN;
            for c in &l.way {
                if !grid.hard(*c) {
                    swum += usize::from(grid.swim[*c]);
                    if low.is_finite() {
                        let up = (grid.y[*c] - low).abs();
                        climbs += 1;
                        climbed_m += up;
                        highest = highest.max(up);
                        low = f32::NAN;
                    }
                    last = grid.y[*c];
                } else if low.is_nan() {
                    low = last;
                }
            }
            for p in l.way.windows(2) {
                let (a, b) = (grid.place(p[0]), grid.place(p[1]));
                let d = (a[0] - b[0]).hypot(a[1] - b[1]);
                let n = (d / 0.25).ceil() as i32;
                for i in 0..n {
                    let t = i as f32 / n as f32;
                    let (x, y) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
                    let g = |u: f32, v: f32| h.sample_world(x + u, y + v);
                    let s = ((g(0.125, 0.0) - g(-0.125, 0.0)) * 4.0).hypot((g(0.0, 0.125) - g(0.0, -0.125)) * 4.0);
                    steepest = steepest.max(s);
                    run = if s > net::STEEPEST { run + d / n as f32 } else { 0.0 };
                    steep_m = steep_m.max(run);
                }
            }
        }

        // The four rounds of round 1.
        let t = Instant::now();
        let mut old_m = 0.0;
        // It takes long, so only in every fourth world.
        for round in 0..if seed % 4 == 1 { 4 } else { 0 } {
            let mut ways: Vec<Vec<usize>> = Vec::new();
            for i in 0..k {
                let s = grid.search(&[nodes[i]], f32::INFINITY);
                ways.extend((i + 1..k).map(|j| s.way(nodes[j])));
            }
            if round == 3 {
                old_m = long(&mut ways.iter());
            }
            let mut used = vec![0.0f32; grid.y.len()];
            for c in ways.iter().flatten() {
                used[*c] += 1.0;
            }
            let old = std::mem::replace(&mut grid.wear, vec![0.0; used.len()]);
            for c in 0..used.len() {
                if used[c] > 0.0 {
                    let w = used[c] / (used[c] + 1.5);
                    for (d, part) in [(0i32, 1.0), (1, 0.6), (-1, 0.6), (grid.n as i32, 0.6), (-(grid.n as i32), 0.6)] {
                        let q = (c as i32 + d) as usize;
                        grid.wear[q] = grid.wear[q].max(0.65 * w * part);
                    }
                }
            }
            for (w, o) in grid.wear.iter_mut().zip(old) {
                *w += 0.35 * o;
            }
        }
        let old_ms = t.elapsed().as_secs_f32() * 1000.0;
        println!(
            "{seed} {} places {k} off {} links {} loops {} | grid_ms {grid_ms:.0} net_ms {ms:.0} rounds_ms {old_ms:.0} | round {:.2} worst {worst:.2} | net_m {net_m:.0} rounds_m {old_m:.0} | steepest {:.0} steep_m {steep_m:.2} | climbs {climbs} climbed_m {climbed_m:.0} highest {highest:.1} swum_m {} | ground {:.2} on_foot {:.2} places_on_foot {places_on_foot} | off {off:?}",
            z.land.as_ref().map_or("", |l| l.kind.name()).replace(' ', "_"),
            off.len(),
            links.len(),
            links.len() + 1 - k.min(links.len() + 1),
            if pairs > 0.0 { sum / pairs } else { 1.0 },
            steepest.atan().to_degrees(),
            2 * swum,
            ground as f32 / dry as f32,
            on_foot as f32 / ground as f32,
        );
        if let Some(out) = a.get(1) {
            const W: usize = 1168;
            let mut px = vec![[0u8; 3]; W * W];
            for j in 0..W {
                for i in 0..W {
                    let (x, y) = (i as f32 - 584.0, j as f32 - 584.0);
                    let g = |x, y| h.sample_world(x, y);
                    let (dx, dy) = (g(x + 1.0, y) - g(x - 1.0, y), g(x, y + 1.0) - g(x, y - 1.0));
                    let l = 190.0 - 80.0 * (dx + dy) / (1.0 + dx.hypot(dy));
                    let l = if dx.hypot(dy) * 0.5 > net::STEEPEST { l * 0.45 } else { l };
                    let c = if z.water.body_at(x, y).is_some() { [70.0, 110.0, 180.0] } else { [l, l * 0.97, l * 0.9] };
                    px[j * W + i] = c.map(|v: f32| v.clamp(0.0, 255.0) as u8);
                }
            }
            let mut dot = |c: [f32; 2], r: i32, col: [u8; 3]| {
                for b in -r..=r {
                    for a in -r..=r {
                        let (i, j) = (c[0] as i32 + 584 + a, c[1] as i32 + 584 + b);
                        if a * a + b * b <= r * r && (0..W as i32).contains(&i) && (0..W as i32).contains(&j) {
                            px[j as usize * W + i as usize] = col;
                        }
                    }
                }
            };
            for l in &links {
                for p in l.way.windows(2) {
                    let (a, b) = (grid.place(p[0]), grid.place(p[1]));
                    let col = if (0..2).all(|k| !grid.hard(p[k])) { [200, 40, 20] } else { [250, 240, 60] };
                    for t in 0..4 {
                        let t = t as f32 / 4.0;
                        dot([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], 2, col);
                    }
                }
            }
            for c in &nodes {
                dot(grid.place(*c), 9, [20, 20, 20]);
                dot(grid.place(*c), 7, [250, 210, 60]);
            }
            eye::save(out, W, px.as_flattened());
        }
    }
}
