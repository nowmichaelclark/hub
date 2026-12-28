//! E42: one cave or hill stream, row by row: the water, the ground under it
//! and the width. `fall_line SEED plain|rivers X Z`
use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use bf_worldgen::waterfall_mesh::{sheet_of, FallParams};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut r = ZoneRecipe::plain(a[0].parse().unwrap(), &Base::default());
    if a[1] == "rivers" {
        bf_worldgen::evolve::turn_on(&mut r.highlands);
    }
    let g = game_zone_of(&r);
    let z = &g.zone;
    let (x, y): (f32, f32) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let p = FallParams::default();
    let near = |f: &&bf_worldgen::waterfalls::Waterfall| f.path.iter().map(|q| (q[0] - x).hypot(q[2] - y)).fold(f32::MAX, f32::min);
    let f = z.water.falls.iter().min_by(|a, b| near(a).total_cmp(&near(b))).unwrap();
    println!("{:?} high {:.1} long {:.1} wide {:.1} flow {:.2} joins {:?}", f.feature, f.height_m, f.length_m, f.width_m, f.unit_flow, f.joins);
    if let Some(s) = sheet_of(f, &z.water, &z.heights, &p) {
        let c = s.columns;
        for row in 0..s.positions.len() / c {
            let at = |j: usize| s.positions[row * c + j];
            let m = at(c / 2);
            if (m[0] - x).hypot(m[2] - y) > 25.0 {
                continue;
            }
            print!("{:7.1} {:7.1} water {:7.2} over ", m[0], m[2], m[1]);
            for j in [0, c / 4, c / 2, 3 * c / 4, c - 1] {
                let q = at(j);
                print!("{:5.2} ", q[1] - z.heights.sample_world(q[0], q[2]));
            }
            println!("wide {:.1}", (at(0)[0] - at(c - 1)[0]).hypot(at(0)[2] - at(c - 1)[2]));
        }
    }
}
