//! E14: the follow camera of Broken Friends in a cave, without Godot.
//!
//! The rules are those of `rust/game/src/follow_camera.rs` (commit 4dfe215)
//! for a bear in a cave: the cave field first, then a ball against the cave
//! meshes. The mathematics of `motion.rs` is the game's own file.

#[allow(dead_code)]
#[path = "../work/bf/rust/game/src/motion.rs"]
mod motion;

use bf_worldgen::cave_mesh::CaveWorld;
use motion::{arm_pitch, bear_distance, body_room, fade_at, follow_lift, room_past_a_wall, room_pitch, swing_yaw, Boom};
use std::cell::Cell;
use std::collections::HashMap;

pub type P3 = [f32; 3];

pub fn add(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: P3, k: f32) -> P3 {
    a.map(|v| v * k)
}
pub fn dot(a: P3, b: P3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn len(a: P3) -> f32 {
    dot(a, a).sqrt()
}
fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

// The settings of the camera (the defaults of `BfFollowCamera`, `main.tscn`).
const DISTANCE: f32 = 1.8;
pub const LOOK_HEIGHT: f32 = 0.38;
const CAVE_CLEARANCE: f32 = 0.2;
const ARM_SOFT: f32 = 10.0;
const ARM_LIMIT: f32 = 25.0;
const CLOSE_DISTANCE: f32 = 0.9;
const CLOSE_RISE: f32 = 0.2;
const FADE_START: f32 = 0.38;
const FADE_END: f32 = 0.2;
const ZOOM_OUT: f32 = 4.0;
const MIN_DISTANCE: f32 = 0.7;
const LIFT_STEPS: u32 = 6;
const LIFT_MAX: f32 = 85.0;
const LIFT_RETURN: f32 = 60.0;
const SWING_RETURN: f32 = 90.0;
const BODY_CLEARANCE: f32 = 0.05;
const NEAR: f32 = 0.03;
/// Godot's default, in degrees, and a wide screen.
const FOV: f32 = 75.0;
const ASPECT: f32 = 16.0 / 9.0;
const START_STEP: f32 = 0.2;
const WAY_PARTS: [f32; 7] = [0.0, 0.17, 0.33, 0.5, 0.67, 0.83, 1.0];
const SWINGS: [f32; 9] = [45.0, -45.0, 90.0, -90.0, 135.0, -135.0, 180.0, 157.5, -157.5];

/// The triangles of the caves, for balls and rays.
pub struct Mesh {
    tri: Vec<([P3; 3], P3)>,
    cells: HashMap<[i32; 3], Vec<u32>>,
}

/// The mesh is seen this far from a point, in metres.
const SEEN: f32 = 0.5;

fn nearest(t: &[P3; 3], p: P3) -> P3 {
    // The closest point of a triangle (Ericson, Real-Time Collision Detection, 5.1.5).
    let (a, b, c) = (t[0], t[1], t[2]);
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return add(a, mul(ab, d1 / (d1 - d3)));
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return add(a, mul(ac, d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return add(b, mul(sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6))));
    }
    let k = 1.0 / (va + vb + vc);
    add(a, add(mul(ab, vb * k), mul(ac, vc * k)))
}

impl Mesh {
    /// The corners go clockwise, seen from the air.
    pub fn new(tris: &[[P3; 3]]) -> Self {
        let mut tri = Vec::with_capacity(tris.len());
        let mut cells: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
        for t in tris {
            let n = cross(sub(t[2], t[0]), sub(t[1], t[0]));
            let l = len(n);
            if l < 1e-9 {
                continue;
            }
            let i = tri.len() as u32;
            tri.push((*t, mul(n, 1.0 / l)));
            let lo: [i32; 3] = std::array::from_fn(|k| (t.iter().map(|p| p[k]).fold(f32::INFINITY, f32::min) - SEEN).floor() as i32);
            let hi: [i32; 3] = std::array::from_fn(|k| (t.iter().map(|p| p[k]).fold(f32::NEG_INFINITY, f32::max) + SEEN).floor() as i32);
            for z in lo[2]..=hi[2] {
                for y in lo[1]..=hi[1] {
                    for x in lo[0]..=hi[0] {
                        cells.entry([x, y, z]).or_default().push(i);
                    }
                }
            }
        }
        Self { tri, cells }
    }

