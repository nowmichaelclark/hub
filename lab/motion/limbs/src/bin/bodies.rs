//! M8: the walk of the bear of Broken Friends on friends of other sizes.
//! 500 bodies with legs, arms, hips and feet from 0.6 to 1.6 times the bear's
//! stand, walk and run on a flat floor, whole and on one leg.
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
struct Floor;
impl Surface for Floor {
    fn cast(&mut self, a: Vec3, b: Vec3) -> Option<Hit> { (a.y >= 0.0 && b.y <= 0.0).then(|| Hit { point: Vec3::new(a.x, 0.0, a.z), normal: Vec3::Y, id: 0 }) }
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

/// The repairs, one bit each.
fn params(s: Size, repair: u32, walk_is_hop: bool) -> AnimParams {
    let mut p = AnimParams { foot_half_length: 0.035 * s[3], ..AnimParams::default() };
    let l = s[0];
    // Steps as long as the leg, and as fast as a leg swings (Froude).
    if repair & 1 != 0 { p.stride_base *= l; p.stance_length *= l; p.stride_per_speed *= l.sqrt(); }
    if repair & 2 != 0 { p.step_height *= l; p.bob_height *= l; p.hop_height *= l; p.idle_step_distance *= l; }
    // Only the hop, only for legs shorter than the bear's: a shorter hop, or a
    // foot that stands for a shorter part of it.
    let hop = walk_is_hop && l < 1.0;
    if repair & 4 != 0 && hop { p.stride_base *= l; p.stride_per_speed *= l; }
    if repair & 8 != 0 && hop { p.hop_duty *= l; }
    p
}

fn turn_of(m: Mat3) -> Quat {
    let x = m.x_axis.normalize();
    let y = (m.y_axis - x * x.dot(m.y_axis)).normalize();
    Quat::from_mat3a(&Mat3::from_cols(x, y, x.cross(y)))
}
fn angle(a: Quat, b: Quat) -> f32 { let d = a * b.inverse(); 2.0 * Vec3::new(d.x, d.y, d.z).length().atan2(d.w.abs()) }

/// The most, over 4 s, that a planted foot is off its place along the ground, that a foot is
/// below the ground (both in mm), and that a limb turns in a step (degrees);
/// strides a second, and how high a planted sole stands on its toes (mm).
fn run(s: Size, repair: u32, limbs: LimbSet, walk: f32) -> [f32; 5] {
    let g = profile(limbs, &GaitTuning::default());
    let (rig, p) = (rig(s), params(s, repair, matches!(g.gait, Gait::Hop { .. })));
    let (mut a, mut z, mut out, mut last) = (BearAnim::default(), 0.0, [0.0f32; 5], None);
    let mut swung = false;
    for n in 0..360 {
        z += walk * g.speed_scale * DT;
        let input = AnimInput { dt: DT, model: Affine3A::from_translation(Vec3::new(0.0, 0.0, z)), on_floor: true, floor_normal: Vec3::Y, mode: AnimMode::Ground, limbs, profile: g };
        let pose = a.update(&rig, &p, &input, &mut Floor);
        let now: [Quat; 4] = std::array::from_fn(|i| turn_of((pose.body * pose.limbs[i]).matrix3));
        if n >= 120 {
            let l: [Quat; 4] = last.unwrap();
            for i in 0..4 { if limbs.has(i) { out[2] = out[2].max(angle(now[i], l[i]).to_degrees()); } }
            for c in 0..2 {
                let Some(i) = contact_limb(g.gait, c) else { continue };
                let tip = input.model.transform_point3((pose.body * pose.limbs[i]).transform_point3(rig.limb_tip[i]));
                let (at, planted) = a.foot(c);
                out[1] = out[1].max(-tip.y * 1000.0);
                if planted { let d = tip - at; out[0] = out[0].max((d.x * d.x + d.z * d.z).sqrt() * 1000.0); out[4] = out[4].max(d.y * 1000.0); }
                if i >= 2 && (c == 0 || !limbs.has(2)) { if swung && planted { out[3] += 0.25; } swung = !planted; }
            }
        }
        last = Some(now);
    }
    out
}

fn main() {
    let one = LimbSet::ALL.with(2, false);
    let cases: Vec<(&str, LimbSet, f32)> = [("whole", LimbSet::ALL), ("one leg", one)].into_iter().flat_map(|(n, l)| [0.0, 1.4, 3.2].map(|v| (n, l, v))).collect();
    let bear: Vec<[f32; 5]> = cases.iter().map(|c| run([1.0; 4], 0, c.1, c.2)).collect();
    println!("worst in 4 s: foot off its place (mm), foot below the ground (mm), turn of a limb a step (degrees), strides a second");
    for (c, b) in cases.iter().zip(&bear) { println!("  the bear, {:8} at {:.1} m/s: {:5.1} {:5.1} {:5.1} {:4.1}; on its toes {:.1}", c.0, c.2, b[0], b[1], b[2], b[3], b[4]); }
    // A body passes a case within 1.5 times the bear's own worst of that case
    // (for its leg, where the ground is meant), or under 1 mm and 1 degree.
    let fails = |s: Size, repair: u32| -> [[bool; 3]; 6] {
        std::array::from_fn(|k| {
            let r = run(s, repair, cases[k].1, cases[k].2);
            [r[0] > (1.5 * bear[k][0]).max(1.0), r[1] > (1.5 * bear[k][1] * s[0]).max(1.0), r[2] > (1.5 * bear[k][2]).max(1.0)]
        })
    };
    let mut seed: u32 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(7);
    let mut rnd = || { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (seed >> 8) as f32 / 16_777_216.0 };
    let bodies: Vec<Size> = (0..500).map(|_| std::array::from_fn(|_| 0.6 * (1.6f32 / 0.6).powf(rnd()))).collect();
    for repair in [0, 1, 2, 3, 4, 8, 12] {
        let f: Vec<_> = bodies.iter().map(|&s| fails(s, repair)).collect();
        let share = |t: &dyn Fn(&[[bool; 3]; 6]) -> bool| f.iter().filter(|x| t(x)).count() as f32 / 5.0;
        println!("repair {repair}: bodies that pass all {:.1}%; that fail by slip {:.1}%, by depth {:.1}%, by turn {:.1}%", share(&|x| x.iter().flatten().all(|y| !y)), share(&|x| x.iter().any(|y| y[0])), share(&|x| x.iter().any(|y| y[1])), share(&|x| x.iter().any(|y| y[2])));
        for (k, c) in cases.iter().enumerate() { println!("    {:8} at {:.1}: slip {:.1}%, depth {:.1}%, turn {:.1}%", c.0, c.2, share(&|x| x[k][0]), share(&|x| x[k][1]), share(&|x| x[k][2])); }
    }
    println!("one size at a time: slip, depth, turn at 1.4 and at 3.2 m/s, whole; at 1.4 m/s on one leg");
    for i in 0..4 { for v in [0.6, 0.8, 1.25, 1.6] {
        let mut s = [1.0; 4]; s[i] = v;
        for repair in [0, 12] {
            print!("  {} x {v:.2}, repair {repair}:", NAMES[i]);
            for k in [1, 2, 4] { let r = run(s, repair, cases[k].1, cases[k].2); print!(" | {:5.1} {:5.1} {:5.1} ({:.1}, toes {:.0})", r[0], r[1], r[2], r[3], r[4]); }
            println!();
        }
    } }
    // Not part of the question: the two crawls of a body that lost its legs.
    println!("on the arms alone (arms from 0.6 to 1.6): slip, depth, turn at 1.4 m/s");
    for (name, limbs) in [("two arms", LimbSet::ALL.with(2, false).with(3, false)), ("one arm", LimbSet::ALL.with(2, false).with(3, false).with(0, false))] {
        for v in [0.6, 0.8, 1.0, 1.25, 1.6] { let r = run([1.0, v, 1.0, 1.0], 0, limbs, 1.4); println!("  {name}, arms x {v:.2}: {:5.1} {:5.1} {:5.1}", r[0], r[1], r[2]); }
    }
}
