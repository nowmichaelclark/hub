//! M7b and M7c: ways to simulate a rope that holds the bear, and what the
//! rules of the air do to it. `cargo run --release`
//! The bends on real ground need `lab/motion/ground` first.
#[path = "../../walk/src/ground.rs"]
#[allow(dead_code)]
mod ground;
use std::hint::black_box;
use std::time::Instant;

type V = [f32; 3];
const DT: f32 = 1.0 / 60.0;
/// The bear in the air: `gravity` up, times 1.4 on the way down.
const G: f32 = 14.0;
fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mul(a: V, s: f32) -> V { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn len(a: V) -> f32 { dot(a, a).sqrt() }

/// How the one distance is kept.
#[derive(Clone, Copy, PartialEq)]
enum Hold {
    /// The new velocity is the corrected move over the time (Fristrom 2013).
    Place,
    /// The part of the velocity that makes the rope longer is taken away,
    /// then the place is put back on the length.
    Speed,
    /// The same as Speed, and then the height it had before sets the speed.
    Energy,
}
/// One step of a bear on a rope that is `long` from `pin`.
fn step(p: &mut V, v: &mut V, pin: V, long: f32, hold: Hold, dt: f32) {
    let before = 0.5 * dot(*v, *v) + G * p[1];
    // Half of the new gravity goes in the move (as in velocity Verlet).
    let old = *p;
    let g = [0.0, -G * dt, 0.0];
    *p = add(*p, mul(add(*v, mul(g, 0.5)), dt));
    *v = add(*v, g);
    let d = sub(*p, pin);
    let far = len(d);
    if far <= long { return; }
    let out = mul(d, 1.0 / far);
    *p = add(pin, mul(out, long));
    if hold == Hold::Place { *v = mul(sub(*p, old), 1.0 / dt); return; }
    let away = dot(*v, out);
    if away > 0.0 { *v = sub(*v, mul(out, away)); }
    if hold == Hold::Energy {
        let want = 2.0 * (before - G * p[1]);
        let now = dot(*v, *v);
        // Only small changes: the jerk when the rope gets tight stays.
        if now > 0.01 && want > 0.0 && away < 1.0 { *v = mul(*v, (want / now).sqrt()); }
    }
}
/// A chain of Verlet points with the bear on its end.
struct Chain { p: Vec<V>, last: Vec<V>, w: Vec<f32>, rest: f32, long: f32 }
impl Chain {
    fn new(n: usize, long: f32, dir: V, rope: f32, bear: f32) -> Chain {
        let rest = long / (n - 1) as f32;
        let p: Vec<V> = (0..n).map(|i| mul(dir, rest * i as f32)).collect();
        let mut w = vec![(n - 1) as f32 / rope; n];
        w[0] = 0.0;
        w[n - 1] = 1.0 / bear;
        Chain { last: p.clone(), p, w, rest, long }
    }
    /// `far` adds one check from the pin to each point (long range attachments).
    fn step(&mut self, dt: f32, rounds: u32, far: bool) {
        let n = self.p.len();
        for i in 1..n {
            let now = self.p[i];
            self.p[i] = add(add(now, sub(now, self.last[i])), [0.0, -G * dt * dt, 0.0]);
            self.last[i] = now;
        }
        for _ in 0..rounds {
            for i in 0..n - 1 {
                let d = sub(self.p[i + 1], self.p[i]);
                let l = len(d).max(1e-6);
                let s = (l - self.rest) / l / (self.w[i] + self.w[i + 1]);
                self.p[i] = add(self.p[i], mul(d, s * self.w[i]));
                self.p[i + 1] = sub(self.p[i + 1], mul(d, s * self.w[i + 1]));
            }
        }
        if far {
            for i in 1..n {
                let most = self.rest * i as f32;
                let l = len(self.p[i]);
                if l > most { self.p[i] = mul(self.p[i], most / l); }
            }
        }
    }
}
/// The worst length and the height that is left after 10 s.
fn judge(what: &str, long: f32, mut go: impl FnMut() -> V) {
    let bottom = -long;
    let start = -long * 60f32.to_radians().cos() - bottom;
    let (mut worst, mut top) = (0.0f32, f32::MIN);
    let steps = (14.0 / DT) as usize;
    for i in 0..steps {
        let p = go();
        worst = worst.max((len(p) / long - 1.0).abs() * if len(p) > long { 1.0 } else { 0.0 });
        if i as f32 * DT > 10.0 { top = top.max(p[1] - bottom); }
    }
    println!("{what:46} worst length {:6.2}% too long | height after 10 s {:4.0}%", worst * 100.0, 100.0 * top / start);
}
fn cost(mut f: impl FnMut()) -> f32 {
    let mut best = f32::MAX;
    for _ in 0..7 { let t = Instant::now(); for _ in 0..4000 { f(); } best = best.min(t.elapsed().as_secs_f32() / 4000.0); }
    best * 1e6
}
fn ropes() {
    let a = 60f32.to_radians();
    let dir = [a.sin(), -a.cos(), 0.0];
    println!("A swing of 6 m from 60 degrees at 60 steps a second");
    for (hold, n) in [(Hold::Place, "one distance, speed from the place"), (Hold::Speed, "one distance, speed cut along the rope"), (Hold::Energy, "the same, and the height sets the speed")] {
        let (mut p, mut v) = (mul(dir, 6.0), [0.0; 3]);
        judge(n, 6.0, || { step(&mut p, &mut v, [0.0; 3], 6.0, hold, DT); p });
        let (mut p, mut v) = (mul(dir, 6.0), [0.0; 3]);
        println!("{:46} {:.3} microseconds", "", cost(|| { step(&mut p, &mut v, black_box([0.0; 3]), 6.0, hold, DT); black_box(p); }));
    }
    for rope in [0.12, 0.03] {
        for (rounds, sub, far) in [(10, 1, false), (40, 1, false), (160, 1, false), (1, 10, false), (4, 10, false), (10, 1, true)] {
            let mut c = Chain::new(24, 6.0, dir, rope, 2.0);
            let name = format!("24 points, rope {:.0} g, {} x {} rounds{}", rope * 1000.0, sub, rounds, if far { ", far checks" } else { "" });
            let long = c.long;
            judge(&name, long, || { for _ in 0..sub { c.step(DT / sub as f32, rounds, far); } *c.p.last().unwrap() });
            let mut c = Chain::new(24, 6.0, dir, rope, 2.0);
            println!("{:46} {:.2} microseconds", "", cost(|| { for _ in 0..sub { c.step(black_box(DT / sub as f32), rounds, far); } black_box(&c.p); }));
        }
    }
}

#[derive(Clone, Copy)]
enum Air { Today, Quake, Keep, Free }
/// The bear lets go of a 6 m swing when it is `up` degrees past the bottom.
/// It lands at the height of the bottom of the swing, less `drop`.
fn fly(air: Air, up: f32, stick: f32, start: f32, long: f32, drop: f32) -> f32 {
    let speed = (2.0 * G * long * (up.to_radians().cos() - start.to_radians().cos())).max(0.0).sqrt();
    let (mut vx, mut vy) = (speed * up.to_radians().cos(), speed * up.to_radians().sin());
    let (x0, mut y) = (long * up.to_radians().sin(), long * (1.0 - up.to_radians().cos()));
    let mut x = 0.0;
    let dt = DT;
    while y > -drop {
        match air {
            Air::Today => { let want = 3.2 * stick; let most = if stick != 0.0 { 18.0 } else { 24.0 } * 0.45 * dt; vx += (want - vx).clamp(-most, most); }
            // The part of the speed along the stick grows only up to 0.3 m/s
            // (30 of 320 units of id Software's rule, at the bear's 3.2 m/s).
            Air::Quake => if stick != 0.0 { let along = vx * stick; let room = 0.3 - along; if room > 0.0 { vx += stick * room.min(10.0 * 3.2 * dt); } },
            // Speed over the run stays; the stick can only turn it or brake it.
            Air::Keep => if stick != 0.0 { let want = 3.2 * stick; if vx * stick < 3.2 { let most = 18.0 * 0.45 * dt; vx += (want - vx).clamp(-most, most); } },
            Air::Free => {}
        }
        vy -= G * if vy < 0.0 { 1.4 } else { 1.0 } * dt;
        x += vx * dt;
        y += vy * dt;
    }
    x + x0
}
fn air() {
    println!("\nThe bear lets go of a 6 m swing (from 60 degrees). How far past the hook it lands, m");
    for (long, start) in [(6.0, 60.0), (3.0, 60.0), (6.0, 35.0)] {
        for drop in [0.0, 6.0] {
            let best = |air: Air, stick: f32| (0..=(start as i32)).map(|u| (fly(air, u as f32, stick, start, long, drop), u)).fold((f32::MIN, 0), |a, b| if b.0 > a.0 { b } else { a });
            let free = best(Air::Free, 0.0);
            println!("rope {long} m from {start} degrees, lands {drop} m under the swing: free flight {:.1} m (lets go at {} degrees)", free.0, free.1);
            for (a, n) in [(Air::Today, "today"), (Air::Quake, "Quake"), (Air::Keep, "keeps the speed")] {
                let b = [best(a, 1.0), best(a, 0.0), (fly(a, free.1 as f32, -1.0, start, long, drop), free.1)];
                println!("   {n:16} stick ahead {:4.1} m ({:3.0}%) | no stick {:4.1} m ({:3.0}%) | stick back {:4.1} m ({:3.0}%)", b[0].0, 100.0 * b[0].0 / free.0, b[1].0, 100.0 * b[1].0 / free.0, b[2].0, 100.0 * b[2].0 / free.0);
            }
        }
    }
}

/// A rope as a list of bend points. `inside` is over 0 in the rock.
struct Bends { pins: Vec<V> }
const SKIN: f32 = 0.03;
impl Bends {
    fn hit(inside: &dyn Fn(V) -> f32, a: V, b: V) -> Option<(V, f32)> {
        let n = (len(sub(b, a)) / 0.1).ceil().max(1.0) as usize;
        let mut worst: Option<(V, f32)> = None;
        for i in 1..n { let p = add(a, mul(sub(b, a), i as f32 / n as f32)); let d = inside(p); if d > worst.map_or(0.0, |w| w.1) { worst = Some((p, d)); } }
        worst
    }
    fn update(&mut self, bear: V, inside: &dyn Fn(V) -> f32, out: &dyn Fn(V, f32) -> V) {
        // Undo a bend when the line past it is free.
        while self.pins.len() > 1 && Self::hit(inside, self.pins[self.pins.len() - 2], bear).is_none() { self.pins.pop(); }
        for _ in 0..4 {
            let Some((p, d)) = Self::hit(inside, *self.pins.last().unwrap(), bear) else { break };
            self.pins.push(out(p, d + SKIN));
        }
    }
    fn used(&self) -> f32 { self.pins.windows(2).map(|w| len(sub(w[1], w[0]))).sum() }
}
/// The bear goes down real steep faces on a rope that is hooked at the top.
fn faces() {
    let (mut straight, mut cut, mut bends, mut all, mut took) = (vec![], vec![], vec![], vec![], vec![]);
    let mut kept = vec![];
    for seed in 1..=24u32 {
        let g = ground::Ground::load(seed);
        let mut r = ground::Rng(u64::from(seed) * 91);
        let mut found = 0;
        for _ in 0..60000 {
            if found >= 25 { break; }
            let (x, z) = (60.0 + r.unit() * 900.0, 60.0 + r.unit() * 900.0);
            let (h, sx, sz) = g.soft(x, z, 0.5);
            let s = sx.hypot(sz);
            if s > 0.5 || s < 0.05 || g.wet(x, z) { continue; }
            let down = [-sx / s, -sz / s];
            // Over 50 degrees somewhere in the next 6 m, and at least 6 m lower.
            let at = |d: f32| g.at(x + down[0] * d, z + down[1] * d).0;
            if !(0..6).any(|i| at(i as f32) - at(i as f32 + 1.0) > 1.2) || h - at(9.0) < 6.0 { continue; }
            found += 1;
            let hook = [x, h + SKIN, z];
            let inside = |p: V| { let (y, a, b) = g.at(p[0], p[2]); (y - p[1]) / (1.0 + a * a + b * b).sqrt() };
            let out = |p: V, by: f32| { let (_, a, b) = g.at(p[0], p[2]); let n = 1.0 / (1.0 + a * a + b * b).sqrt(); add(p, mul([-a * n, n, -b * n], by)) };
            let mut rope = Bends { pins: vec![hook] };
            let (mut deep, mut deep_b, mut most) = (0.0f32, 0.0f32, 0);
            let t = Instant::now();
            let mut n = 0;
            let mut d = 0.0f32;
            // Down at 1 m/s, with a sway of 1.5 m to the sides.
            while d < 9.0 {
                let side = 1.5 * (d * 1.3).sin();
                let (px, pz) = (x + down[0] * d - down[1] * side, z + down[1] * d + down[0] * side);
                let bear = [px, g.at(px, pz).0 + 0.25, pz];
                if let Some((_, k)) = Bends::hit(&inside, hook, bear) { deep = deep.max(k); }
                rope.update(bear, &inside, &out);
                let mut line = rope.pins.clone();
                line.push(bear);
                for w in line.windows(2) { if let Some((_, k)) = Bends::hit(&inside, w[0], w[1]) { deep_b = deep_b.max(k); } }
                most = most.max(rope.pins.len() - 1);
                if d > 8.9 { all.push((rope.used() + len(sub(bear, *rope.pins.last().unwrap()))) / len(sub(bear, hook))); }
                d += 1.0 / 60.0;
                n += 1;
            }
            took.push(t.elapsed().as_secs_f32() * 1e6 / n as f32);
            straight.push(deep);
            cut.push(deep_b);
            bends.push(most as f32);
            // Back up the same way: the bends must come off.
            for i in 0..540 { let d = 9.0 - i as f32 / 60.0; let side = 1.5 * (d * 1.3).sin(); let (px, pz) = (x + down[0] * d - down[1] * side, z + down[1] * d + down[0] * side); rope.update([px, g.at(px, pz).0 + 0.25, pz], &inside, &out); }
            kept.push((rope.pins.len() - 1) as f32);
        }
    }
    let q = |v: &mut Vec<f32>, a: f32| ground::quantile(v, a);
    let n = straight.len();
    println!("\nThe bear goes 9 m down {n} real steep faces on a rope from the top");
    println!("a straight rope: goes through more than 5 cm of rock on {:.0}% of the faces, middle {:.2} m deep, deepest tenth {:.2} m", 100.0 * straight.iter().filter(|d| **d > 0.05).count() as f32 / n as f32, q(&mut straight, 0.5), q(&mut straight, 0.9));
    println!("a rope with bends: more than 5 cm on {:.0}%, deepest tenth {:.2} m | bends: middle {:.0}, top tenth {:.0}, most {:.0} | longer than straight {:.0}% (middle)", 100.0 * cut.iter().filter(|d| **d > 0.05).count() as f32 / n as f32, q(&mut cut, 0.9), q(&mut bends, 0.5), q(&mut bends, 0.9), q(&mut bends, 1.0), 100.0 * (q(&mut all, 0.5) - 1.0));
    println!("bends left after the way back: on {:.0}% of the faces | {:.1} microseconds a step (with the checks of this test)", 100.0 * kept.iter().filter(|k| **k > 0.0).count() as f32 / n as f32, q(&mut took, 0.5));
}
/// A swing that hits the edge of a rock: speed and height at the bend.
fn edge() {
    println!("\nA 6 m swing from 60 degrees that bends around an edge 3 m under the hook");
    for hold in [Hold::Speed, Hold::Energy] {
        let a = 60f32.to_radians();
        let (mut p, mut v) = ([6.0 * a.sin(), -6.0 * a.cos(), 0.0], [0.0; 3]);
        // The rock is all of x < 0 over y = -3.
        let (mut most, mut top, mut back) = (0.0f32, f32::MIN, f32::MIN);
        for i in 0..1200 {
            // The straight line from the hook to the bear passes the edge at x = 0.
            let bent = p[0] < 0.0 && p[1] < -3.0 || p[0] < 0.0;
            let (pin, long) = if bent { ([0.0, -3.0, 0.0], 3.0) } else { ([0.0; 3], 6.0) };
            let was = len(v);
            step(&mut p, &mut v, pin, long, hold, DT);
            most = most.max(len(v) - was);
            if i < 200 && p[0] < 0.0 { top = top.max(p[1] + 6.0); }
            if i > 900 && p[0] > 0.0 { back = back.max(p[1] + 6.0); }
        }
        println!("{}: height past the edge {:.2} m of 3.00, back on the first side after 15 s {:.2} m, most new speed in one step {:.2} m/s", if hold == Hold::Speed { "speed cut" } else { "height sets the speed" }, top, back, most);
    }
    println!("\nReeling in 6 m to 3 m at 1 m/s while it swings from 30 degrees");
    for hold in [Hold::Place, Hold::Speed] {
        let a = 30f32.to_radians();
        let (mut p, mut v) = ([6.0 * a.sin(), -6.0 * a.cos(), 0.0], [0.0; 3]);
        let mut long = 6.0;
        let mut top = 0.0f32;
        for i in 0..900 { long = (long - DT).max(3.0); step(&mut p, &mut v, [0.0; 3], long, hold, DT); if i > 300 { top = top.max(p[0].atan2(-p[1]).to_degrees().abs()); } }
        println!("{}: widest angle after it {top:.0} degrees (theory: 30 x (6/3)^0.75 = 50)", if hold == Hold::Place { "speed from the place" } else { "speed cut" });
    }
}
fn main() { ropes(); edge(); air(); faces(); }
