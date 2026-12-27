//! M6 and a part of M7: the bear as a body of the physics engine, and a rope
//! of bodies. See `lab/questions.md`. `cargo run --release`, after
//! `lab/motion/ground` for the seeds 1 to 24.
#[path = "../../walk/src/ground.rs"]
#[allow(dead_code)]
mod ground;
use ground::{quantile, Ground, Rng};
use rapier3d::prelude::*;
use std::time::Instant;

const DT: f32 = 1.0 / 60.0;
const G: f32 = 14.0;
type V = Vector;

/// The bodies of the ragdoll, near the sizes of `bear_shape.rs`, with the
/// density of `tumble.rs` (120 kg a cubic metre). Order: body, head, arms, legs.
struct Part { joint: V, a: V, b: V, r: f32 }
fn parts() -> [Part; 6] {
    let v = V::new;
    [
        Part { joint: v(0.0, 0.204, 0.0), a: v(0.0, -0.03, 0.0), b: v(0.0, 0.06, 0.0), r: 0.06 },
        Part { joint: v(0.0, 0.29, 0.0), a: v(0.0, 0.05, 0.0), b: v(0.0, 0.051, 0.0), r: 0.058 },
        Part { joint: v(0.056, 0.261, 0.0), a: v(0.0, -0.02, 0.0), b: v(0.02, -0.148, 0.02), r: 0.02 },
        Part { joint: v(-0.056, 0.261, 0.0), a: v(0.0, -0.02, 0.0), b: v(-0.02, -0.148, 0.02), r: 0.02 },
        Part { joint: v(0.04, 0.144, 0.0), a: v(0.0, -0.026, 0.0), b: v(0.0, -0.118, 0.0), r: 0.026 },
        Part { joint: v(-0.04, 0.144, 0.0), a: v(0.0, -0.026, 0.0), b: v(0.0, -0.118, 0.0), r: 0.026 },
    ]
}
struct Bear { b: Vec<Option<RigidBodyHandle>>, j: Vec<Option<ImpulseJointHandle>>, mass: f32 }

/// The ground around a place, as triangles.
fn patch(w: &mut PhysicsWorld, g: &Ground, x: f32, z: f32, half: i32) {
    let (cx, cz) = (x.round(), z.round());
    let n = (2 * half + 1) as u32;
    let (mut p, mut t) = (Vec::new(), Vec::new());
    for k in -half..=half { for i in -half..=half { let (a, b) = (cx + i as f32, cz + k as f32); p.push(V::new(a, g.at(a, b).0, b)); } }
    for k in 0..n - 1 { for i in 0..n - 1 { let q = k * n + i; t.push([q, q + n, q + 1]); t.push([q + 1, q + n, q + n + 1]); } }
    w.insert_collider(ColliderBuilder::trimesh_with_flags(p, t, TriMeshFlags::FIX_INTERNAL_EDGES).unwrap().friction(0.9).collision_groups(InteractionGroups::new(Group::GROUP_1, Group::GROUP_2, InteractionTestMode::And)), None);
}
fn bear(w: &mut PhysicsWorld, at: V, turn: Rotation, limbs: [bool; 4], motor: f32, v: V, spin: V) -> Bear {
    let ps = parts();
    let mut out = Bear { b: vec![], j: vec![], mass: 0.0 };
    let centre = at + turn * ps[0].joint;
    for (i, p) in ps.iter().enumerate() {
        if i >= 2 && !limbs[i - 2] { out.b.push(None); out.j.push(None); continue; }
        let place = at + turn * p.joint;
        let body = RigidBodyBuilder::dynamic().pose(Pose::from_parts(place, turn)).linear_damping(0.1).angular_damping(1.0).ccd_enabled(true).can_sleep(false).linvel(v + spin.cross(place - centre)).angvel(spin);
        let col = ColliderBuilder::capsule_from_endpoints(p.a, p.b, p.r).density(120.0).friction(0.9).restitution(0.05).collision_groups(InteractionGroups::new(Group::GROUP_2, Group::GROUP_1, InteractionTestMode::And));
        let h = w.insert(body, col).0;
        out.mass += w.bodies[h].mass().max(std::f32::consts::PI * p.r * p.r * (p.a.distance(p.b) + 4.0 / 3.0 * p.r) * 120.0);
        out.b.push(Some(h));
        if i > 0 {
            let lim = if i == 1 { 0.6 } else if i < 4 { 1.75 } else { 1.4 };
            let mut j = SphericalJointBuilder::new().local_anchor1(p.joint - ps[0].joint).local_anchor2(V::ZERO).contacts_enabled(false).limits(JointAxis::AngX, [-lim, lim]).limits(JointAxis::AngY, [-0.6, 0.6]).limits(JointAxis::AngZ, [-lim, lim]);
            if motor > 0.0 { let k = std::f32::consts::TAU * motor; for a in [JointAxis::AngX, JointAxis::AngY, JointAxis::AngZ] { j = j.motor_position(a, 0.0, k * k, 1.6 * k); } }
            out.j.push(Some(w.insert_impulse_joint(out.b[0].unwrap(), h, j)));
        } else { out.j.push(None); }
    }
    out
}

