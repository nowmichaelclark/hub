//! Hashes of the parts of the game's zones: ground, water, caves, obstacles,
//! start, rocks and plants. `lab-together SEEDS`, for example 1-12
use bf_worldgen::fingerprint::{game_zone_of, Fnv};
use bf_worldgen::recipe::{Base, ZoneRecipe};
use bf_worldgen::scatter::{chunk_instances, exclusions, Class};
use std::fmt::Write;

struct H(Fnv);
impl Write for H {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        for b in s.bytes() {
            self.0.u8(b);
        }
        Ok(())
    }
}
fn of(v: &dyn std::fmt::Debug) -> u64 {
    let mut h = H(Fnv::default());
    write!(h, "{v:?}").unwrap();
    h.0.finish()
}

fn main() {
    let a = std::env::args().nth(1).unwrap();
    let (lo, hi) = a.split_once('-').unwrap();
    for seed in lo.parse::<u32>().unwrap()..=hi.parse().unwrap() {
        for kind in ["plain", "planet"] {
            let base = Base::default();
            let r = if kind == "plain" { ZoneRecipe::plain(seed, &base) } else { ZoneRecipe::seeded(seed, 0, 0, &base) };
            let g = game_zone_of(&r);
            let z = &g.zone;
            let mut h = Fnv::default();
            h.f32s(&z.heights.data);
            let (sx, sz) = z.start_point();
            let ex = exclusions(z, &g.obstacles, &g.scatter);
            let mut props = [0u64; 3];
            let mut n = 0;
            for (k, class) in [Class::Rock, Class::Pebble, Class::Shrub].into_iter().enumerate() {
                let c = g.scatter.chunk_m(class);
                let e = (120.0 / c) as i32;
                let all: Vec<_> = (-e..e).flat_map(|j| (-e..e).map(move |i| (i, j))).flat_map(|(i, j)| chunk_instances(z, &g.scatter, &ex, class, i, j)).collect();
                n += all.len();
                props[k] = of(&all);
            }
            println!(
                "{kind} {seed} before {:016x} ground {:016x} water {:016x} caves {:016x} obstacles {:016x} start {sx:.0},{sz:.0} rocks {:016x} pebbles {:016x} plants {:016x} count {n}",
                g.heights_before_obstacles, h.finish(), of(&z.water), of(&g.caves.systems), of(&g.obstacles), props[0], props[1], props[2]
            );
        }
    }
}
