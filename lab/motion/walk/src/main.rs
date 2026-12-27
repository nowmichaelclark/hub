//! M4: does the land matter to how the bear moves? See `lab/questions.md`.
//! `cargo run --release`, after `lab/motion/ground` for the seeds 1 to 24.
mod ground;
mod rules;
mod steep;
use ground::{quantile, Ground, Rng};
use rules::{Body, Numbers, Rule, DT};

const LONG: f32 = 60.0;
const WALKS: usize = 60;
/// How far to the side the middle of a curved way goes, in metres.
const BENDS: [f32; 9] = [0.0, 4.0, -4.0, 8.0, -8.0, 14.0, -14.0, 20.0, -20.0];

#[derive(Clone, Copy)]
struct Way { a: (f32, f32), d: (f32, f32), bend: f32 }
impl Way {
    fn at(&self, t: f32) -> (f32, f32) {
        let side = self.bend * (std::f32::consts::PI * t.clamp(0.0, 1.0)).sin();
        (self.a.0 + self.d.0 * LONG * t - self.d.1 * side, self.a.1 + self.d.1 * LONG * t + self.d.0 * side)
    }
    /// The bear can go there: no water, nothing over 45 degrees.
    fn open(&self, g: &Ground) -> bool {
        (0..=240).all(|i| { let p = self.at(i as f32 / 240.0); let s = g.at(p.0, p.1); !g.wet(p.0, p.1) && s.1 * s.1 + s.2 * s.2 < 1.0 })
    }
}
#[derive(Clone, Copy, Default)]
struct Trip { time: f32, fast: f32, tucked: f32, air: f32, hit: f32, top: f32 }

/// Goes along a way with the stick full ahead. `skill`: the player tucks when
/// the way ahead goes down enough, 0.2 s late.
fn go(g: &Ground, way: Way, rule: Rule, skill: bool) -> Option<Trip> {
    let mut b = Body::new(g, way.a.0, way.a.1, way.d.0.atan2(way.d.1));
    let mut t = 0.0f32;
    let mut out = Trip::default();
    let (mut want, mut late) = (false, 0);
    for step in 0..60 * 120 {
        // The nearest place on the way, then a point 2.5 m ahead of it.
        while t < 1.0 { let (p, q) = (way.at(t), way.at(t + 0.004)); if (q.0 - b.x).hypot(q.1 - b.z) < (p.0 - b.x).hypot(p.1 - b.z) { t += 0.004 } else { break } }
        let goal = way.at(1.0);
        if (goal.0 - b.x).hypot(goal.1 - b.z) < 1.0 || t >= 1.0 {
            let n = step.max(1) as f32;
            return Some(Trip { time: n * DT, fast: out.fast / n, tucked: out.tucked / n, air: out.air / n, hit: b.hit, top: out.top });
        }
        let p = way.at((t + 2.5 / LONG).min(1.0));
        let (dx, dz) = (p.0 - b.x, p.1 - b.z);
        let l = dx.hypot(dz).max(1e-4);
        let wish = (dx / l, dz / l);
        if skill {
            // What a player sees: the ground from here to 1.5 m ahead.
            let rise = (g.at(b.x + wish.0 * 1.5, b.z + wish.1 * 1.5).0 - b.y) / 1.5;
            let now = rise < if want { -0.16 } else { -0.24 } || (want && b.speed() > 3.6 && rise < 0.2);
            if now != want { late += 1; if late > 12 { want = now; late = 0; } } else { late = 0; }
        }
        let was = (b.x, b.y, b.z);
        b.step(g, rule, wish, want);
        let v = ((b.x - was.0).powi(2) + (b.y - was.1).powi(2) + (b.z - was.2).powi(2)).sqrt() / DT;
        out.top = out.top.max(v);
        if v > 8.0 { out.fast += 1.0 }
        if b.tuck { out.tucked += 1.0 }
        if b.air { out.air += 1.0 }
    }
    None
}

/// Time to 90% of full speed, to a stop, and from full speed to 90% the other way.
fn flat(rule: Rule) -> [f32; 3] {
    let g = Ground::plane(0.0);
    let mut out = [0.0; 3];
    let mut b = Body::new(&g, 0.0, 0.0, std::f32::consts::FRAC_PI_2);
    let mut full = b;
    for _ in 0..600 { full.step(&g, rule, (1.0, 0.0), false); }
    let top = full.v[0];
    while b.v[0] < 0.9 * top { b.step(&g, rule, (1.0, 0.0), false); out[0] += DT; }
    let mut c = full;
    while c.v[0].abs() > 0.05 * top { c.step(&g, rule, (0.0, 0.0), false); out[1] += DT; }
    while full.v[0] > -0.9 * top { full.step(&g, rule, (-1.0, 0.0), false); out[2] += DT; }
    out
}

