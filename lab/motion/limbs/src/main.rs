//! The change of limbs of the bear of Broken Friends: how far a limb turns in
//! one step when the bear loses or gets a limb, with the animation of today
//! and with an offset that fades (inertialization) after it. `run.sh` copies
//! `anim.rs`, `limbs.rs`, `spring.rs` and `climb.rs` from the game's repo.
#![allow(dead_code, unused_imports)]
mod anim;
mod climb;
mod limbs;
mod math;
mod spring;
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
use limbs::*;
use math::*;
use std::time::Instant;

const DT: f32 = 1.0 / 60.0;
struct Floor;
impl Surface for Floor {
    fn cast(&mut self, a: Vec3, b: Vec3) -> Option<Hit> {
        (a.y >= 0.0 && b.y <= 0.0).then(|| Hit { point: Vec3::new(a.x, 0.0, a.z), normal: Vec3::Y, id: 0 })
    }
    fn grip(&mut self, _: &Hit) -> f32 { 1.0 }
}
impl Ground for Floor { fn softness(&mut self, _: &Hit) -> f32 { 0.0 } }

fn rig() -> Rig {
    Rig::from_points(bear_shape::define(&bear_shape::Recipe).iter().map(|d| (d.id, d.joint, d.tip))).unwrap()
}

/// An offset of a turn that goes to nothing, with the speed it starts with.
#[derive(Clone, Copy)]
struct Turn { axis: Vec3, x: f32, v: f32 }
fn between(from: Quat, to: Quat) -> (Vec3, f32) {
    let d = from * to.inverse();
    let d = if d.w < 0.0 { d.scale(-1.0) } else { d };
    let s = Vec3::new(d.x, d.y, d.z);
    let l = s.length();
    if l < 1e-6 { (Vec3::Y, 0.0) } else { (s / l, 2.0 * l.atan2(d.w)) }
}
fn curve(x: f32, v: f32, long: f32, t: f32) -> f32 {
    let u = (t / long).min(1.0);
    let c = v * long;
    ((2.0 * x + c) * u - (3.0 * x + 2.0 * c)) * u * u + c * u + x
}

/// The fade: the turn of the body and of each limb in model space, and the
/// place of the body.
struct Fade { long: f32, t: f32, turns: [Turn; 5], place: Vec3, last: Option<[(Quat, Vec3); 5]>, before: Option<[(Quat, Vec3); 5]>, gait: Option<Gait> }
impl Fade {
    fn new(long: f32) -> Fade { Fade { long, t: f32::MAX, turns: [Turn { axis: Vec3::Y, x: 0.0, v: 0.0 }; 5], place: Vec3::ZERO, last: None, before: None, gait: None } }
    fn run(&mut self, rig: &Rig, pose: &mut Pose, gait: Gait) {
        let new = turns(pose);
        if self.gait.is_some_and(|g| g != gait) {
            if let (Some(last), Some(before)) = (self.last, self.before) {
                self.t = 0.0;
                for i in 0..5 {
                    let (axis, x) = between(last[i].0, new[i].0);
                    // The speed of the shown turn along that axis, if it
                    // goes toward the new pose.
                    let (a, w) = between(last[i].0, before[i].0);
                    let v = (a.dot(axis) * w / DT).clamp(-20.0, 0.0);
                    self.turns[i] = Turn { axis, x, v };
                }
                self.place = last[0].1 - new[0].1;
            }
        }
        self.gait = Some(gait);
        self.t += DT;
        if self.t < self.long {
            let off = |k: &Turn| Quat::from_axis_angle(k.axis, curve(k.x, k.v, self.long, self.t));
            let old = pose.body;
            let place = self.place * curve(1.0, 0.0, self.long, self.t);
            // The body turns about the hips.
            let hips = old.transform_point3(rig.hip_pivot);
            let q = Mat3::from_quat(off(&self.turns[0]));
            let turned = q * old.matrix3;
            let body = Affine3A { matrix3: turned, translation: hips - turned * rig.hip_pivot + place };
            for i in 0..4 {
                let m = old * pose.limbs[i];
                let q = Mat3::from_quat(off(&self.turns[i + 1]));
                let joint = body.transform_point3(rig.limb_joint[i]);
                pose.limbs[i] = body.inverse() * Affine3A { matrix3: q * m.matrix3, translation: joint };
            }
            pose.body = body;
        }
        self.before = self.last;
        self.last = Some(turns(pose));
    }
}
/// The turn of a matrix that also stretches.
fn turn_of(m: Mat3) -> Quat {
    let x = m.x_axis.normalize();
    let y = (m.y_axis - x * x.dot(m.y_axis)).normalize();
    Quat::from_mat3a(&Mat3::from_cols(x, y, x.cross(y)))
}
fn turns(p: &Pose) -> [(Quat, Vec3); 5] {
    std::array::from_fn(|i| {
        let m = if i == 0 { p.body } else { p.body * p.limbs[i - 1] };
        (turn_of(m.matrix3), m.translation)
    })
}

