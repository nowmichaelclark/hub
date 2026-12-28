//! E42: the ground round a place as numbers, `~` where water is.
//! `map_at SEED plain|rivers X Z STEP`
use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut r = ZoneRecipe::plain(a[0].parse().unwrap(), &Base::default());
    if a[1] == "rivers" {
        bf_worldgen::evolve::turn_on(&mut r.highlands);
    }
    let g = game_zone_of(&r);
    let z = &g.zone;
    let v: Vec<f32> = a[2..].iter().map(|s| s.parse().unwrap()).collect();
    for j in -11..=11 {
        for i in -11..=11 {
            let (x, y) = (v[0] + i as f32 * v[2], v[1] + j as f32 * v[2]);
            let w = z.water.at(&z.heights, x, y);
            let h = z.heights.sample_world(x, y);
            match w {
                Some(w) => print!("{:5.1}{} ", w.level, if w.body.kind == bf_worldgen::water::WaterKind::River { '~' } else { '=' }),
                None => print!("{h:5.1}  "),
            }
        }
        println!();
    }
    for f in &z.water.falls {
        let q = f.path[0];
        let e = f.path[f.path.len() - 1];
        if (q[0] - v[0]).hypot(q[2] - v[1]).min((e[0] - v[0]).hypot(e[2] - v[1])) < 60.0 {
            println!("{:?} {:?} body {} from {:.0?} to {:.0?} high {:.1} wide {:.1}", f.feature, f.form, f.body, q, e, f.height_m, f.width_m);
        }
    }
}
