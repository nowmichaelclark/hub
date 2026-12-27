//! The one function of the game's `motion.rs` that the animation needs.
pub fn angle_difference(from: f32, to: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let d = (to - from).rem_euclid(tau);
    if d > std::f32::consts::PI { d - tau } else { d }
}