struct Bear { rig: Rig, p: AnimParams, a: BearAnim, z: f32 }
impl Bear {
    fn step(&mut self, limbs: LimbSet, walk: f32) -> (Pose, Gait) {
        let g = profile(limbs, &GaitTuning::default());
        self.z += walk * g.speed_scale * DT;
        let input = AnimInput { dt: DT, model: Affine3A::from_translation(Vec3::new(0.0, 0.0, self.z)), on_floor: true, floor_normal: Vec3::Y, mode: AnimMode::Ground, limbs, profile: g };
        (self.a.update(&self.rig, &self.p, &input, &mut Floor), g.gait)
    }
}
fn with(lab: bool) -> BearAnim { let mut a = BearAnim::default(); a.lab = lab; a }
fn set(bits: usize) -> LimbSet { (0..4).fold(LimbSet::ALL, |s, i| s.with(i, bits & (1 << i) != 0)) }

/// The largest turn in one step of a limb that the bear has on both sides of
/// the change, how deep a tip goes below the ground, and how far a planted
/// tip is from its place, all in the half second after the change.
fn run(from: usize, to: usize, walk: f32, wait: usize, (lab, long): (bool, Option<f32>)) -> [f32; 5] {
    let mut b = Bear { rig: rig(), p: AnimParams::default(), a: with(lab), z: 0.0 };
    let mut fade = Fade::new(long.unwrap_or(1.0));
    let mut last = None;
    let mut out = [0.0f32; 5];
    for n in 0..120 + wait + 30 {
        let after = n >= 120 + wait;
        let bits = if after { to } else { from };
        let (mut pose, gait) = b.step(set(bits), walk);
        if long.is_some() { fade.run(&b.rig, &mut pose, gait); }
        let now = turns(&pose);
        if let (true, Some(l)) = (n > 100, last) {
            let l: [(Quat, Vec3); 5] = l;
            for i in 0..5 {
                if i > 0 && (from & to) & (1 << (i - 1)) == 0 { continue; }
                let d = between(now[i].0, l[i].0).1.to_degrees();
                let k = if after { if i == 0 { 1 } else { 0 } } else { 4 };
                out[k] = out[k].max(d);
            }
        }
        if after {
            for i in 0..4 {
                if bits & (1 << i) == 0 { continue; }
                let tip = (pose.body * pose.limbs[i]).transform_point3(b.rig.limb_tip[i]);
                out[2] = out[2].max(-tip.y);
                for c in 0..2 {
                    let (at, planted) = b.a.foot(c);
                    if planted && contact_limb(gait, c) == Some(i) {
                        out[3] = out[3].max((tip + Vec3::new(0.0, 0.0, b.z)).distance(at));
                    }
                }
            }
        }
        last = Some(now);
    }
    out
}

