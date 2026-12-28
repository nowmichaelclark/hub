//! M11: the crawl of the bear of Broken Friends on slopes: up, down, across.

#![allow(dead_code, unused_imports)]
#[path = "../anim.rs"]
mod anim;
#[path = "../bear_shape.rs"]
mod bear_shape;
#[path = "../climb.rs"]
mod climb;
#[path = "../limbs.rs"]
mod limbs;
#[path = "../math.rs"]
mod math;
#[path = "../motion.rs"]
mod motion;
#[path = "../spring.rs"]
mod spring;
use anim::*;
use bear_shape::PartId;
use climb::{Hit, Surface};
use limbs::*;
use math::*;

const DT: f32 = 1.0 / 60.0;
/// A floor that rises along +Z and along +X.
struct Floor(f32, f32, f32);
impl Floor {
    /// The height at a place, and the normal: a slope, with hills 4 m long on it.
    fn y(&self, x: f32, z: f32) -> f32 { self.0 * z + self.1 * x + self.2 * (z * TURN).sin() / TURN }
    fn n(&self, z: f32) -> Vec3 { Vec3::new(-self.1, 1.0, -self.0 - self.2 * (z * TURN).cos()).normalize() }
}
const TURN: f32 = std::f32::consts::TAU / 4.0;
impl Surface for Floor {
    fn cast(&mut self, a: Vec3, b: Vec3) -> Option<Hit> { let y = self.y(a.x, a.z); (a.y >= y && b.y <= y).then(|| Hit { point: Vec3::new(a.x, y, a.z), normal: self.n(a.z), id: 0 }) }
    fn grip(&mut self, _: &Hit) -> f32 { 1.0 }
}
impl Ground for Floor { fn softness(&mut self, _: &Hit) -> f32 { 0.0 } }

/// Legs, arms, hips and feet, each times the bear's.
type Size = [f32; 4];
const NAMES: [&str; 4] = ["legs", "arms", "hips", "feet"];

fn rig(s: Size) -> Rig {
    let parts = bear_shape::define(&bear_shape::Recipe);
    let hip = 0.144;
    let up = Vec3::new(0.0, hip * (s[0] - 1.0), 0.0);
    Rig::from_points(parts.iter().map(|d| match d.id {
        PartId::LeftLeg | PartId::RightLeg => {
            let (j, t) = (d.joint, d.tip - d.joint);
            let joint = Vec3::new(j.x * s[2], j.y, j.z) + up;
            (d.id, joint, joint + Vec3::new(t.x, t.y * s[0], t.z * s[3]))
        }
        PartId::LeftArm | PartId::RightArm => (d.id, d.joint + up, d.joint + up + (d.tip - d.joint) * s[1]),
        _ => (d.id, d.joint + up, d.tip + up),
    })).unwrap()
}

fn turn_of(m: Mat3) -> Quat {
    let x = m.x_axis.normalize();
    let y = (m.y_axis - x * x.dot(m.y_axis)).normalize();
    Quat::from_mat3a(&Mat3::from_cols(x, y, x.cross(y)))
}
fn angle(a: Quat, b: Quat) -> f32 { let d = a * b.inverse(); 2.0 * Vec3::new(d.x, d.y, d.z).length().atan2(d.w.abs()) }