struct Walk { ok: bool, time: f32, to90: f32, slip: f32, us: f64 }
/// The walk of a bear of bodies: a soft hand holds the hips over the ground,
/// keeps the body upright and pushes it along; motors swing the limbs.
fn walk(g: &Ground, a: (f32, f32), d: (f32, f32), long: f32, speed: f32, limbs: [bool; 4]) -> Walk {
    let mut w = PhysicsWorld::new();
    w.gravity = V::new(0.0, -G, 0.0);
    w.integration_parameters.dt = DT;
    patch(&mut w, g, a.0 + d.0 * long * 0.5, a.1 + d.1 * long * 0.5, (long * 0.5) as i32 + 5);
    let yaw = d.0.atan2(d.1);
    let turn = Rotation::from_rotation_y(yaw);
    let b = bear(&mut w, V::new(a.0, g.at(a.0, a.1).0 + 0.02, a.1), turn, limbs, 8.0, V::ZERO, V::ZERO);
    let torso = b.b[0].unwrap();
    let mut out = Walk { ok: false, time: 0.0, to90: f32::NAN, slip: 0.0, us: 0.0 };
    let (mut phase, mut bad, mut slips, mut stand, mut spent) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f64);
    let most = (long / speed * 3.0 * 60.0) as usize;
    let mut tips = [V::ZERO; 2];
    for n in 0..most + 60 {
        let t = &w.bodies[torso];
        let (p, r, v, s) = (t.translation(), *t.rotation(), t.linvel(), t.angvel());
        // One second to stand first.
        let go = n >= 60;
        let hip = p + r * V::new(0.0, -0.06, 0.0);
        let h = g.soft(hip.x, hip.z, 0.08).0;
        let k = std::f32::consts::TAU * 3.0;
        let up = (G + k * k * (h + 0.15 - hip.y) - 2.0 * k * v.y).clamp(0.0, 3.0 * G);
        let to = V::new(a.0 + d.0 * (long + 2.0) - p.x, 0.0, a.1 + d.1 * (long + 2.0) - p.z).normalize();
        let want = if go { to * speed } else { V::ZERO };
        let pull = ((want - V::new(v.x, 0.0, v.z)) * 15.0).clamp_length_max(18.0);
        let upright = Rotation::from_rotation_y(to.x.atan2(to.z)) * r.inverse();
        let upright = if upright.w < 0.0 { -upright } else { upright };
        let k = std::f32::consts::TAU * 3.5;
        let inertia = 0.0022;
        let torque = (upright.to_scaled_axis() * k * k - s * 1.6 * k) * inertia;
        let along = v.dot(to);
        let stride = 0.13 + 0.165 * along.max(0.0);
        phase = (phase + along.max(0.0) * DT / stride).fract();
        let swing = (0.36 + 0.09 * along).min(0.7) * (along / 0.5).clamp(0.0, 1.0);
        let t = w.bodies.get_mut(torso).unwrap();
        t.reset_forces(true);
        t.reset_torques(true);
        t.add_force((pull + V::Y * up) * b.mass, true);
        t.add_torque(torque, true);
        for i in 2..6 {
            let Some(j) = b.j[i] else { continue };
            let side = if i == 2 || i == 5 { 0.0 } else { 0.5 };
            let at = swing * (std::f32::consts::TAU * (phase + side)).sin() * if i < 4 { 0.8 } else { 1.0 };
            let m = std::f32::consts::TAU * 8.0;
            w.impulse_joints.get_mut(j, true).unwrap().data.set_motor_position(JointAxis::AngX, at, m * m, 1.6 * m);
        }
        let start = Instant::now();
        w.step();
        spent += start.elapsed().as_secs_f64();
        let t = &w.bodies[torso];
        let p = t.translation();
        let v = t.linvel();
        for f in 0..2 {
            let Some(l) = b.b[4 + f] else { continue };
            let tip = *w.bodies[l].position() * V::new(0.0, -0.144, 0.0);
            if go && tip.y < g.at(tip.x, tip.z).0 + 0.012 { slips += (tip - tips[f]).length(); stand += DT; }
            tips[f] = tip;
        }
        if go {
            if out.to90.is_nan() && v.dot(to) >= 0.9 * speed { out.to90 = (n - 59) as f32 * DT; }
            if (*t.rotation() * V::Y).y < 0.5 { bad += DT } else { bad = 0.0 }
            if bad > 1.0 || p.y < g.at(p.x, p.z).0 - 0.5 { break; }
            if (p.x - a.0) * d.0 + (p.z - a.1) * d.1 >= long { out.ok = true; out.time = (n - 59) as f32 * DT; break; }
        }
        out.us = spent * 1e6 / (n + 1) as f64;
    }
    out.slip = slips / stand.max(DT) / speed;
    out
}

