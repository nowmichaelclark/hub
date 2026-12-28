//! E23: where a great hall holds the bear. For each trap of the old kind of
//! cave: the ways of the plan that lead to it, and where they come in.
//! `cargo run --release --bin hall_ways 42,7 [seeded]`

use bf_worldgen::caves::{EdgeKind, NodeKind};
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::ways::{Kind, World};

fn main() {
    let seeded = std::env::args().any(|a| a == "seeded");
    for s in std::env::args().nth(1).unwrap().split(',') {
        let seed: u32 = s.parse().unwrap();
        let b = Base::default();
        let w = World::new(&if seeded { ZoneRecipe::seeded(seed, 0, 0, &b) } else { ZoneRecipe::plain(seed, &b) });
        let (ahead, back, traps) = w.traps();
        println!("seed {seed}: {} traps of 4 m2 and more", traps.iter().filter(|t| t.rest_m2 >= 4.0).count());
        // The state of the floor under a place: O open, X no way back, - none reached.
        let state = |p: [f32; 3]| match w.floor_under([p[0], p[1] + 1.0, p[2]]) {
            None => (' ', 0.0),
            Some(i) => {
                let k = i as usize;
                let c = if back[k].is_finite() { 'O' } else if ahead[k].is_finite() { 'X' } else { '-' };
                (c, w.pos[k][1])
            }
        };
        for (si, sys) in w.g.caves.systems.iter().enumerate() {
            let rooms: Vec<(usize, char)> = sys.nodes.iter().enumerate().filter(|(_, n)| n.kind == NodeKind::Chamber).map(|(i, n)| (i, state(n.pos).0)).collect();
            if !rooms.iter().any(|r| r.1 == 'X') {
                continue;
            }
            println!(" system {si} {:?}: rooms {}", sys.kind, rooms.iter().map(|(i, c)| format!("{i}{c} ")).collect::<String>());
            for (e, edge) in sys.edges.iter().enumerate() {
                let (a, b) = (state(sys.nodes[edge.a].pos), state(sys.nodes[edge.b].pos));
                if a.0 == 'O' && b.0 == 'X' || a.0 == 'X' && b.0 == 'O' {
                    println!("  JOIN edge {e} {:?} own {} {}{} floor {:.0} at {:.0?} - {}{} floor {:.0} at {:.0?} r {:.1}-{:.1}, {:.0} m", edge.kind, edge.own, edge.a, a.0, a.1, sys.nodes[edge.a].pos, edge.b, b.0, b.1, sys.nodes[edge.b].pos, edge.radius_start_m, edge.radius_end_m, edge.length_m);
                }
            }
            for (e, edge) in sys.edges.iter().enumerate().filter(|(_, e)| e.kind != EdgeKind::Inside) {
                let line: String = edge.path.iter().map(|p| state(*p).0).collect();
                let (p, q) = (edge.path[0], edge.path[edge.path.len() - 1]);
                if !line.contains('X') {
                    continue;
                }
                println!("  edge {e} {:?} {}-{} r {:.1}-{:.1} from y {:.0} to {:.0}, {:.0} m long: {line}", edge.kind, edge.a, edge.b, edge.radius_start_m, edge.radius_end_m, p[1], q[1], edge.length_m);
                if line.contains('O') {
                    for k in 1..edge.path.len() {
                        let (a, b) = (state(edge.path[k - 1]), state(edge.path[k]));
                        if a.0 != b.0 && (a.0 == 'X' || b.0 == 'X') {
                            println!("     changes at {:.0?} -> {:.0?}: floor {:.0} {} -> {:.0} {}", edge.path[k - 1], edge.path[k], a.1, a.0, b.1, b.0);
                        }
                    }
                }
            }
        }
        let _ = Kind::Rest;
    }
}