fn main() {
    if std::env::args().nth(1).is_some_and(|a| a == "show") {
        for (lab, long) in [(false, None), (true, None), (true, Some(0.2))] {
            let mut b = Bear { rig: rig(), p: AnimParams::default(), a: with(lab), z: 0.0 };
            let mut fade = Fade::new(long.unwrap_or(1.0));
            let mut last: Option<[(Quat, Vec3); 5]> = None;
            println!("{lab} {long:?}");
            for n in 0..150 {
                let (mut pose, gait) = b.step(set(if n < 120 { 3 } else { 11 }), 0.0);
                if long.is_some() { fade.run(&b.rig, &mut pose, gait); }
                let now = turns(&pose);
                if n >= 118 { let l = last.unwrap(); print!("{:.0}/{:.0}/{:.0} ", between(now[1].0, l[1].0).1.to_degrees(), between(now[2].0, l[2].0).1.to_degrees(), between(now[0].0, l[0].0).1.to_degrees()); }
                last = Some(now);
            }
            println!();
        }
        return;
    }
    let fades = [(false, None), (false, Some(0.2)), (true, None), (true, Some(0.2))];
    println!("largest turn in a step (degrees): limb, body; deepest tip below the ground (mm); farthest planted tip from its place (mm); largest limb turn before the change");
    let mut all: Vec<(String, Vec<[f32; 5]>)> = Vec::new();
    for from in 0..16usize {
        for i in 0..4 {
            let to = from ^ (1 << i);
            let (a, b) = (profile(set(from), &GaitTuning::default()).gait, profile(set(to), &GaitTuning::default()).gait);
            if a == b || from & to == 0 { continue; }
            for walk in [0.0, 1.4, 3.2] {
                let rows = fades.iter().map(|&f| {
                    (0..24).map(|k| run(from, to, walk, k * 2, f)).fold([0.0f32; 5], |m, r| std::array::from_fn(|j| m[j].max(r[j])))
                }).collect::<Vec<_>>();
                all.push((format!("{} -> {} at {walk}", set(from).label(), set(to).label()), rows));
            }
        }
    }
    all.sort_by(|a, b| b.1[0][0].total_cmp(&a.1[0][0]));
    for (name, r) in all.iter().take(14) {
        print!("{name:38}");
        for x in r { print!(" | {:5.1} {:5.1} {:4.0} {:4.0}", x[0], x[1], x[2] * 1000.0, x[3] * 1000.0); }
        println!(" | before {:.1}", r[0][4]);
    }
    all.sort_by(|a, b| b.1[2][0].total_cmp(&a.1[2][0]));
    for (name, r) in all.iter().take(8) { println!("worst left: {name:38} now {:.0}, at the source {:.0}, before the change {:.0}", r[0][0], r[2][0], r[0][4]); }
    let over = |k: usize| all.iter().filter(|a| a.1[k][0] > 1.25 * a.1[k][4].max(15.0)).count();
    println!("changes with a jump over the bear's own fastest step by a quarter: {} now, {} with the fade, {} at the source", over(0), over(1), over(2));
    for (k, f) in fades.iter().enumerate() {
        let col = |j: usize| { let mut v: Vec<f32> = all.iter().map(|a| a.1[k][j]).collect(); v.sort_by(f32::total_cmp); (v[v.len() / 2], v[v.len() - 1]) };
        println!("{f:?}: {} changes; limb turn a step, middle and worst {:?}; body {:?}; below ground (m) {:?}; planted tip off (m) {:?}", all.len(), col(0), col(1), col(2), col(3));
    }
    // The cost, with a fade running all the time.
    let mut b = Bear { rig: rig(), p: AnimParams::default(), a: BearAnim::default(), z: 0.0 };
    let mut best = [f64::MAX; 4];
    for _ in 0..30 {
        for (k, best) in best.iter_mut().enumerate() {
            let mut fade = Fade::new(0.2);
            b.a.lab = k == 3;
            let t = Instant::now();
            for _ in 0..5000 {
                let (mut pose, gait) = b.step(LimbSet::ALL, 1.4);
                if k == 1 || k == 2 { fade.run(&b.rig, &mut pose, gait); }
                if k == 2 { fade.t = 0.05; }
                std::hint::black_box(pose);
            }
            *best = best.min(t.elapsed().as_secs_f64() / 5000.0);
        }
    }
    println!("a pose: {:.2} us; with the fade at rest {:.3}; with it running {:.3}; with the change at its source {:.3}", best[0] * 1e6, best[1] / best[0], best[2] / best[0], best[3] / best[0]);
}
