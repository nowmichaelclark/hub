use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};
/// `slice seed x y z way`: a cut, 1 m a letter, 25 m to each side.
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect();
    let g = game_zone_of(&ZoneRecipe::seeded(a[0] as u32, 0, 0, &Base::default()));
    if a[4] > 90.0 {
        // `way` over 90: maps from above instead, one for each 2 m of height.
        for k in 0..8 {
            println!("y {}", a[2] - 2.0 * k as f32);
            for z in -13..=13 {
                let l: String = (-20..=20).map(|x| if g.caves.cave_value([a[1] + x as f32, a[2] - 2.0 * k as f32, a[3] + z as f32]) < 0.0 { '.' } else { '#' }).collect();
                println!("{l}");
            }
        }
        return;
    }
    for w in [0.0f32, 1.571] {
        let (s, c) = (a[4] + w).sin_cos();
        for y in (-22..14).rev() {
            let l: String = (-25..=25).map(|d| { let p = [a[1] + c * d as f32, a[2] + y as f32, a[3] + s * d as f32]; if g.caves.cave_value(p) < 0.0 { if y == 0 && d == 0 { 'o' } else { '.' } } else { '#' } }).collect();
            println!("{:5.0} {l}", a[2] + y as f32);
        }
        println!();
    }
}
