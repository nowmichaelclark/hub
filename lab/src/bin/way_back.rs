//! E20: places that the bear can enter and not leave.
//! `cargo run --release --bin way_back [seeds] [plain]`, for example `1,2,3` or `1-50`.

use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::ways::{Kind, Trap, World};

fn main() {
    lab::machine();
    let arg = std::env::args().nth(1).unwrap_or("1-5".into());
    let plain = std::env::args().nth(2).is_some_and(|a| a == "plain");
    let seeds: Vec<u32> = match arg.split_once('-') {
        Some((a, b)) => (a.parse().unwrap()..=b.parse().unwrap()).collect(),
        None => arg.split(',').map(|s| s.parse().unwrap()).collect(),
    };
    for seed in seeds {
        let base = Base::default();
        let recipe = if plain { ZoneRecipe::plain(seed, &base) } else { ZoneRecipe::seeded(seed, 0, 0, &base) };
        let w = World::new(&recipe);
        let (t, (ahead, back, traps)) = lab::ms(|| w.traps());
        let sum = |f: &dyn Fn(usize) -> bool, from: usize, to: usize| -> f32 {
            (from..to).filter(|&i| w.kind[i] == Kind::Rest && f(i)).map(|i| w.area[i]).sum()
        };
        let end = w.pos.len();
        let come = |i: usize| ahead[i].is_finite();
        let stuck = |i: usize| ahead[i].is_finite() && !back[i].is_finite();
        let caves = sum(&|_| true, w.ground, end).max(1.0);
        // The systems that hold a trap.
        let of = |t: &Trap| {
            t.nodes.iter().filter(|&&i| w.kind[i as usize] == Kind::Rest).step_by(7).find_map(|&i| {
                let p = w.pos[i as usize];
                w.g.caves.chamber_at([p[0], p[1] + 1.0, p[2]]).map(|c| c.system)
            })
        };
        println!(
            "seed {seed}: ms {:.0} {:.0} {:.0} {t:.0} | ground reached {:.3} stuck {:.4} | caves {caves:.0} m2 reached {:.3} stuck {:.4} | systems {} | traps {} | perch {} at {:.0} m",
            w.ms[0], w.ms[1], w.ms[2],
            sum(&come, 0, w.ground) / sum(&|_| true, 0, w.ground), sum(&stuck, 0, w.ground) / sum(&|_| true, 0, w.ground),
            sum(&come, w.ground, end) / caves, sum(&stuck, w.ground, end) / caves,
            w.g.caves.systems.len(),
            traps.iter().filter(|t| t.rest_m2 >= 4.0).count(), w.perch, w.pos[w.start as usize][1],
        );
        for t in traps.iter().filter(|t| t.rest_m2 >= 4.0) {
            let sys = of(t).map(|s| &w.g.caves.systems[s]);
            println!(
                "  trap {seed} {} {:.0} m2 {:?} {:.2} breaths at ({:.0}, {:.0}, {:.0}) size {:.0} x {:.0} x {:.0} | {}",
                if t.cave * 2 > t.nodes.len() { "cave" } else { "ground" }, t.rest_m2, t.why, t.breaths,
                (t.lo[0] + t.hi[0]) / 2.0, t.lo[1], (t.lo[2] + t.hi[2]) / 2.0,
                t.hi[0] - t.lo[0], t.hi[1] - t.lo[1], t.hi[2] - t.lo[2],
                sys.map_or("-".into(), |s| format!("{:?} {} mouths {:?}", s.kind, s.mouths.len(), s.mouths.iter().map(|m| format!("{:?}", m.kind)).collect::<std::collections::BTreeSet<_>>())),
            );
        }
    }
}