/// Over 6 s: the most that a planted paw is under the ground and off its place
/// along it (mm), that a limb turns in a step (degrees), steps of a paw a
/// second, the least and the most stretch of an arm, and the share of time
/// with no paw on the ground.
fn run(s: Size, bits: u32, limbs: LimbSet, walk: f32, rise: f32, side: f32, hills: f32) -> [f32; 9] {
    let rig = rig(s);
    let p = AnimParams::default();
    let g = profile(limbs, &GaitTuning::default());
    let (mut a, mut z, mut out, mut last) = (BearAnim::default(), 0.0f32, [0.0f32, 0.0, 0.0, 0.0, 9.0, 0.0, 0.0, 9.0, 0.0], None);
    a.crawl = bits;
    let mut floor = Floor(rise, side, hills);
    let mut was = [true; 2];
    for n in 0..480 {
        z += walk * g.speed_scale * DT;
        let input = AnimInput { dt: DT, model: Affine3A::from_translation(Vec3::new(0.0, floor.y(0.0, z), z)), on_floor: true, floor_normal: floor.n(z), mode: AnimMode::Ground, limbs, profile: g };
        let pose = a.update(&rig, &p, &input, &mut floor);
        let now: [Quat; 4] = std::array::from_fn(|i| turn_of((pose.body * pose.limbs[i]).matrix3));
        if n >= 120 {
            let l: [Quat; 4] = last.unwrap();
            let mut down = 0;
            for i in 0..4 { if limbs.has(i) { out[2] = out[2].max(angle(now[i], l[i]).to_degrees()); } }
            for c in 0..2 {
                let Some(i) = contact_limb(g.gait, c) else { continue };
                let tip = input.model.transform_point3((pose.body * pose.limbs[i]).transform_point3(rig.limb_tip[i]));
                let (at, planted) = a.foot(c);
                out[0] = out[0].max((floor.y(tip.x, tip.z) - tip.y) * 1000.0);
                let d = tip - at;
                if planted { down += 1; out[1] = out[1].max((d.x * d.x + d.z * d.z).sqrt() * 1000.0); }
                if was[c] && !planted { out[3] += 1.0 / 6.0; }
                was[c] = planted;
                let joint = (pose.body * pose.limbs[i]).transform_point3(Vec3::ZERO);
                let k = (pose.body * pose.limbs[i]).transform_point3(rig.limb_tip[i]).distance(joint) / rig.limb_tip[i].length();
                out[4] = out[4].min(k); out[5] = out[5].max(k);
            }
            for arm in 0..2 {
                // How high a shoulder is over the ground, straight from it.
                let at = input.model.transform_point3((pose.body * pose.limbs[arm]).transform_point3(Vec3::ZERO));
                let high = (at.y - floor.y(at.x, at.z)) * floor.n(at.z).y;
                out[7] = out[7].min(high); out[8] = out[8].max(high);
            }
            if down == 0 { out[6] += 1.0 / 360.0; }
        }
        last = Some(now);
    }
    out
}

fn main() {
    let none = LimbSet::ALL.with(2, false).with(3, false);
    let sets = [("two arms", none), ("one arm ", none.with(0, false))];
    println!("worst in 6 s: under the ground (mm), slide (mm), turn of a limb a step (degrees), steps of a paw a second, shortest and longest arm, time with no paw down, lowest and highest shoulder over the ground (cm)");
    let show = |r: [f32; 9]| format!("{:5.1} {:5.1} {:5.1} {:4.1}  {:.2} {:.2} {:.2}  {:4.1} {:4.1}", r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7] * 100.0, r[8] * 100.0);
    for bits in [0, 1, 9, 121] {
        println!("changes {bits} (1 a shorter arm, 8 a bear that lies follows the slope)");
        for (n, l) in sets { for v in [0.7, 1.4, 2.8] {
            println!("  {n} flat at {v:.1}: {}", show(run([1.0; 4], bits, l, v, 0.0, 0.0, 0.0)));
            for d in [10.0f32, 20.0] { println!("  {n} hills of {d} degrees at {v:.1}: {}", show(run([1.0; 4], bits, l, v, 0.0, 0.0, d.to_radians().tan()))); }
            for d in [10.0f32, 20.0, 30.0] { let t = d.to_radians().tan(); for (w, a, b) in [("up", t, 0.0), ("down", -t, 0.0), ("across", 0.0, t), ("across, other side", 0.0, -t)] {
                println!("  {n} {d} degrees {w} at {v:.1}: {}", show(run([1.0; 4], bits, l, v, a, b, 0.0)));
            } }
        } }
    }
}
