/// What only the patched game has: the forms, by kind of cave.
fn extra(w: &CaveWorld) -> String {
    let mut out = String::new();
    let (mut n, mut tris, mut near) = (0, 0, f32::MAX);
    for s in &w.caves.systems {
        let d = &s.extra.drips;
        if d.is_empty() {
            continue;
        }
        out += &format!(" {}:{}", s.kind.name(), d.len());
        n += d.len();
        tris += d.iter().map(|d| d.triangles()).sum::<usize>();
        // The nearest thing in the way of a bear on a known way.
        let ways: Vec<(V3, f32)> = s.edges.iter().flat_map(|e| &e.path)
            .filter_map(|p| w.caves.floor_below(&w.ground, *p, 60.0).map(|f| (*p, f))).collect();
        for d in d {
            for (p, floor) in &ways {
                let floor = *floor;
                // The first ring is in the rock (`rooted`).
                for r in d.rings.iter().skip(1).filter(|r| r[0] > floor - 0.3 && r[0] < floor + 1.6) {
                    let free = (d.at[0] - p[0]).hypot(d.at[2] - p[2]) - r[1];
                    if free < 1.4 && std::env::var_os("KINDS").is_some() {
                        println!("  {free:.2} m: {} form at {:?} rings {:?} way {p:?} floor {floor:.1}", s.kind.name(), d.at, d.rings);
                    }
                    near = near.min(free);
                }
            }
        }
    }
    // The usual views in these caves, and how many show a form.
    let (mut looks, mut shown) = (0, 0);
    for (i, s) in w.caves.systems.iter().enumerate().filter(|s| !s.1.extra.drips.is_empty()) {
        let (l0, s0) = (looks, shown);
        for (eye, d) in views(&w.caves, &w.ground, i, 12) {
            looks += 1;
            shown += usize::from(s.extra.drips.iter().any(|q| {
                let to = sub([q.at[0], q.rings[q.rings.len() / 2][0], q.at[2]], eye);
                let far = dot(to, to).sqrt();
                far < 40.0 && dot(mul(to, 1.0 / far), d) > 0.82
                    && w.caves.ray_hit(&w.ground, eye, mul(to, 1.0 / far), far).is_none_or(|t| t > far - 1.2)
            }));
        }
        if std::env::var_os("KINDS").is_some() {
            println!("  {} forms {} views {} of {}", s.kind.name(), s.extra.drips.len(), shown - s0, looks - l0);
        }
    }
    format!(" | drips {n} tris {tris} nearest_way {near:.2} views {shown} of {looks} |{out}")
}

/// The views that show most dripstone, each in another cave if there are enough.
fn best(w: &CaveWorld, most: usize) -> Vec<(V3, V3)> {
    let mut all: Vec<(f32, usize, V3, V3)> = Vec::new();
    for (s, sys) in w.caves.systems.iter().enumerate() {
        if sys.extra.drips.is_empty() {
            continue;
        }
        for (eye, d) in views(&w.caves, &w.ground, s, 60) {
            for k in 0..8 {
                let (sn, c) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                let d = [d[0] * c - d[2] * sn, d[1], d[0] * sn + d[2] * c];
                let seen: f32 = sys.extra.drips.iter().map(|q| {
                    let to = sub([q.at[0], q.rings[q.rings.len() / 2][0], q.at[2]], eye);
                    let far = dot(to, to).sqrt();
                    let to = mul(to, 1.0 / far);
                    let free = far < 26.0 && far > 2.5 && dot(to, d) > 0.8
                        && w.caves.ray_hit(&w.ground, eye, to, far).is_none_or(|t| t > far - 1.2);
                    if free { (q.widest() * 4.0 + 0.5) * (1.0 - far / 40.0) } else { 0.0 }
                }).sum();
                all.push((seen, s, eye, d));
            }
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut out: Vec<(usize, V3, V3)> = Vec::new();
    for each in [1, 2, 9] {
        for (_, s, eye, d) in &all {
            if out.len() < most && out.iter().filter(|o| o.0 == *s).count() < each
                && out.iter().all(|o| dot(sub(o.1, *eye), sub(o.1, *eye)) > 60.0)
            {
                out.push((*s, *eye, *d));
            }
        }
    }
    out.into_iter().map(|o| (o.1, o.2)).collect()
}
