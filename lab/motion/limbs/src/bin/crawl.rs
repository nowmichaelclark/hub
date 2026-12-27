//! M9: the crawl of the bear of Broken Friends, on its arms alone. How far a
//! planted paw is under the floor and off its place, and what cures it.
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
/// A floor that rises along +Z.
struct Floor(f32);
impl Surface for Floor {
    fn cast(&mut self, a: Vec3, b: Vec3) -> Option<Hit> { let y = self.0 * a.z; (a.y >= y && b.y <= y).then(|| Hit { point: Vec3::new(a.x, y, a.z), normal: Vec3::new(0.0, 1.0, -self.0).normalize(), id: 0 }) }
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
fn run(s: Size, bits: u32, limbs: LimbSet, walk: f32, rise: f32) -> [f32; 7] {
    let rig = rig(s);
    let p = AnimParams::default();
    let g = profile(limbs, &GaitTuning::default());
    let (mut a, mut z, mut out, mut last) = (BearAnim::default(), 0.0f32, [0.0f32, 0.0, 0.0, 0.0, 9.0, 0.0, 0.0], None);
    a.crawl = bits;
    let mut floor = Floor(rise);
    let mut was = [true; 2];
    for n in 0..480 {
        z += walk * g.speed_scale * DT;
        let input = AnimInput { dt: DT, model: Affine3A::from_translation(Vec3::new(0.0, rise * z, z)), on_floor: true, floor_normal: Vec3::new(0.0, 1.0, -rise).normalize(), mode: AnimMode::Ground, limbs, profile: g };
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
                out[0] = out[0].max((rise * tip.z - tip.y) * 1000.0);
                let d = tip - at;
                if planted { down += 1; out[1] = out[1].max((d.x * d.x + d.z * d.z).sqrt() * 1000.0); }
                if was[c] && !planted { out[3] += 1.0 / 6.0; }
                was[c] = planted;
                let joint = (pose.body * pose.limbs[i]).transform_point3(Vec3::ZERO);
                let k = (pose.body * pose.limbs[i]).transform_point3(rig.limb_tip[i]).distance(joint) / rig.limb_tip[i].length();
                out[4] = out[4].min(k); out[5] = out[5].max(k);
            }
            if down == 0 { out[6] += 1.0 / 360.0; }
        }
        last = Some(now);
    }
    out
}

fn main() {
    let none = LimbSet::ALL.with(2, false).with(3, false);
    let sets = [("two arms", none), ("one arm", none.with(0, false))];
    println!("worst in 6 s: under the ground (mm), slide (mm), turn of a limb a step (degrees), steps of a paw a second, shortest and longest arm, time with no paw down");
    let show = |r: [f32; 7]| format!("{:5.1} {:5.1} {:5.1} {:4.1}  {:.2} {:.2} {:.2}", r[0], r[1], r[2], r[3], r[4], r[5], r[6]);
    for bits in [0, 1, 2, 4, 3, 5, 6, 7] {
        println!("changes {bits} (1 a shorter arm, 2 the paw lands in the middle of its room, 4 it stands only as long as it reaches)");
        for (n, l) in sets { for v in [0.0, 0.7, 1.4, 2.8] { println!("  {n} at {v:.1}: {}", show(run([1.0; 4], bits, l, v, 0.0))); } }
    }
    for bits in [0, 1] {
        println!("other arms, changes {bits}");
        for (n, l) in sets { for k in [0.6, 0.8, 1.25, 1.6] { println!("  {n} x {k:.2} at 1.4: {}", show(run([1.0, k, 1.0, 1.0], bits, l, 1.4, 0.0))); } }
        println!("slopes, changes {bits}");
        for (n, l) in sets { for d in [-20.0f32, -10.0, 10.0, 20.0] { println!("  {n} on {d} degrees at 1.4: {}", show(run([1.0; 4], bits, l, 1.4, d.to_radians().tan()))); } }
    }
}