/// A tumble from the foot of a steep face: when it comes to rest by the rule
/// of the game, and when a player could roll out of it.
fn tumble(g: &Ground, at: (f32, f32), v: V, facing: V) -> (f32, f32, f32) {
    let mut w = PhysicsWorld::new();
    // The gravity of the ragdoll (`ragdoll_gravity` in `bear.rs`).
    w.gravity = V::new(0.0, -G * 1.4, 0.0);
    w.integration_parameters.dt = DT;
    patch(&mut w, g, at.0, at.1, 24);
    let flat = V::new(v.x, 0.0, v.z);
    let axis = V::Y.cross((flat + facing * 0.5).normalize());
    let spin = axis.normalize() * (v.length() * 0.6).min(9.0);
    let b = bear(&mut w, V::new(at.0, g.at(at.0, at.1).0 + 0.05, at.1), Rotation::from_rotation_y(facing.x.atan2(facing.z)), [true; 4], 0.0, v, spin);
    let torso = b.b[0].unwrap();
    let (mut rest, mut roll, mut slow) = (0.0f32, f32::NAN, f32::NAN);
    for n in 1..=270 {
        w.step();
        let time = n as f32 * DT;
        let t = &w.bodies[torso];
        let (p, speed, turn) = (t.translation(), t.linvel().length(), t.angvel().length());
        let (h, sx, sz) = g.at(p.x, p.z);
        // The rule of Overgrowth: 0.2 s after the start, near ground that is
        // flatter than 60 degrees.
        let near = p.y - h < 0.25 && 1.0 / (1.0 + sx * sx + sz * sz).sqrt() > 0.5;
        if time >= 0.2 && near { if roll.is_nan() { roll = time; } if slow.is_nan() && speed < 4.5 { slow = time; } }
        if speed < 0.4 && turn < 2.5 { rest += DT } else { rest = 0.0 }
        if time >= 0.8 && rest >= 0.3 { return (time, roll, slow); }
    }
    (4.5, roll, slow)
}

