//! E20: what stands between a trap and the way back? A look at one seed.
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::ways::{Kind, World};
fn main() {
    let seed: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let w = World::new(&ZoneRecipe::seeded(seed, 0, 0, &Base::default()));
    let (ahead, back, traps) = w.traps();
    println!("start {:?} kind {:?}", w.pos[w.start as usize], w.kind[w.start as usize]);
    let inb = back.iter().take(w.ground).filter(|b| b.is_finite()).count();
    println!("ground with a way back: {inb}");
    for t in traps.iter().filter(|t| t.rest_m2 > 4.0).take(4) {
        println!("trap {:.0} m2 cave {} why {:?}", t.rest_m2, t.cave, t.why);
        let mut border: Vec<(f32, u32, u32)> = Vec::new();
        for &i in &t.nodes {
            w.near(i, |j| if back[j as usize].is_finite() && w.kind[j as usize] != Kind::Bare {
                border.push((w.pos[j as usize][1] - w.pos[i as usize][1], i, j));
            });
        }
        border.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!(" border steps {}", border.len());
        for &(dy, i, j) in border.iter().take(6) {
            let (i, j) = (i as usize, j as usize);
            println!("  up {dy:.2} from {:?} {:?} {:.0} deg grip {:.2} wet {} to {:?} {:?} {:.0} deg grip {:.2} wet {} step {:.2} ahead {}", w.pos[i], w.kind[i], w.deg[i], w.grip[i], w.wet[i], w.pos[j], w.kind[j], w.deg[j], w.grip[j], w.wet[j], w.step(i as u32, j as u32), ahead[j]);
        }
        let bare = t.nodes.iter().filter(|&&i| w.kind[i as usize] == Kind::Bare).count();
        println!(" bare nodes in it {bare} of {}", t.nodes.len());
    }
}
