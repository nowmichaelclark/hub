//! E20: the check with the caves alone: its cost, and its traps.
//! `cargo run --release --bin way_quick [a-b] [where] [plain]`

use bf_worldgen::cave_mesh::CaveWorld;
use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::ms;
use lab::ways::World;
use lab::ways_quick::quick;

fn main() {
    lab::machine();
    let arg = std::env::args().nth(1).unwrap_or("1-5".into());
    let (a, b) = arg.split_once('-').map_or_else(|| (arg.parse().unwrap(), arg.parse().unwrap()), |(a, b)| (a.parse::<u32>().unwrap(), b.parse().unwrap()));
    let plain = std::env::args().any(|a| a == "plain");
    let base = Base::default();
    for seed in a..=b {
        let (t0, g) = ms(|| game_zone_of(&if plain { ZoneRecipe::plain(seed, &base) } else { ZoneRecipe::seeded(seed, 0, 0, &base) }));
        let (t1, (cave, tri)) = ms(|| {
            let cave = CaveWorld::new(g.caves.clone(), g.zone.heights.clone(), g.zone.ground_colours());
            let tri = World::cave_triangles(&cave);
            (cave, tri)
        });
        let (t2, traps) = ms(|| quick(&cave, &tri));
        let big: Vec<_> = traps.iter().filter(|t| t.area_m2 >= 4.0).collect();
        println!("seed {seed}: zone {t0:.0} ms, meshes {t1:.0} ms, check {t2:.0} ms ({:.2} of both) | {} triangles, {} traps, {:.0} m2:{}", t2 / (t0 + t1), tri.len(), big.len(), big.iter().map(|t| t.area_m2).sum::<f32>(), big.iter().map(|t| format!(" {:.0}", t.area_m2)).collect::<String>());
        if std::env::args().any(|a| a == "where") {
            for t in &big {
                // The cave of a trap: the one with a mouth or a node nearest to it.
                let far = |p: &[f32; 3]| (0..3).map(|k| (p[k] - t.at[k]).powi(2)).sum::<f32>();
                let s = g.caves.systems.iter().min_by(|a, b| {
                    let d = |s: &bf_worldgen::caves::CaveSystem| s.nodes.iter().map(|n| far(&n.pos)).fold(f32::MAX, f32::min);
                    d(a).total_cmp(&d(b))
                });
                let s = s.unwrap();
                println!("  {:.0} m2 at {:.0?}: {:?}, mouths {}", t.area_m2, t.at, s.kind, s.mouths.iter().map(|m| format!("{:?} {:.0} m up, {:.0} m wide; ", m.kind, m.pos[1] - t.at[1], 2.0 * m.radius_m)).collect::<String>());
            }
        }
    }
}
