//! The joints and the tips of the default bear, as `bear_shape.rs` of the game has them.
use crate::math::Vec3;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PartId { Body, Head, LeftEar, RightEar, LeftArm, RightArm, LeftLeg, RightLeg }
impl PartId { pub fn name(self) -> &'static str { "" } }
#[derive(Default)]
pub struct Recipe;
pub struct Part { pub id: PartId, pub joint: Vec3, pub tip: Vec3 }
pub fn define(_: &Recipe) -> Vec<Part> {
    use PartId::*;
    let v = Vec3::new;
    let hip = 0.026 + 0.118;
    let k = 0.18 / 0.15;
    let mut p = vec![Part { id: Body, joint: v(0.0, hip + 0.06, 0.0), tip: v(0.0, hip + 0.1, -0.03) }];
    for (id, s) in [(LeftArm, 1.0), (RightArm, -1.0)] {
        let sh = v(0.056 * s, hip + 0.117, 0.0);
        p.push(Part { id, joint: sh, tip: sh + v(0.023 * s, -0.124 * k - 0.019, 0.031) });
    }
    for (id, s) in [(LeftLeg, 1.0), (RightLeg, -1.0)] { p.push(Part { id, joint: v(0.04 * s, hip, 0.0), tip: v(0.042 * s, 0.0, 0.012) }); }
    p
}