    /// The distance to the mesh, and to the faces that look at the point.
    /// Never more than `SEEN`.
    pub fn distance(&self, p: P3) -> (f32, f32) {
        let mut best = (SEEN * SEEN, SEEN * SEEN);
        for &i in self.cells.get(&p.map(|v| v.floor() as i32)).into_iter().flatten() {
            let (t, n) = &self.tri[i as usize];
            let side = dot(sub(p, t[0]), *n);
            if side * side >= best.0.max(best.1) {
                continue;
            }
            let d = sub(p, nearest(t, p));
            let d2 = dot(d, d);
            best.0 = best.0.min(d2);
            if side >= 0.0 {
                best.1 = best.1.min(d2);
            }
        }
        (best.0.sqrt(), best.1.sqrt())
    }

    /// The first face that looks at the start of the line, as a distance.
    pub fn ray(&self, from: P3, to: P3) -> Option<f32> {
        self.face(from, to).map(|f| f.0)
    }

    /// The same, with the direction of the face.
    pub fn face(&self, from: P3, to: P3) -> Option<(f32, P3)> {
        let d = sub(to, from);
        let l = len(d);
        if l < 1e-6 {
            return None;
        }
        let dir = mul(d, 1.0 / l);
        let mut best: Option<(f32, P3)> = None;
        let steps = (l / SEEN).ceil() as i32;
        let mut last = [i32::MIN; 3];
        for k in 0..=steps {
            let c = add(from, mul(d, k as f32 / steps as f32)).map(|v| v.floor() as i32);
            if c == last {
                continue;
            }
            last = c;
            for &i in self.cells.get(&c).into_iter().flatten() {
                let (t, n) = &self.tri[i as usize];
                let down = dot(dir, *n);
                if down >= -1e-9 {
                    continue;
                }
                let at = dot(sub(t[0], from), *n) / down;
                if at < 0.0 || at > l || best.is_some_and(|b| at >= b.0) {
                    continue;
                }
                let p = add(from, mul(dir, at));
                if (0..3).all(|e| dot(cross(sub(t[(e + 1) % 3], t[e]), sub(p, t[e])), *n) <= 1e-6) {
                    best = Some((at, *n));
                }
            }
        }
        best
    }

    /// The way of a ball from `from` along `dir`; `None` if it starts at rock.
    fn ball(&self, from: P3, dir: P3, wanted: f32, radius: f32) -> Option<f32> {
        if self.distance(from).0 < radius {
            return None;
        }
        let mut t = 0.0;
        while t < wanted {
            let d = self.distance(add(from, mul(dir, t))).1;
            if d < radius {
                // Back to the last free place.
                return Some((t - 0.004).max(0.0));
            }
            t += (d - radius).max(0.004);
        }
        Some(wanted)
    }
}

fn way_parts(boom: &Boom, end: f32) -> impl Iterator<Item = (f32, f32)> + '_ {
    let blend = boom.blend;
    WAY_PARTS
        .windows(2)
        .map(move |w| (w[0] * blend, w[1] * blend))
        .chain(std::iter::once((blend, f32::INFINITY)))
        .map(move |(a, b)| (a, b.min(end)))
        .filter(|(a, b)| b > a)
}

/// What the camera keeps from one frame to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub distance: f32,
    pub rise: f32,
    pub swing: f32,
    pub lift: f32,
}

impl Default for State {
    fn default() -> Self {
        Self { distance: DISTANCE, rise: CLOSE_RISE, swing: 0.0, lift: 0.0 }
    }
}

