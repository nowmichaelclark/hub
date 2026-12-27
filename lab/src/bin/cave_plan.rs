//! The plan of one cave system in words: its mouths, nodes and ways.
//!
//!     cargo run --release --bin cave_plan -- seed system

use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};

fn main() {
    let n = |k: usize| std::env::args().nth(k).expect("seed and system").parse::<u32>().expect("a number");
    let g = game_zone_of(&ZoneRecipe::seeded(n(1), 0, 0, &Base::default()));
    let s = &g.caves.systems[n(2) as usize];
    for m in &s.mouths {
        println!("mouth {:?} at node {}, {:.0?}, radius {:.1}", m.kind, m.node, m.pos, m.radius_m);
    }
    for (i, c) in s.nodes.iter().enumerate() {
        println!("node {i} {:?} {:.0?} radius {:.1} floor {:.0}, value {:.2}", c.kind, c.pos, c.radius_m, c.floor_y, g.caves.cave_value(c.pos));
    }
    for (i, e) in s.edges.iter().enumerate() {
        // The least room on the middle of the way.
        let mut worst = (f32::MIN, [0.0; 3]);
        for w in e.path.windows(2) {
            for k in 0..20 {
                let p: [f32; 3] = std::array::from_fn(|a| w[0][a] + (w[1][a] - w[0][a]) * k as f32 / 20.0);
                let v = g.caves.cave_value(p);
                if v > worst.0 && p[1] < g.zone.heights.sample_world(p[0], p[2]) {
                    worst = (v, p);
                }
            }
        }
        println!("way {i} {:?} {} to {}, radius {:.1} to {:.1}, {:.0} m long; most rock {:.1} at {:.0?}", e.kind, e.a, e.b, e.radius_start_m, e.radius_end_m, e.length_m, worst.0, worst.1);
    }
    println!("{} sponges, {} lakes, {} terraces, {} rocks, {} stones", s.extra.sponges.len(), s.extra.mounds.len(), s.extra.gours.len(), s.rocks.len(), s.stones.len());
}
