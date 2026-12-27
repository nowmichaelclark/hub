//! E34: how much of the ground the pattern of the plants covers, and what it costs.
//! `growth 301-340`, and `growth 301-340 views` prints where to look at it.
use lab_land::{land, list};
use bf_worldgen::scatter::{chunk_instances, exclusions, Class, Instance};
use std::time::Instant;

fn main() {
    let views = std::env::args().nth(2).is_some();
    if std::env::args().nth(2).as_deref() == Some("count") {
        // How many worlds have rings, bands or none.
        let mut n = [0; 4];
        for seed in list(&std::env::args().nth(1).unwrap()) {
            let r = bf_worldgen::recipe::ZoneRecipe::seeded(seed, 0, 0, &Default::default());
            n[match r.highlands.growth.map(|g| g.pattern) {
                Some(bf_worldgen::growth::Pattern::Circles) => 0,
                Some(bf_worldgen::growth::Pattern::Bands) => 1,
                None => 2 + usize::from(r.scatter.plants[1].is_none()),
            }] += 1;
        }
        println!("rings {} bands {} plants with no pattern {} no plants {}", n[0], n[1], n[2], n[3]);
        return;
    }
    for seed in list(&std::env::args().nth(1).unwrap()) {
        let (mut z, r) = land(seed);
        if views {
            if let Some((v, score)) = view(&z) {
                println!("{seed},{:.0},{:.0},{:.0},-12,6 {score:.2} {:?}", v[0], v[1], v[2], z.growth.unwrap().pattern);
            }
            continue;
        }
        let look = |z: &bf_worldgen::Zone| {
            let mut ms: Vec<f32> = (0..3)
                .map(|_| {
                    let t = Instant::now();
                    std::hint::black_box(z.ground_colours_in(&r.looks.ground));
                    t.elapsed().as_secs_f32() * 1000.0
                })
                .collect();
            ms.sort_by(f32::total_cmp);
            let p = &r.scatter;
            let ex = exclusions(z, &[], p);
            let mut all: Vec<Instance> = Vec::new();
            for cy in -12..12 {
                for cx in -12..12 {
                    all.extend(chunk_instances(z, p, &ex, Class::Shrub, cx, cy));
                }
            }
            let most = (0..200)
                .map(|k| {
                    let u = |s: u32| bf_worldgen::noise::hash01(k, 5, s) * 2.0 - 1.0;
                    let (x, y) = (u(1) * 420.0, u(2) * 420.0);
                    all.iter().filter(|i| (i.pos[0] - x).hypot(i.pos[2] - y) < 110.0).count()
                })
                .max()
                .unwrap();
            (ms[1], all.len(), most)
        };
        let new = look(&z);
        let growth = z.growth.take();
        let old = look(&z);
        let (mut on, mut all) = (0, 0);
        if let Some(g) = &growth {
            for j in 0..292 {
                for i in 0..292 {
                    let (x, y) = (i as f32 * 4.0 - 584.0, j as f32 * 4.0 - 584.0);
                    if x.hypot(y) > 584.0 || z.water.body_at(x, y).is_some() {
                        continue;
                    }
                    all += 1;
                    let ground = z.ground_at(x, y);
                    let sand = z.dune_at(x, y);
                    on += u32::from((1.0 - ground.rock) * (1.0 - ground.sand) * (1.0 - sand) > 0.5
                        && g.at(x, y, z.heights.sample_world(x, y)) > 0.5);
                }
            }
        }
        println!("{seed} {:?} living {} covers {:.2} | colors_ms {:.0} was {:.0} | plants {} was {} | in sight {} was {}",
            growth.map(|g| g.pattern), r.scatter.plants[1].is_some(), on as f32 / all.max(1) as f32,
            new.0, old.0, new.1, old.1, new.2, old.2);
    }
}

/// The place whose view has the most of the pattern: (x, z, yaw).
fn view(z: &bf_worldgen::Zone) -> Option<([f32; 3], f32)> {
    let g = z.growth?;
    let h = |x: f32, y: f32| z.heights.sample_world(x, y);
    let mut best = ([0.0; 3], 0.0);
    for k in 0..6000 {
        let u = |s: u32| bf_worldgen::noise::hash01(k, 9, s) * 2.0 - 1.0;
        let (x, y, yaw) = (u(1) * 500.0, u(2) * 500.0, u(3) * 180.0);
        if z.water.body_at(x, y).is_some() {
            continue;
        }
        let (s, c) = yaw.to_radians().sin_cos();
        let eye = h(x, y) + 6.0;
        let mut score = 0.0;
        for d in 2..14 {
            for side in -3..=3 {
                let (d, w) = (d as f32 * 5.0, side as f32 * d as f32 * 0.8);
                let (px, py) = (x - s * d + c * w, y - c * d - s * w);
                let ground = z.ground_at(px, py);
                let clear = h(px, py) < eye - 1.0 - 0.02 * d;
                if clear && ground.rock < 0.3 && ground.sand < 0.3 && z.dune_at(px, py) < 0.2 && z.water.body_at(px, py).is_none() {
                    let on = g.at(px, py, h(px, py));
                    score += 0.5 + f32::from(u8::from(on > 0.6));
                }
            }
        }
        if score > best.1 {
            best = ([x, y, yaw], score);
        }
    }
    Some(best)
}