/// One picture.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub at: P3,
    /// The direction from the camera into the picture.
    pub ahead: P3,
    pub distance: f32,
    /// The part of the bear that shows, 0 to 1.
    pub shown: f32,
    /// The turn and the lift that the camera adds to the look, in degrees.
    pub swing: f32,
    pub lift: f32,
    /// The camera or a corner of the picture is this deep under the floor of
    /// the field, in metres (0: it is not).
    pub under: f32,
    /// The box from the camera to the near plane touches the mesh.
    pub touch: bool,
    /// Rock of the mesh between the bear and the camera.
    pub blocked: bool,
}

impl Shot {
    pub fn in_rock(&self) -> bool {
        self.under > 0.0 || self.touch
    }
    /// The bear is hidden, or the look is not the player's.
    pub fn taken(&self) -> bool {
        self.shown < 0.5 || self.swing.abs() > 5.0 || self.lift.abs() > 5.0
    }
}

pub fn direction(yaw: f32, pitch: f32) -> P3 {
    let ((sy, cy), (sp, cp)) = (yaw.sin_cos(), pitch.sin_cos());
    [sy * cp, sp, cy * cp]
}

/// Settings that a cure may change.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    pub cave_clearance: f32,
    pub body_clearance: f32,
}

impl Default for Rules {
    fn default() -> Self {
        Self { cave_clearance: CAVE_CLEARANCE, body_clearance: BODY_CLEARANCE }
    }
}

pub struct Camera<'a> {
    pub world: &'a CaveWorld,
    pub mesh: &'a Mesh,
    pub rules: Rules,
}