/// A rope of 24 bodies of 0.25 m and the bear at its end, from 60 degrees.
fn rope(substeps: usize, mass: f32) {
    const N: usize = 24;
    let mut w = PhysicsWorld::new();
    w.gravity = V::new(0.0, -G, 0.0);
    w.integration_parameters.dt = DT;
    w.integration_parameters.num_solver_iterations = substeps;
    let dir = V::new(60f32.to_radians().sin(), -60f32.to_radians().cos(), 0.0);
    let l = 6.0 / N as f32;
    let mut last = w.insert_body(RigidBodyBuilder::fixed());
    let mut anchor = V::ZERO;
    let turn = Rotation::from_rotation_arc(-V::Y, dir);
    let mut bear = last;
    for i in 0..=N {
        let end = i == N;
        let at = dir * l * i as f32;
        let r = RigidBodyBuilder::dynamic().pose(Pose::from_parts(at, turn)).can_sleep(false);
        let none = InteractionGroups::none();
        let c = if end { ColliderBuilder::ball(0.11).mass(0.47) } else { ColliderBuilder::capsule_from_endpoints(V::new(0.0, -0.01, 0.0), V::new(0.0, -l + 0.01, 0.0), 0.008).mass(mass / N as f32) };
        let h = w.insert(r, c.collision_groups(none)).0;
        w.insert_impulse_joint(last, h, SphericalJointBuilder::new().local_anchor1(anchor).local_anchor2(V::ZERO));
        anchor = V::new(0.0, -l, 0.0);
        last = h;
        bear = h;
    }
    let (mut long, mut top) = (0.0f32, -9.0f32);
    let start = Instant::now();
    for n in 0..600 {
        w.step();
        let p = w.bodies[bear].translation();
        long = long.max(p.length() / 6.0 - 1.0);
        if n > 600 - 330 { top = top.max(p.y); }
    }
    let us = start.elapsed().as_secs_f64() * 1e6 / 600.0;
    println!("  bodies, rope of {:.0} g, {substeps} iterations: {:.1}% too long at worst | keeps {:.0}% of its height after 10 s | {us:.0} us a step", mass * 1000.0, long * 100.0, 100.0 * (top + 6.0) / 3.0);
}

