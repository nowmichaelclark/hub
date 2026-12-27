//! Leaves of Bent Fables: the rule of today (`falling` in `src/effects.rs`
//! at commit 50ce9c1, one layer, no wind changes) beside leaves that follow
//! the falling-strip model of Andersen, Pesavento and Wang (2005).
//!
//! `leaves now|fall SEED COUNT SECONDS FPS` prints a key a line: leaf, time,
//! x, y, turn, jump. `leaves cost` times both.

use std::f32::consts::TAU;
use std::time::Instant;

struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }
    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
}

#[derive(Clone, Copy)]
struct Pose {
    t: f32,
    at: [f32; 2],
    turn: f32,
    jump: bool,
}

/// The picture, the height of a leaf and the seconds of one fall.
const W: f32 = 2880.0;
const H: f32 = 2160.0;
const LEAF: f32 = 170.0;
const FALL: f32 = 5.0;
const WIND: f32 = 0.12;

/// As `falling` writes them: eight steps a fall, a sine from side to side.
fn now(n: usize, i: usize, until: f32, dice: &mut Dice) -> Vec<Pose> {
    let (top, bottom) = (-LEAF, H + LEAF);
    let period = FALL * (bottom - top) / H / dice.between(0.85, 1.2);
    let mut t0 = -period * (i as f32 + dice.roll()) / n as f32;
    let mut out = Vec::new();
    while t0 < until {
        let x = dice.between(0.0, W) - WIND * (bottom - top) / 2.0;
        let phase = dice.roll();
        let way = if dice.roll() < 0.5 { -1.0 } else { 1.0 };
        for k in 0..=8 {
            let a = k as f32 / 8.0;
            let s = (TAU * (a * 1.5 + phase)).sin() * way;
            let at = [x + WIND * (bottom - top) * a + 220.0 * s, top + (bottom - top) * a];
            out.push(Pose { t: t0 + period * a, at, turn: 50.0 * s + 360.0 * phase, jump: k == 0 });
        }
        t0 += period;
    }
    out
}

/// The strip's speeds along and across itself, its spin, its angle to the
/// ground and its place (y up), in half widths and `U`.
type Strip = [f32; 6];

fn rate(s: &Strip, i: f32) -> Strip {
    let [vx, vy, w, a, ..] = *s;
    let v2 = vx * vx + vy * vy + 1e-9;
    let v = v2.sqrt();
    let g = std::f32::consts::FRAC_2_PI * (-1.2 * vx * vy / v + std::f32::consts::PI * w);
    let d = std::f32::consts::FRAC_1_PI * (1.4 - (vx * vx - vy * vy) / v2) * v;
    let (sin, cos) = a.sin_cos();
    [
        ((i + 1.0) * w * vy - g * vy - sin - d * vx) / i,
        (-i * w * vx + g * vx - cos - d * vy) / (i + 1.0),
        (-vx * vy - (0.2 + 0.2 * w.abs()) * w) / (0.25 * (i + 0.5)),
        w,
        vx * cos - vy * sin,
        vx * sin + vy * cos,
    ]
}

/// One step of the fourth order.
fn step(s: &mut Strip, i: f32, h: f32) {
    let add = |s: &Strip, k: &Strip, h: f32| -> Strip { std::array::from_fn(|n| s[n] + k[n] * h) };
    let k1 = rate(s, i);
    let k2 = rate(&add(s, &k1, h / 2.0), i);
    let k3 = rate(&add(s, &k2, h / 2.0), i);
    let k4 = rate(&add(s, &k3, h), i);
    *s = std::array::from_fn(|n| s[n] + h / 6.0 * (k1[n] + 2.0 * k2[n] + 2.0 * k3[n] + k4[n]));
}

/// The keys that keep the path: points further than `far` pixels (a degree
/// counts as `DEGREE` pixels) from the line between their neighbors.
const DEGREE: f32 = 1.5;
fn thin(p: &[Pose], far: f32) -> Vec<Pose> {
    let mut keep = vec![false; p.len()];
    let mut stack = vec![(0, p.len() - 1)];
    keep[0] = true;
    keep[p.len() - 1] = true;
    while let Some((a, b)) = stack.pop() {
        let (mut worst, mut at) = (far, 0);
        for i in a + 1..b {
            let u = (p[i].t - p[a].t) / (p[b].t - p[a].t);
            let off = |x: f32, y: f32, z: f32| x + (y - x) * u - z;
            let e = (off(p[a].at[0], p[b].at[0], p[i].at[0]).powi(2)
                + off(p[a].at[1], p[b].at[1], p[i].at[1]).powi(2)
                + (off(p[a].turn, p[b].turn, p[i].turn) * DEGREE).powi(2))
            .sqrt();
            if e > worst {
                (worst, at) = (e, i);
            }
        }
        if at > 0 {
            keep[at] = true;
            stack.push((a, at));
            stack.push((at, b));
        }
    }
    p.iter().zip(keep).filter(|k| k.1).map(|k| *k.0).collect()
}

