//! Five rules that turn the stick into movement on the ground.
use crate::ground::Ground;

pub const DT: f32 = 1.0 / 60.0;
const JOG: f32 = 3.2;
/// The gravity on the bear (`fall_acceleration` in `bear.rs`).
const G: f32 = 14.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rule {
    /// `walk` in `bear.rs` with `move_and_slide` of Godot 4.7.1.
    Today,
    /// `update_walking_speed`, `apply_slope_accel` and `update_sliding` of
    /// Super Mario 64, as the n64decomp project rebuilt them. Mario is 160
    /// units tall, so one unit is 2.5 mm here. 30 steps a second.
    Mario,
    /// `UpdateGroundMovementControls` and `ApplyPhysics` of Overgrowth, with
    /// its 8 m/s turned into the jog of the bear. 120 steps a second.
    Overgrowth,
    /// `Friction`, `Accelerate` and `WalkMove` of Valve's Source engine, with
    /// 320 units a second turned into the jog.
    Source,
    /// The new rule. `n` holds its numbers.
    Slope(Numbers),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Numbers {
    /// How much a slope along the way changes the speed of the run.
    pub lean: f32,
    /// How fast speed above the run goes away, in m/s each second.
    pub fade: f32,
    /// The rolling friction of a tuck, and what no grip takes from it.
    pub roll: f32,
    /// The drag of a tuck for each (m/s) of speed squared, in 1/m.
    pub drag: f32,
    /// How fast a tuck can turn, in radians a second.
    pub steer: f32,
}
impl Default for Numbers { fn default() -> Self { Numbers { lean: 0.6, fade: 3.0, roll: 0.14, drag: 0.09, steer: 2.2 } } }

#[derive(Clone, Copy, Debug, Default)]
pub struct Body {
    pub x: f32, pub y: f32, pub z: f32,
    /// The velocity. On the ground, y follows the slope.
    pub v: [f32; 3],
    pub air: bool,
    pub tuck: bool,
    yaw: f32,
    f: f32,
    /// The hardest hit of a landing so far, in m/s.
    pub hit: f32,
}
fn len(x: f32, z: f32) -> f32 { (x * x + z * z).sqrt() }
fn wrap(a: f32) -> f32 { (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI }

impl Body {
    pub fn new(g: &Ground, x: f32, z: f32, yaw: f32) -> Body { Body { x, y: g.at(x, z).0, z, yaw, ..Default::default() } }
    /// The speed over the ground, along the slope.
    pub fn speed(&self) -> f32 { (self.v[0] * self.v[0] + self.v[1] * self.v[1] + self.v[2] * self.v[2]).sqrt() }

    /// One step of 1/60 s. `wish` is the stick (1 long at most). `tuck` is
    /// the button of the new rule.
    pub fn step(&mut self, g: &Ground, rule: Rule, wish: (f32, f32), tuck: bool) {
        match rule {
            Rule::Today => self.today(g, wish),
            Rule::Mario => { self.f += 0.5; if self.f >= 1.0 { self.f -= 1.0; self.mario(g, wish); } }
            Rule::Overgrowth => { self.overgrowth(g, wish); self.overgrowth(g, wish); }
            Rule::Source => self.source(g, wish),
            Rule::Slope(n) => self.slope(g, wish, tuck, n),
        }
    }

    fn today(&mut self, g: &Ground, w: (f32, f32)) {
        let (tx, tz) = (w.0 * JOG, w.1 * JOG);
        let most = if w == (0.0, 0.0) { 24.0 } else { 18.0 } * DT;
        let (dx, dz) = (tx - self.v[0], tz - self.v[2]);
        let d = len(dx, dz);
        let k = if d <= most { 1.0 } else { most / d };
        let (vx, vz) = (self.v[0] + dx * k, self.v[2] + dz * k);
        // The engine takes the part of the motion that points into the slope
        // away and keeps the direction, so a way up is slower. On the way
        // down, the snap puts the bear on the ground again.
        let (_, sx, sz) = g.at(self.x, self.z);
        let s = len(vx, vz);
        let mut part = 1.0;
        if s > 1e-6 {
            let up = (sx * vx + sz * vz) / s;
            if up > 0.0 {
                let n = (1.0 + sx * sx + sz * sz).sqrt();
                part = (1.0 - (up / n).powi(2)).sqrt() / (1.0 + up * up).sqrt();
            }
        }
        self.go(g, vx * part * DT, vz * part * DT);
        self.v = [vx, 0.0, vz];
    }

    fn source(&mut self, g: &Ground, w: (f32, f32)) {
        let s = len(self.v[0], self.v[2]);
        if s > 1e-4 {
            let drop = s.max(1.0) * 4.0 * DT;
            let k = (s - drop).max(0.0) / s;
            self.v[0] *= k;
            self.v[2] *= k;
        }
        let l = len(w.0, w.1);
        if l > 1e-4 {
            let (dx, dz, want) = (w.0 / l, w.1 / l, l * JOG);
            let add = want - (self.v[0] * dx + self.v[2] * dz);
            if add > 0.0 {
                let a = (10.0 * DT * want).min(add);
                self.v[0] += a * dx;
                self.v[2] += a * dz;
            }
        }
        self.go(g, self.v[0] * DT, self.v[2] * DT);
    }

    fn overgrowth(&mut self, g: &Ground, w: (f32, f32)) {
        const K: f32 = 0.4;
        let dt = DT / 2.0;
        let (_, sx, sz) = g.at(self.x, self.z);
        let n = (1.0 + sx * sx + sz * sz).sqrt();
        // The level part of the normal of the ground.
        let (nx, nz) = (-sx / n, -sz / n);
        let flat = len(nx, nz);
        let (mut tx, mut tz) = w;
        if flat > 0.6 {
            let (ux, uz) = (nx / flat, nz / flat);
            let along = tx * ux + tz * uz;
            if flat > 0.9 && along < 0.0 { tx -= along * ux; tz -= along * uz; }
            if self.v[0] * ux + self.v[2] * uz > -0.8 * K {
                let along = tx * ux + tz * uz;
                tx += (flat - along) * ux;
                tz += (flat - along) * uz;
            }
            let l = len(tx, tz);
            if l > 1.0 { tx /= l; tz /= l; }
        }
        // Along the ground.
        let l = len(tx, tz);
        let moving = l > 1e-4;
        let rise = if moving { (sx * tx + sz * tz) / l } else { 0.0 };
        let c = 1.0 / (1.0 + rise * rise).sqrt();
        let up = rise * c * l;
        let mut most = 8.0 * K * (1.0 - up);
        most = most.max(self.speed() * 0.98).min(12.0 * K);
        if moving {
            let a = 35.0 * K * dt;
            self.v[0] += tx * c * a;
            self.v[2] += tz * c * a;
            let k = (-35.0 * K * dt / most).exp();
            self.v[0] *= k;
            self.v[2] *= k;
        } else {
            self.v[0] *= 0.95;
            self.v[2] *= 0.95;
        }
        self.go(g, self.v[0] * dt, self.v[2] * dt);
        self.v[1] = sx * self.v[0] + sz * self.v[2];
    }

    fn mario(&mut self, g: &Ground, w: (f32, f32)) {
        const U: f32 = 0.0025 * 30.0; // units a frame to m/s
        let (_, sx, sz) = g.at(self.x, self.z);
        let n = (1.0 + sx * sx + sz * sz).sqrt();
        let (ny, steep) = (1.0 / n, len(sx, sz) / n);
        let down = (-sx).atan2(-sz);
        let mag = len(w.0, w.1) * 32.0;
        let want = w.0.atan2(w.1);
        // The speed along the face, in units a frame.
        let mut f = self.v[0] / U * self.yaw.sin() + self.v[2] / U * self.yaw.cos();
        let facing_down = wrap(down - self.yaw).abs() < std::f32::consts::FRAC_PI_2;
        let slope = ny <= 0.965_925_8;
        if self.tuck || (ny <= 0.788_010_8 && facing_down) {
            self.tuck = true;
            let (mut vx, mut vz) = (self.v[0] / U, self.v[2] / U);
            let old = len(vx, vz);
            let slide = vx.atan2(vz);
            let (fw, sw) = ((want - slide).cos() * mag / 32.0, (want - slide).sin() * mag / 32.0);
            let loss = fw * 0.02 + 0.92;
            vx += vz * sw * 0.05;
            vz -= vx * sw * 0.05;
            let new = len(vx, vz);
            if old > 0.0 && new > 0.0 { vx *= old / new; vz *= old / new; }
            vx = (vx + 7.0 * steep * down.sin()) * loss;
            vz = (vz + 7.0 * steep * down.cos()) * loss;
            let s = len(vx, vz);
            let k = if s > 100.0 { 100.0 / s } else { 1.0 };
            self.v = [vx * k * U, 0.0, vz * k * U];
            self.yaw = vx.atan2(vz);
            if !slope && s < 4.0 { self.tuck = false; }
        } else {
            if mag > 0.0 {
                if f < 8.0 && f >= 0.0 && len(self.v[0], self.v[2]) < 1e-3 { f = 8.0; self.yaw = want; }
                // The stick held back at speed: a skid, then the other way.
                let back = wrap(want - self.yaw).abs() > 100f32.to_radians();
                if back && f >= 16.0 || back && f > 0.0 && self.hit < 0.0 {
                    self.hit = -1.0;
                    f = (f - 4.0).max(0.0);
                    if f == 0.0 { self.yaw = want; f = 8.0; self.hit = 0.0; }
                } else {
                    self.hit = 0.0;
                    if f <= 0.0 { f += 1.1 } else if f <= mag { f += 1.1 - f / 43.0 } else if ny >= 0.95 { f -= 1.0 }
                    f = f.min(48.0);
                    let turn = wrap(want - self.yaw);
                    self.yaw += turn.clamp(-0.196_35, 0.196_35);
                }
            } else {
                // `act_braking` above 16, `act_decelerating` below.
                f = if f >= 16.0 { f - 4.0 } else { (f - 1.0).max(0.0) };
            }
            if slope { f += if facing_down { 1.7 } else { -1.7 } * steep; }
            self.v = [f * self.yaw.sin() * U, 0.0, f * self.yaw.cos() * U];
        }
        self.go(g, self.v[0] * ny / 30.0, self.v[2] * ny / 30.0);
    }

    fn slope(&mut self, g: &Ground, w: (f32, f32), tuck: bool, k: Numbers) {
        const R: f32 = 0.11; // the radius of the capsule
        if self.air {
            self.v[0] += w.0 * 18.0 * 0.45 * DT * if len(self.v[0], self.v[2]) < JOG { 1.0 } else { 0.0 };
            self.v[2] += w.1 * 18.0 * 0.45 * DT * if len(self.v[0], self.v[2]) < JOG { 1.0 } else { 0.0 };
            self.v[1] -= G * if self.v[1] < 0.0 { 1.4 } else { 1.0 } * DT;
            self.x += self.v[0] * DT;
            self.y += self.v[1] * DT;
            self.z += self.v[2] * DT;
            let (h, sx, sz) = g.soft(self.x, self.z, R);
            if self.y <= h {
                self.y = h;
                self.air = false;
                let n = (1.0 + sx * sx + sz * sz).sqrt();
                let into = (-sx * self.v[0] + self.v[1] - sz * self.v[2]) / n;
                if into < 0.0 {
                    self.hit = self.hit.max(-into);
                    for (v, a) in self.v.iter_mut().zip([-sx / n, 1.0 / n, -sz / n]) { *v -= into * a; }
                }
            }
            return;
        }
        let (_, sx, sz) = g.soft(self.x, self.z, R);
        let n = (1.0 + sx * sx + sz * sz).sqrt();
        // A hit when the ground turns up in front of a fast bear.
        self.hit = self.hit.max((sx * self.v[0] - self.v[1] + sz * self.v[2]) / n);
        let s = self.speed();
        self.tuck = tuck && s > 1.0;
        let grip = g.grip(self.x, self.z);
        if self.tuck {
            // Gravity along the ground, friction against the way.
            let gx = -G * sx / (n * n);
            let gz = -G * sz / (n * n);
            self.v[0] += gx * DT;
            self.v[2] += gz * DT;
            self.v[1] = sx * self.v[0] + sz * self.v[2];
            let s = self.speed();
            // Loose sand (no grip) takes more, slick rock takes less.
            let rough = k.roll * if grip < 0.25 { 2.5 } else { 0.5 + 0.6 * grip };
            let slow = (rough * G / n + k.drag * s * s) * DT;
            let c = (s - slow).max(0.0) / s.max(1e-4);
            for v in &mut self.v { *v *= c; }
            // The stick turns the way.
            let l = len(w.0, w.1);
            if l > 0.1 {
                let turn = wrap(w.0.atan2(w.1) - self.v[0].atan2(self.v[2])).clamp(-k.steer * DT, k.steer * DT);
                let (a, b) = (turn.cos(), turn.sin());
                (self.v[0], self.v[2]) = (self.v[0] * a + self.v[2] * b, self.v[2] * a - self.v[0] * b);
            }
        } else {
            let l = len(w.0, w.1);
            let (mut tx, mut tz) = (0.0, 0.0);
            let mut rate = 24.0;
            if l > 1e-4 {
                let rise = (sx * w.0 + sz * w.1) / l;
                let c = 1.0 / (1.0 + rise * rise).sqrt();
                let most = JOG * l * (1.0 - k.lean * rise * c) * c;
                (tx, tz) = (w.0 / l * most, w.1 / l * most);
                rate = 18.0;
                // Speed that goes the way of the stick may stay a while.
                let along = (self.v[0] * w.0 + self.v[2] * w.1) / l;
                if along > most {
                    let keep = (along - k.fade * DT).max(most);
                    (tx, tz) = (w.0 / l * keep, w.1 / l * keep);
                }
            }
            let (dx, dz) = (tx - self.v[0], tz - self.v[2]);
            let d = len(dx, dz);
            let c = if d <= rate * DT { 1.0 } else { rate * DT / d };
            self.v[0] += dx * c;
            self.v[2] += dz * c;
        }
        self.v[1] = sx * self.v[0] + sz * self.v[2];
        let before = self.y;
        self.x += self.v[0] * DT;
        self.z += self.v[2] * DT;
        let h = g.soft(self.x, self.z, R).0;
        // The ground falls away faster than the bear: it flies.
        let free = before + self.v[1] * DT - 0.5 * G * DT * DT;
        if free > h + if self.tuck { 0.01 } else { 0.1 } { self.y = free; self.air = true; self.v[1] -= G * DT; } else { self.y = h; }
    }

    fn go(&mut self, g: &Ground, dx: f32, dz: f32) {
        self.x += dx;
        self.z += dz;
        self.y = g.at(self.x, self.z).0;
    }
}