fn main() {
    let grounds: Vec<Ground> = (1..=24).map(Ground::load).collect();
    println!("a rope of 6 m in Rapier 0.36, let go from 60 degrees:");
    for (s, m) in [(4, 0.12), (4, 0.03), (16, 0.12), (16, 0.03)] { rope(s, m); }
    println!("the bear of bodies on flat ground: seconds to 90% of its speed | feet that stand slide at this part of its speed | us a step");
    for speed in [1.4, 3.2] { for (name, l) in [("all limbs", [true; 4]), ("one leg", [true, true, true, false])] { let r = walk(&Ground::plane(0.0), (0.0, 0.0), (1.0, 0.0), 20.0, speed, l); println!("  {speed} m/s, {name}: {:.2} | {:.0}% | {:.0} | arrives {}", r.to90, r.slip * 100.0, r.us, r.ok); } }
    // Real ground up to 30 degrees.
    let mut lines = Vec::new();
    for (i, g) in grounds.iter().enumerate() {
        let mut r = Rng(i as u64 * 977 + 3);
        let mut got = 0;
        for _ in 0..4000 {
            if got == 8 { break; }
            let a = (100.0 + r.unit() * 824.0, 100.0 + r.unit() * 824.0);
            let e = r.unit() * std::f32::consts::TAU;
            let d = (e.cos(), e.sin());
            let fine = (0..=100).all(|k| { let (x, z) = (a.0 + d.0 * k as f32 * 0.2, a.1 + d.1 * k as f32 * 0.2); let s = g.at(x, z); !g.wet(x, z) && s.1.hypot(s.2) < 30f32.to_radians().tan() });
            // Not only plains: at least 1.5 m up and down.
            let bumps: f32 = (0..20).map(|k| (g.at(a.0 + d.0 * (k + 1) as f32, a.1 + d.1 * (k + 1) as f32).0 - g.at(a.0 + d.0 * k as f32, a.1 + d.1 * k as f32).0).abs()).sum();
            if fine && bumps > 1.5 { lines.push((i, a, d)); got += 1; }
        }
    }
    println!("20 m of real ground up to 30 degrees, {} lines:", lines.len());
    let par = |f: &(dyn Fn(usize) -> Walk + Sync), n: usize| -> Vec<Walk> { std::thread::scope(|s| { let h: Vec<_> = (0..4).map(|t| s.spawn(move || (t..n).step_by(4).map(f).collect::<Vec<_>>())).collect(); h.into_iter().flat_map(|h| h.join().unwrap()).collect() }) };
    for speed in [1.4f32, 3.2] {
        for (name, l) in [("all limbs", [true; 4]), ("no arms", [false, false, true, true]), ("one leg", [true, true, true, false]), ("no legs", [true, true, false, false])] {
            let r = par(&|i| walk(&grounds[lines[i].0], lines[i].1, lines[i].2, 20.0, speed, l), lines.len());
            let ok = r.iter().filter(|r| r.ok).count() as f32;
            let m = |f: fn(&Walk) -> f32| r.iter().filter(|r| r.ok).map(f).sum::<f32>() / ok;
            let mut t: Vec<f32> = r.iter().map(|r| if r.to90.is_nan() { 9.0 } else { r.to90 }).collect();
            println!("  {speed} m/s, {name}: arrives {:.1}% | {:.1} s | 90% of its speed after {:.2} s in the middle, {:.2} s for the slowest tenth | feet slide at {:.0}% of its speed", 100.0 * ok / r.len() as f32, m(|r| r.time), quantile(&mut t, 0.5), quantile(&mut t, 0.9), m(|r| r.slip) * 100.0);
        }
    }
    // Tumbles from the foot of real faces.
    let (mut rest, mut roll, mut slow) = (vec![], vec![], vec![]);
    for (i, g) in grounds.iter().enumerate() {
        let mut r = Rng(i as u64 * 131 + 17);
        let mut got = 0;
        for _ in 0..60_000 {
            if got == 10 { break; }
            let (x, z) = (60.0 + r.unit() * 900.0, 60.0 + r.unit() * 900.0);
            let here = g.at(x, z);
            if g.wet(x, z) || here.1.hypot(here.2) > 1.0 { continue; }
            let e = r.unit() * std::f32::consts::TAU;
            let (dx, dz) = (e.cos(), e.sin());
            // Two metres back there is a face that is 2 m higher or more.
            if g.at(x - dx * 1.5, z - dz * 1.5).0 - here.0 < 2.0 { continue; }
            got += 1;
            let v = V::new(dx * 3.2, -(8.0 + 6.0 * r.unit()), dz * 3.2);
            let t = tumble(g, (x, z), v, V::new(dx, 0.0, dz));
            rest.push(t.0);
            roll.push(if t.1.is_nan() { t.0 } else { t.1 });
            slow.push(if t.2.is_nan() { t.0 } else { t.2 });
        }
    }
    let q = |v: &mut Vec<f32>| format!("{:.2} s, slowest tenth {:.2} s", quantile(v, 0.5), quantile(v, 0.9));
    println!("{} tumbles at the foot of a face, 8 to 14 m/s: at rest in the middle after {} (the game adds the time to stand up)", rest.len(), q(&mut rest));
    println!("  could roll out after {}; and only when slower than 4.5 m/s after {}", q(&mut roll), q(&mut slow));
}
