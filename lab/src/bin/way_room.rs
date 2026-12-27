//! E20: the cave rooms and tunnels around the traps of one seed.
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::ways::World;
use std::collections::HashMap;
fn main() {
    let seed: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let w = World::new(&ZoneRecipe::seeded(seed, 0, 0, &Base::default()));
    let (ahead, back, traps) = w.traps();
    let mut free = vec![f32::INFINITY; w.pos.len()];
    let known: Vec<u32> = (0..back.len()).filter(|&i| back[i] == 0.0).map(|i| i as u32).collect();
    let mut climbs = HashMap::new();
    w.spread_by(&mut free, &known, true, f32::INFINITY, Some((0.1, &mut climbs)));
    let state = |p: [f32; 3]| match w.floor_under([p[0], p[1] + 1.0, p[2]]) {
        None => "no floor".to_string(),
        Some(i) => { let i = i as usize; format!("floor y {:.0} {:?} {}{}", w.pos[i][1], w.kind[i], if ahead[i].is_finite() {"in"} else {"-"}, if back[i].is_finite() {" out"} else {""}) }
    };
    for t in traps.iter().filter(|t| t.rest_m2 >= 4.0).take(5) {
        // The climbs of the trap that need more than the bear has: the shortest.
        let mut hard: Vec<(f32, u32)> = t.nodes.iter().filter_map(|i| climbs.get(i).map(|c| (c.used, *i))).filter(|c| c.0 >= 1.0).collect();
        hard.sort_by(|a, b| a.0.total_cmp(&b.0));
        let worst = hard.first().map(|&(u, i)| (u, w.pos[i as usize].map(|v| v.round()), w.pos[*climbs[&i].way.last().unwrap() as usize].map(|v| v.round())));
        println!("trap {:.0} m2 {:?} lo {:?} hi {:?}; the easiest climb out: {:?}", t.rest_m2, t.why, t.lo.map(|v| v.round()), t.hi.map(|v| v.round()), worst);
        for (si, sys) in w.g.caves.systems.iter().enumerate() {
            for (ni, n) in sys.nodes.iter().enumerate() {
                let near = (0..3).all(|k| n.pos[k] + 5.0 > t.lo[k] - n.radius_m && n.pos[k] - 5.0 < t.hi[k] + n.radius_m) && (n.pos[0]-(t.lo[0]+t.hi[0])/2.0).hypot(n.pos[2]-(t.lo[2]+t.hi[2])/2.0) < n.radius_m;
                if !near { continue; }
                println!("  system {si} node {ni} {:?} at {:?} r {:.0} half height {:.0} floor {:.0}: {}", n.kind, n.pos.map(|v| v.round()), n.radius_m, n.half_height_m, n.floor_y, state(n.pos));
                for e in sys.edges.iter().filter(|e| e.a == ni || e.b == ni) {
                    let (p, r) = (&e.path, &e.radii);
                    let m = p.len() / 2;
                    let (p0, p1) = if e.a == ni { (p.first(), p.last()) } else { (p.last(), p.first()) };
                    if p.is_empty() { println!("    {:?} no path", e.kind); continue; }
                    println!("    {:?} to node {} here {:?} [{}] middle {:?} r {:.1} [{}] far {:?} [{}]", e.kind, if e.a == ni { e.b } else { e.a }, p0.unwrap().map(|v| v.round()), state(*p0.unwrap()), p[m].map(|v| v.round()), r[m], state(p[m]), p1.unwrap().map(|v| v.round()), state(*p1.unwrap()));
                }
            }
        }
    }
}
