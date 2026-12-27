//! M5: are stiff legs enough on real ground? See `lab/questions.md`.
#![allow(dead_code, unused_imports)]
mod anim;
mod climb;
mod ground;
mod limbs;
mod math;
mod spring;
thread_local! {
    /// How much of the lowest foot the hips follow, and how far at most.
    pub static HIPS: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new((0.6, 0.06)) };
}
/// The joints and the tips of the default bear, as `bear_shape.rs` has them.
mod bear_shape {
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
}
mod motion {
    pub fn angle_difference(from: f32, to: f32) -> f32 {
        let tau = std::f32::consts::TAU;
        let d = (to - from).rem_euclid(tau);
        if d > std::f32::consts::PI { d - tau } else { d }
    }
}
use anim::*;
use climb::{Hit, Surface};
use ground::{quantile, Rng};
use limbs::*;
use math::*;

const DT: f32 = 1.0 / 60.0;
struct Land<'a>(&'a ground::Ground);
impl Surface for Land<'_> {
    fn cast(&mut self, a: Vec3, b: Vec3) -> Option<Hit> {
        // The walk only casts straight down.
        let (h, sx, sz) = self.0.at(a.x, a.z);
        (a.y >= h && b.y <= h).then(|| Hit { point: Vec3::new(a.x, h, a.z), normal: Vec3::new(-sx, 1.0, -sz).normalize(), id: 0 })
    }
    fn grip(&mut self, _: &Hit) -> f32 { 1.0 }
}
impl Ground for Land<'_> { fn softness(&mut self, _: &Hit) -> f32 { 0.0 } }

const BINS: [f32; 5] = [0.0, 10.0, 20.0, 35.0, 50.0];
#[derive(Default, Clone)]
struct Tally { need: Vec<f32>, stiff: Vec<f32>, knee: Vec<f32> }

fn main() {
    let rig = Rig::from_points(bear_shape::define(&bear_shape::Recipe).iter().map(|d| (d.id, d.joint, d.tip))).unwrap();
    let grounds: Vec<ground::Ground> = (1..=24).map(ground::Ground::load).collect();
    let all = LimbSet::ALL;
    for (what, hips, lift) in [("the hips of today", (0.6f32, 0.06f32), 0.11f32), ("hips that follow the lowest foot", (1.0, 0.12), 0.11), ("the model down by what the capsule stands off the slope", (0.6, 0.06), 0.0), ("both", (1.0, 0.12), 0.0)] {
        for speed in [1.4f32, 3.2] {
            let mut t = vec![Tally::default(); 4];
            HIPS.with(|h| h.set(hips));
            for (i, g) in grounds.iter().enumerate() {
                let mut r = Rng(i as u64 * 31 + 5);
                for _ in 0..60 {
                    let (mut x, mut z) = (100.0 + r.unit() * 824.0, 100.0 + r.unit() * 824.0);
                    let e = r.unit() * std::f32::consts::TAU;
                    let (dx, dz) = (e.sin(), e.cos());
                    let mut a = BearAnim::default();
                    let p = AnimParams::default();
                    for n in 0..(240.0 * 1.4 / speed) as usize {
                        let (h, sx, sz) = g.at(x, z);
                        let steep = sx.hypot(sz).atan();
                        if g.wet(x, z) || steep.to_degrees() > 50.0 { break; }
                        // The round end of the capsule stands higher on a slope.
                        let y = h + lift * (1.0 / steep.cos() - 1.0);
                        let up = (sx * dx + sz * dz).max(0.0);
                        let model = Affine3A { matrix3: Mat3::from_quat(Quat::from_rotation_y(e)), translation: Vec3::new(x, y, z) };
                        let input = AnimInput { dt: DT, model, on_floor: true, floor_normal: Vec3::new(-sx, 1.0, -sz).normalize(), mode: AnimMode::Ground, limbs: all, profile: profile(all, &GaitTuning::default()) };
                        let pose = a.update(&rig, &p, &input, &mut Land(g));
                        if n > 40 {
                            let bin = (0..4).rev().find(|&b| steep.to_degrees() >= BINS[b]).unwrap();
                            for f in 0..2 {
                                let (at, planted) = a.foot(f);
                                if !planted { continue; }
                                let i = 2 + f;
                                let hip = model.transform_point3(pose.body.transform_point3(rig.limb_joint[i]));
                                let tip = model.transform_point3((pose.body * pose.limbs[i]).transform_point3(rig.limb_tip[i]));
                                let long = rig.limb_tip[i].length();
                                // A foot that is not below the hip stands on its toes.
                                let away = ((at - hip).dot(Vec3::new(dx, 0.0, dz)).abs() / long).min(1.0);
                                let to = at + Vec3::Y * (p.foot_half_length * away);
                                let need = to.distance(hip) / long;
                                t[bin].need.push(need);
                                t[bin].stiff.push(tip.distance(to));
                                t[bin].knee.push(((need - 1.05).max(0.5 - need)).max(0.0) * long);
                            }
                        }
                        // As the engine moves the bear: slower on the way up.
                        let part = 1.0 / (1.0 + up * up);
                        x += dx * speed * part * DT;
                        z += dz * speed * part * DT;
                        if !(50.0..974.0).contains(&x) || !(50.0..974.0).contains(&z) { break; }
                    }
                }
            }
            println!("{what}, {speed} m/s");
            println!("  slope | standing feet | length the leg needs (1 = its own): 5%, middle, 95% | off the ground by over 1 cm: stiff, with a knee | worst 1%: stiff, with a knee | squashed or stretched by over 15%");
            for (b, t) in t.iter_mut().enumerate() {
                let n = t.need.len() as f32;
                let over = |v: &[f32]| 100.0 * v.iter().filter(|x| **x > 0.01).count() as f32 / n;
                let rubber = 100.0 * t.need.iter().filter(|x| (**x - 1.0).abs() > 0.15).count() as f32 / n;
                println!("  {:2.0} to {:2.0} | {:6} | {:.2} {:.2} {:.2} | {:4.1}% {:4.1}% | {:.1} cm {:.1} cm | {:4.1}%", BINS[b], BINS[b + 1], n, quantile(&mut t.need, 0.05), quantile(&mut t.need, 0.5), quantile(&mut t.need, 0.95), over(&t.stiff), over(&t.knee), quantile(&mut t.stiff, 0.99) * 100.0, quantile(&mut t.knee, 0.99) * 100.0, rubber);
            }
        }
    }
}