impl Camera<'_> {
    fn cave_ray(&self, from: P3, dir: P3, max: f32) -> f32 {
        self.world.caves.ray_hit(&self.world.ground, from, dir, max).unwrap_or(max)
    }

    pub fn floor_at(&self, p: P3) -> f32 {
        self.world.caves.floor_under(&self.world.ground, p, 600.0)
    }

    fn cave_room(&self, boom: &Boom, wanted: f32, clearance: f32) -> f32 {
        for (a, b) in way_parts(boom, wanted) {
            let (from, to) = (boom.at(a), boom.at(b));
            let length = len(sub(to, from));
            let margin = clearance * (0.5 + 0.5 * (b / boom.blend).min(1.0));
            if length < 1e-4 {
                continue;
            }
            let hit = self.cave_ray(from, mul(sub(to, from), 1.0 / length), length + margin);
            if hit < length + margin {
                return (a + (hit - margin) / length * (b - a)).clamp(0.0, b);
            }
        }
        wanted
    }

    /// One frame for a bear with its feet at `feet`.
    pub fn frame(&self, s: &mut State, feet: P3, yaw: f32, pitch: f32, dt: f32) -> Shot {
        let up = [0.0, 1.0, 0.0];
        let half_h = NEAR * (FOV.to_radians() * 0.5).tan();
        let slim = (NEAR * NEAR + half_h * half_h * (1.0 + ASPECT * ASPECT)).sqrt() + 0.02;
        let radius = slim + self.rules.body_clearance;
        let near_radius = slim + 0.01;
        let target = add(feet, [0.0, LOOK_HEIGHT, 0.0]);
        let sweep = |from: P3, dir: P3, l: f32| self.mesh.ball(from, dir, l, radius).or_else(|| self.mesh.ball(from, dir, l, slim));
        let field = !(self.floor_at(target) > target[1] && sweep(target, up, 0.0).is_some());

        let mut rise = CLOSE_RISE;
        if field {
            rise = rise.min(self.cave_ray(target, up, rise + near_radius) - near_radius);
        }
        rise = sweep(target, up, rise.max(0.0)).unwrap_or(rise);
        s.rise = rise.max(0.0).min(s.rise + ZOOM_OUT * 0.25 * dt);
        let close = add(target, [0.0, s.rise, 0.0]);
        let blend = CLOSE_DISTANCE;
        let (soft, limit) = (ARM_SOFT.to_radians(), ARM_LIMIT.to_radians());
        let boom = |yaw: f32, pitch: f32| Boom { look: target, close, dir: direction(yaw, arm_pitch(pitch, soft, limit)), blend };

        let on_bend = s.distance < blend;
        let too_high = Cell::new(false);
        let now = s.distance;
        let reach = |yaw: f32, pitch: f32| -> Option<(f32, f32)> {
            let boom = boom(yaw, pitch);
            let ground = if !field {
                DISTANCE
            } else {
                let hit = self.cave_ray(target, boom.dir, DISTANCE);
                let line = if hit >= DISTANCE { DISTANCE } else { hit - self.rules.cave_clearance };
                if line >= blend && !on_bend {
                    line
                } else {
                    let bend = self.cave_room(&boom, DISTANCE, self.rules.cave_clearance);
                    if line >= blend && bend < blend {
                        too_high.set(true);
                    }
                    bend
                }
            };
            // The meshes.
            let line = (ground >= blend)
                .then(|| self.mesh.ball(boom.look, boom.dir, ground, radius))
                .flatten()
                .filter(|d| *d >= blend)
                .map(|d| (0.0, d));
            let free = if line.is_some() && !on_bend {
                line
            } else {
                let bend = self.body_reach(&boom, ground, &sweep);
                if line.is_some() && bend.is_none_or(|(_, d)| d < blend) {
                    too_high.set(true);
                    bend.or(Some((0.0, 0.0)))
                } else {
                    bend
                }
            };
            let in_rock = |d: f32| field && { let p = boom.at(d); self.floor_at(p) > p[1] };
            let (from, to) = free?;
            if in_rock(to) {
                return None;
            }
            let at = now.clamp(from, to);
            Some((if in_rock(at) { to } else { from }, to))
        };
        let line_room = |yaw: f32, pitch: f32| -> f32 {
            let dir = direction(yaw, pitch);
            let ground = if !field {
                DISTANCE
            } else {
                let hit = self.cave_ray(target, dir, DISTANCE);
                if hit < DISTANCE { (hit - self.rules.cave_clearance).max(0.0) } else { DISTANCE }
            };
            if ground <= 0.0 {
                return ground;
            }
            if let Some(room) = self.mesh.ball(target, dir, ground, radius) {
                return room;
            }
            let ray = body_room(None, self.mesh.ray(target, add(target, mul(dir, ground))), ground, radius);
            room_past_a_wall(ray, START_STEP, |d| self.mesh.ball(add(target, mul(dir, d)), dir, ray - d, radius).map(|r| d + r))
        };

        let back = SWING_RETURN.to_radians() * dt;
        let swing_back = if s.swing.abs() <= back { 0.0 } else { s.swing - back * s.swing.signum() };
        let lift_back = follow_lift(s.lift, 0.0, LIFT_RETURN.to_radians() * dt);
        let mut straight = false;
        let (from, wanted) = if let Some(d) = reach(yaw + swing_back, pitch + lift_back) {
            s.swing = swing_back;
            s.lift = lift_back;
            d
        } else if let Some(d) = (s.swing != 0.0 || s.lift != 0.0).then(|| reach(yaw + s.swing, pitch + s.lift)).flatten() {
            d
        } else {
            let hi = LIFT_MAX.to_radians().min(1.55);
            let lo = -limit;
            let lifted = |yaw: f32| room_pitch(pitch.max(lo), hi, lo, LIFT_STEPS, MIN_DISTANCE, |p| line_room(yaw, p));
            let mut swing = 0.0;
            let mut found = lifted(yaw);
            if found.1 < MIN_DISTANCE {
                let offsets = SWINGS.map(f32::to_radians);
                if let Some(o) = swing_yaw(&offsets, MIN_DISTANCE, |o| lifted(yaw + o).1) {
                    swing = o;
                    found = lifted(yaw + o);
                }
            }
            s.swing = swing;
            s.lift = found.0 - pitch;
            straight = true;
            (found.1, found.1)
        };
        if too_high.get() {
            s.rise *= 0.5;
        }
        let (yaw, pitch) = (yaw + s.swing, pitch + s.lift);
        let mut boom = boom(yaw, pitch);
        if straight {
            boom.close = boom.look;
            boom.dir = direction(yaw, pitch);
        }
        // In a cave the camera comes nearer without delay.
        s.distance = if wanted >= s.distance { (s.distance + ZOOM_OUT * dt).min(wanted) } else { wanted }.max(from);
        let at = boom.at(s.distance);
        let ahead = mul(direction(yaw, pitch), -1.0);
        let (under, touch) = self.clip(at, ahead);
        let way = sub(at, target);
        let l = len(way);
        Shot {
            at,
            ahead,
            distance: s.distance,
            shown: fade_at(bear_distance(at, feet), FADE_END, FADE_START),
            swing: s.swing.to_degrees(),
            lift: s.lift.to_degrees(),
            under,
            touch,
            blocked: l > 0.11 && self.mesh.ray(target, sub(at, mul(way, 0.06 / l))).is_some(),
        }
    }

    fn body_reach(&self, boom: &Boom, wanted: f32, sweep: &impl Fn(P3, P3, f32) -> Option<f32>) -> Option<(f32, f32)> {
        let mut room: Option<(f32, f32)> = None;
        for (a, b) in way_parts(boom, wanted.max(1e-3)) {
            let (from, to) = (boom.at(a), boom.at(b));
            let length = len(sub(to, from)).max(1e-5);
            if room.is_none() && a > 0.0 && self.mesh.ray(boom.look, from).is_some() {
                return None;
            }
            match sweep(from, mul(sub(to, from), 1.0 / length), length) {
                Some(d) => {
                    room = Some((room.map_or(a, |r| r.0), a + d / length * (b - a)));
                    if d < length - 1e-4 {
                        break;
                    }
                }
                None if room.is_some() => break,
                None => {}
            }
        }
        let (start, mut end) = room?;
        for _ in 0..5 {
            if end <= start || sweep(boom.at(end), [0.0, 1.0, 0.0], 0.0).is_some() {
                break;
            }
            end = (end - 0.04).max(start);
        }
        Some((start, end))
    }

    /// The camera probe of the game: the depth under the floor of the field,
    /// and a touch of the mesh (a ball in place of the probe's small box).
    fn clip(&self, at: P3, ahead: P3) -> (f32, bool) {
        const TOLERANCE: f32 = 0.02;
        let half_h = NEAR * (FOV.to_radians() * 0.5).tan();
        let half_w = half_h * ASPECT;
        let mut under = (self.floor_at(at) - at[1]).max(0.0);
        if under <= TOLERANCE {
            let right = cross(ahead, [0.0, 1.0, 0.0]);
            let right = mul(right, 1.0 / len(right).max(1e-6));
            let up = cross(right, ahead);
            let mid = add(at, mul(ahead, NEAR));
            for i in 0..9 {
                let (x, y) = ((i % 3) as f32 - 1.0, (i / 3) as f32 - 1.0);
                let q = add(mid, add(mul(right, x * half_w), mul(up, y * half_h)));
                under = under.max(self.floor_at(q) - q[1]);
            }
        }
        let mid = add(at, mul(ahead, NEAR * 0.5));
        (if under > TOLERANCE { under } else { 0.0 }, self.mesh.distance(mid).0 < half_h)
    }

    /// The picture once the camera is at rest.
    pub fn rest(&self, feet: P3, yaw: f32, pitch: f32) -> Shot {
        let mut s = State::default();
        let mut shot = self.frame(&mut s, feet, yaw, pitch, 1.0);
        for _ in 0..4 {
            let was = s;
            shot = self.frame(&mut s, feet, yaw, pitch, 1.0);
            if s == was {
                break;
            }
        }
        shot
    }
}

