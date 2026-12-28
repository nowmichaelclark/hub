use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};
/// `slice seed x y z way`: a cut, 1 m a letter, 25 m to each side.
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect();
    let g = game_zone_of(&ZoneRecipe::seeded(a[0] as u32, 0, 0, &Base::default()));
    for w in [0.0f32, 1.571] {
        let (s, c) = (a[4] + w).sin_cos();
        for y in (-22..14).rev() {
            let l: String = (-25..=25).map(|d| { let p = [a[1] + c * d as f32, a[2] + y as f32, a[3] + s * d as f32]; if g.caves.cave_value(p) < 0.0 { if y == 0 && d == 0 { 'o' } else { '.' } } else { '#' } }).collect();
            println!("{:5.0} {l}", a[2] + y as f32);
        }
        println!();
    }
}