/// A leaf that falls as the model does. The unit of length is half the leaf,
/// and the unit of time is set so that a fall lasts about as long as today.
fn fall(n: usize, i: usize, until: f32, fps: f32, far: f32, dice: &mut Dice) -> Vec<Pose> {
    // Most flutter, a few tumble.
    let kind = if dice.roll() < 0.75 { dice.between(1.02, 1.15) } else { dice.between(1.24, 1.32) };
    let unit = LEAF / 2.0;
    // The model's mean fall in U, so that every kind crosses the picture in
    // about the time a leaf takes today.
    const MEAN: [(f32, f32); 9] = [(0.8, 0.33), (0.9, 0.39), (1.0, 0.45), (1.1, 0.58), (1.15, 0.75), (1.25, 0.95), (1.3, 0.58), (1.4, 0.33), (1.5, 0.47)];
    let speed = MEAN.windows(2).find(|w| kind <= w[1].0).map_or(0.47, |w| w[0].1 + (w[1].1 - w[0].1) * (kind - w[0].0) / (w[1].0 - w[0].0));
    let second = FALL * dice.between(0.85, 1.2) * speed * unit / H; // seconds a unit of time
    let h = 1.0 / fps / second;
    let parts = (h / 0.2).ceil().max(1.0);
    let mut s: Strip = [0.5, 0.0, 0.0, dice.between(-0.6, 0.6), 0.0, 0.0];
    for _ in 0..(40.0 + 16.0 * dice.roll()) as usize * 5 {
        step(&mut s, kind, 0.2);
    }
    let (top, bottom) = (-LEAF, H + LEAF);
    let mut out = Vec::new();
    // At the start, somewhere on the way down.
    let mut y = top + (bottom - top) * (i as f32 + dice.roll()) / n as f32;
    let mut t = 0.0;
    while t < until {
        let x = dice.between(0.0, W);
        let way = if dice.roll() < 0.5 { -1.0 } else { 1.0 };
        let rest = 360.0 * dice.roll();
        s[4] = 0.0;
        s[5] = 0.0;
        let mut one = Vec::new();
        let begin = t;
        while y - s[5] * unit < bottom && t < until + 1.0 {
            let at = [x + way * s[4] * unit + WIND * H / FALL * (t - begin), y - s[5] * unit];
            one.push(Pose { t, at, turn: rest - way * s[3].to_degrees(), jump: one.is_empty() });
            for _ in 0..parts as usize {
                step(&mut s, kind, h / parts);
            }
            t += 1.0 / fps;
        }
        if one.len() > 1 {
            out.extend(thin(&one, far));
        }
        y = top;
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let num = |i: usize| a.get(i).and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0);
    if a.first().is_some_and(|x| x == "cost") {
        for (name, which) in [("now", 0), ("fall", 1)] {
            let mut best = f64::MAX;
            for _ in 0..20 {
                let t = Instant::now();
                for seed in 0..200u64 {
                    let mut dice = Dice(seed);
                    for i in 0..16 {
                        std::hint::black_box(if which == 0 { now(16, i, 20.0, &mut dice) } else { fall(16, i, 20.0, 30.0, 12.0, &mut dice) });
                    }
                }
                best = best.min(t.elapsed().as_secs_f64() / 200.0);
            }
            println!("{name}: 16 leaves for 20 s made in {:.1} us", best * 1e6);
        }
        return;
    }
    let (seed, count, seconds, fps) = (num(1) as u64, num(2) as usize, num(3), num(4));
    let far = if a.len() > 5 { num(5) } else { 12.0 };
    let mut dice = Dice(seed.wrapping_mul(7919) + 6);
    for i in 0..count {
        let keys = if a[0] == "now" { now(count, i, seconds, &mut dice) } else { fall(count, i, seconds, fps, far, &mut dice) };
        for k in keys {
            println!("{i} {:.4} {:.1} {:.1} {:.1} {}", k.t, k.at[0], k.at[1], k.turn, u8::from(k.jump));
        }
    }
}