/// All looks from one place: 24 directions at three pitches.
#[derive(Default, Clone, Copy)]
pub struct Seen {
    pub looks: u32,
    pub rock: u32,
    pub under: u32,
    pub touch: u32,
    pub hidden: u32,
    pub turned: u32,
    pub taken: u32,
    pub blocked: u32,
    pub near: f32,
    /// Looks at the wall that the bear hangs on: the camera is on the side of the air.
    pub at_wall: u32,
    pub at_wall_hidden: u32,
    pub at_wall_turned: u32,
}

/// Turns the camera round the bear. `wall` is the way out from the wall that
/// the bear hangs on.
pub fn look(c: &Camera, feet: P3, wall: Option<P3>) -> Seen {
    let mut s = Seen { near: f32::INFINITY, ..Default::default() };
    for pitch in [-20f32, 10.0, 45.0] {
        for k in 0..24 {
            let shot = c.rest(feet, k as f32 / 24.0 * std::f32::consts::TAU, pitch.to_radians());
            s.looks += 1;
            s.rock += shot.in_rock() as u32;
            s.under += (shot.under > 0.0) as u32;
            s.touch += shot.touch as u32;
            s.hidden += (shot.shown < 0.5) as u32;
            s.turned += (shot.swing.abs() > 5.0 || shot.lift.abs() > 5.0) as u32;
            s.taken += shot.taken() as u32;
            s.blocked += shot.blocked as u32;
            s.near = s.near.min(shot.distance);
            if wall.is_some_and(|n| dot(direction(k as f32 / 24.0 * std::f32::consts::TAU, 0.0), n) > 0.25) {
                s.at_wall += 1;
                s.at_wall_hidden += (shot.shown < 0.5) as u32;
                s.at_wall_turned += (shot.swing.abs() > 5.0 || shot.lift.abs() > 5.0) as u32;
            }
        }
    }
    s
}