fn main() {
    let new = Rule::Slope(Numbers::default());
    let rules = [("today", Rule::Today, false), ("Super Mario 64", Rule::Mario, false), ("Overgrowth", Rule::Overgrowth, false), ("Source", Rule::Source, false), ("new, only runs", new, false), ("new, tucks", new, true)];
    println!("flat ground: seconds to 90% of full speed | to a stop | to 90% the other way");
    for (name, r, skill) in rules { if !skill { let f = flat(r); println!("  {name:16} {:.2} | {:.2} | {:.2}", f[0], f[1], f[2]); } }
    println!("speed on an even slope, m/s along the ground: up 30, 20, 10 degrees, flat, down 10, 20, 30");
    for (name, r, skill) in rules {
        print!("  {name:16}");
        for deg in [30.0f32, 20.0, 10.0, 0.0, -10.0, -20.0, -30.0] {
            let g = Ground::plane(deg);
            let mut b = Body::new(&g, 0.0, 0.0, std::f32::consts::FRAC_PI_2);
            for _ in 0..600 { b.step(&g, r, (1.0, 0.0), skill && deg < -9.0); }
            let from = b;
            for _ in 0..60 { b.step(&g, r, (1.0, 0.0), skill && deg < -9.0); }
            print!(" {:6.2}", (b.x - from.x) / deg.to_radians().cos());
        }
        println!();
    }
    // The walks.
    let mut walks = Vec::new();
    let mut tried = 0;
    let grounds: Vec<(u32, Ground)> = (1..=24).map(|s| (s, Ground::load(s))).collect();
    for (seed, g) in &grounds {
        let mut r = Rng(u64::from(*seed) * 7919);
        let mut got = 0;
        for _ in 0..WALKS * 40 {
            if got == WALKS { break; }
            tried += 1;
            let a = (100.0 + r.unit() * 824.0, 100.0 + r.unit() * 824.0);
            let e = r.unit() * std::f32::consts::TAU;
            let way = Way { a, d: (e.cos(), e.sin()), bend: 0.0 };
            if way.open(g) { walks.push((*seed, way)); got += 1; }
        }
    }
    println!("{} walks of {LONG} m in 24 zones ({tried} tried)", walks.len());
    let find = |seed: u32| &grounds[seed as usize - 1].1;
    let all: Vec<Vec<Vec<Option<Trip>>>> = rules.iter().map(|&(_, r, skill)| std::thread::scope(|s| {
        let parts: Vec<_> = walks.chunks(walks.len().div_ceil(4)).map(|c| { let find = &find; s.spawn(move || c.iter().map(|&(seed, w)| BENDS.iter().map(|&bend| { let w = Way { bend, ..w }; if bend != 0.0 && !w.open(find(seed)) { None } else { go(find(seed), w, r, skill) } }).collect::<Vec<_>>()).collect::<Vec<_>>()) }).collect();
        parts.into_iter().flat_map(|p| p.join().unwrap()).collect()
    })).collect();
    println!("rule | arrive | time, middle (s) | spread of the time (sd / mean) | slowest tenth / fastest tenth | a curved way is faster by 10%+ | gain of the best way, middle | in a tuck | in the air | over 8 m/s | top speed, 99% | landings over 8 m/s");
    for (k, (name, ..)) in rules.iter().enumerate() {
        let straight: Vec<Trip> = all[k].iter().filter_map(|w| w[0]).collect();
        let mut t: Vec<f32> = straight.iter().map(|t| t.time).collect();
        let mean = t.iter().sum::<f32>() / t.len() as f32;
        let sd = (t.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / t.len() as f32).sqrt();
        let mut gain: Vec<f32> = all[k].iter().filter_map(|w| { let a = w[0]?.time; let b = w.iter().flatten().map(|t| t.time).fold(a, f32::min); Some((a - b) / a) }).collect();
        let much = gain.iter().filter(|&&g| g >= 0.1).count() as f32 / gain.len() as f32;
        let steps: f32 = straight.iter().map(|t| t.time).sum();
        let share = |f: fn(&Trip) -> f32| 100.0 * straight.iter().map(|t| f(t) * t.time).sum::<f32>() / steps;
        let mut top: Vec<f32> = straight.iter().map(|t| t.top).collect();
        println!("  {name:16} {:5.1}% | {:5.1} | {:.3} | {:.2} | {:4.1}% | {:4.1}% | {:4.1}% | {:4.1}% | {:.2}% | {:.1} | {}", 100.0 * straight.len() as f32 / all[k].len() as f32, quantile(&mut t, 0.5), sd / mean, quantile(&mut t, 0.9) / quantile(&mut t, 0.1), 100.0 * much, 100.0 * quantile(&mut gain, 0.5), share(|t| t.tucked), share(|t| t.air), share(|t| t.fast), quantile(&mut top, 0.99), straight.iter().filter(|t| t.hit > 8.0).count());
    }
    // The same walk by a player who only runs and one who tucks.
    let mut skill: Vec<f32> = all[4].iter().zip(&all[5]).filter_map(|(a, b)| Some(1.0 - b[0]?.time / a[0]?.time)).collect();
    println!("the tuck saves: middle {:.1}%, a quarter of the walks {:.1}% or more, worst {:.1}%", 100.0 * quantile(&mut skill, 0.5), 100.0 * quantile(&mut skill, 0.75), 100.0 * quantile(&mut skill, 0.0));
    // The walks that go down or up, or over hills.
    for (what, pick) in [("down 6 m or more", 0), ("up 6 m or more", 1), ("level ends, hills between", 2)] {
        print!("{what}:");
        for (k, (name, ..)) in rules.iter().enumerate() {
            let mut n = 0;
            let mut sum = 0.0;
            for ((seed, w), r) in walks.iter().zip(&all[k]) {
                let g = find(*seed);
                let h = |t: f32| { let p = w.at(t); g.at(p.0, p.1).0 };
                let d = h(1.0) - h(0.0);
                let bumps: f32 = (0..60).map(|i| (h((i + 1) as f32 / 60.0) - h(i as f32 / 60.0)).abs()).sum();
                let ok = match pick { 0 => d < -6.0, 1 => d > 6.0, _ => d.abs() < 3.0 && bumps > 12.0 };
                if let (true, Some(t)) = (ok, r[0]) { n += 1; sum += t.time; }
            }
            print!(" {name} {:.1} s ({n});", sum / n as f32);
        }
        println!();
    }
    steep::run(&grounds);
}
