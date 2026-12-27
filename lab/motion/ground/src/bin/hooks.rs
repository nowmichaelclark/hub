//! M7a: what a spike on a rope can reach. `cargo run --release --bin hooks`
//! (seeds 1 to 24), after `lab/setup.sh 00`.
use bf_worldgen::caves::Caves;
use bf_worldgen::heightmap::HeightMap;
use bf_worldgen::recipe::{Base, ZoneRecipe};

const LONG: [f32; 5] = [5.0, 8.0, 10.0, 15.0, 20.0];
/// The bear throws from its chest.
const CHEST: f32 = 0.3;

fn unit(n: &mut u64) -> f32 {
    *n = n.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *n;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}
/// For each length: how high the best hook is over the feet, and if the rock
/// there hangs over (a roof).
fn look(air: &dyn Fn([f32; 3]) -> f32, feet: [f32; 3]) -> [(f32, bool); 5] {
    let from = [feet[0], feet[1] + CHEST, feet[2]];
    let mut best = [(0.0f32, false); 5];
    for e in 0..12 {
        let up = (15.0 + 6.5 * e as f32).to_radians();
        for a in 0..16 {
            let t = a as f32 * std::f32::consts::TAU / 16.0;
            let d = [up.cos() * t.cos(), up.sin(), up.cos() * t.sin()];
            let mut far = 0.05;
            while far < 20.0 {
                let p = [from[0] + d[0] * far, from[1] + d[1] * far, from[2] + d[2] * far];
                let v = air(p);
                if v <= 0.0 {
                    let high = p[1] - feet[1];
                    let under = air([p[0], p[1] - 0.3, p[2]]) > 0.0 && air([p[0], p[1] + 0.3, p[2]]) < 0.0;
                    for (k, l) in LONG.iter().enumerate() { if far <= *l && high > best[k].0 { best[k] = (high, under); } }
                    break;
                }
                far += (v * 0.5).clamp(0.08, 1.5);
            }
        }
    }
    best
}
fn show(what: &str, all: &[[(f32, bool); 5]]) {
    println!("{what}: {} places", all.len());
    for (k, l) in LONG.iter().enumerate() {
        let mut h: Vec<f32> = all.iter().map(|b| b[k].0).collect();
        h.sort_by(f32::total_cmp);
        let n = all.len() as f32;
        println!("  rope {l:2.0} m: a hook 2 m up or more {:3.0}%, 5 m up or more {:3.0}% | best hook, middle {:.1} m | the best one hangs over {:3.0}%", 100.0 * h.iter().filter(|h| **h >= 2.0).count() as f32 / n, 100.0 * h.iter().filter(|h| **h >= 5.0).count() as f32 / n, h[h.len() / 2], 100.0 * all.iter().filter(|b| b[k].1).count() as f32 / n);
    }
}
fn main() {
    let (mut cave, mut steep, mut plain) = (vec![], vec![], vec![]);
    let mut wide = vec![];
    let out: Vec<_> = std::thread::scope(|s| {
        let h: Vec<_> = (0..4u32).map(|t| s.spawn(move || {
            let mut all = vec![];
            for seed in (1 + t..=24).step_by(4) {
                let recipe = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
                let zone = bf_worldgen::highlands::generate(recipe.zone_seed(), 2048, 1.0, &recipe.highlands);
                let caves = Caves::generate(&zone, &recipe.smoke, &recipe.caves);
                let g: &HeightMap = &zone.heights;
                let (mut c, mut st, mut pl, mut wi) = (vec![], vec![], vec![], vec![]);
                let field = |p: [f32; 3]| caves.air_value(g, p);
                for si in 0..caves.systems.len() {
                    let Some(tour) = (0..caves.systems[si].mouths.len()).find_map(|m| caves.tour_from(g, 400.0, si, m)) else { continue };
                    let mut far = 15.0;
                    while far < tour.length_m() {
                        let p = tour.at(far).pos;
                        let y = caves.floor_under(g, p, 60.0);
                        // Under the ground, not in the open.
                        if y > p[1] - 59.0 && g.sample_world(p[0], p[2]) > p[1] + 1.0 {
                            c.push(look(&field, [p[0], y, p[2]]));
                            // How far the nearest rock is to the side.
                            let near = (0..16).map(|a| { let t = a as f32 * 0.3927; let mut r = 0.1; while r < 60.0 { let v = field([p[0] + r * t.cos(), y + 0.5, p[2] + r * t.sin()]); if v <= 0.0 { break; } r += (v * 0.5).clamp(0.08, 2.0); } r }).fold(60.0, f32::min);
                            wi.push(near);
                        }
                        far += 20.0;
                    }
                }
                let mut n = u64::from(seed) * 17;
                let open = |p: [f32; 3]| p[1] - g.sample_world(p[0], p[2]);
                for _ in 0..4000 {
                    if st.len() + pl.len() >= 80 { break; }
                    let (x, z) = ((unit(&mut n) - 0.5) * 900.0, (unit(&mut n) - 0.5) * 900.0);
                    let slope = |x: f32, z: f32| ((g.sample_world(x + 0.5, z) - g.sample_world(x - 0.5, z)).hypot(g.sample_world(x, z + 0.5) - g.sample_world(x, z - 0.5))).atan().to_degrees();
                    if slope(x, z) > 45.0 || zone.water.body_at(x, z).is_some() { continue; }
                    let face = (0..16).any(|a| (1..=10).any(|r| slope(x + 2.0 * r as f32 * (a as f32 * 0.3927).cos(), z + 2.0 * r as f32 * (a as f32 * 0.3927).sin()) > 50.0));
                    let l = look(&open, [x, g.sample_world(x, z), z]);
                    if face { st.push(l) } else { pl.push(l) }
                }
                all.push((c, st, pl, wi));
            }
            all
        })).collect();
        h.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    for (c, s, p, w) in out { cave.extend(c); steep.extend(s); plain.extend(p); wide.extend(w); }
    show("caves, every 20 m of a way in", &cave);
    wide.sort_by(f32::total_cmp);
    println!("  the nearest wall to the side: middle {:.1} m, farthest tenth {:.1} m", wide[wide.len() / 2], wide[wide.len() * 9 / 10]);
    show("open ground with a face over 50 degrees within 20 m", &steep);
    show("other open ground", &plain);
}