impl std::fmt::Display for Seen {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        write!(
            f,
            "rock {} (under {}, touch {}) hidden {} turned {} taken {} blocked {} of {}, nearest {:.2} m; at the wall {} hidden {} turned {}",
            s.rock, s.under, s.touch, s.hidden, s.turned, s.taken, s.blocked, s.looks, s.near, s.at_wall, s.at_wall_hidden, s.at_wall_turned
        )
    }
}

/// A place to stand under `p`: flat enough, and wide enough for the bear.
pub fn stand(c: &Camera, p: P3) -> Option<P3> {
    let (caves, ground) = (&c.world.caves, &c.world.ground);
    if caves.air_value(ground, p) <= 0.0 || !caves.in_cave(ground, p) || ground.sample_world(p[0], p[2]) < p[1] + 1.5 {
        return None;
    }
    let y = c.floor_at(p);
    if !y.is_finite() || p[1] - y > 20.0 {
        return None;
    }
    let mut feet = [p[0], y + 0.02, p[2]];
    // The mesh is the floor of the bear.
    if let Some(d) = c.mesh.ray(add(feet, [0.0, 0.4, 0.0]), add(feet, [0.0, -0.6, 0.0])) {
        feet[1] += 0.4 - d;
    }
    let at = |dx: f32, dz: f32| c.floor_at([feet[0] + dx, feet[1] + 0.3, feet[2] + dz]);
    let (gx, gz) = (at(0.2, 0.0) - at(-0.2, 0.0), at(0.0, 0.2) - at(0.0, -0.2));
    if (gx.hypot(gz) / 0.4).atan().to_degrees() > 50.0 {
        return None;
    }
    // On a slope the capsule stands a little higher.
    (0..4).map(|k| add(feet, [0.0, k as f32 * 0.03, 0.0])).find(|f| (0..3).all(|k| c.mesh.distance(add(*f, [0.0, 0.12 + 0.085 * k as f32, 0.0])).0 >= 0.10))
}
