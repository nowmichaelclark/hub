//! M4, the steep land: lines over any ground that is dry.
use crate::ground::{quantile, Ground, Rng};
use crate::rules::{Body, Numbers, Rule, DT};

const G: f32 = 14.0;
/// The steepest ground to walk on, and where a climb stops (`bear.rs`).
const WALK: f32 = 50.0;
const STOP: f32 = 45.0;
/// The mean time on the ground after a tumble in Mikey's playtest of 2026-11-14.
const TUMBLE_S: f32 = 3.1;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum How { Today, New, NewTuck }
#[derive(Default, Clone, Copy)]
pub struct Trip { pub time: f32, pub tumbles: u32, pub climb: f32, pub slide: f32 }

fn angle(s: (f32, f32, f32)) -> f32 { s.1.hypot(s.2).atan().to_degrees() }

/// Gives the trip, or why it failed: 0 no stamina, 1 no end in 3 minutes.
pub fn go(g: &Ground, a: (f32, f32), d: (f32, f32), long: f32, how: How, k: Numbers) -> Result<Trip, u8> {
    let mut b = Body::new(g, a.0, a.1, 0.0);
    let mut out = Trip::default();
    let (mut stamina, mut climbing, mut falling, mut down) = (1.0f32, false, false, 0.0f32);
    let goal = (a.0 + d.0 * long, a.1 + d.1 * long);
    let mut n = 0u32;
    while n < 60 * 180 {
        n += 1;
        if down > 0.0 { down -= DT; continue; }
        let (dx, dz) = (goal.0 - b.x, goal.1 - b.z);
        let l = dx.hypot(dz);
        if l < 1.0 { out.time = n as f32 * DT; return Ok(out); }
        let w = (dx / l, dz / l);
        let s = g.at(b.x, b.z);
        let ahead = g.at(b.x + w.0 * 0.2, b.z + w.1 * 0.2);
        let up = ahead.1 * w.0 + ahead.2 * w.1;
        let steep = angle(ahead);
        // The climb: the same for all.
        if !falling && !b.air && up > 0.0 && steep > if climbing { STOP } else { WALK } {
            climbing = true;
            let part = ((steep - WALK) / (90.0 - WALK)).clamp(0.0, 1.0);
            stamina -= DT / 30.0 * (0.3 + 0.7 * part);
            if stamina <= 0.0 { return Err(0); }
            let v = 0.7 / (1.0 + up * up).sqrt() * DT;
            b.x += w.0 * v;
            b.z += w.1 * v;
            b.y = g.at(b.x, b.z).0;
            b.v = [0.0; 3];
            out.climb += DT;
            continue;
        }
        if climbing {
            // Over the edge onto the top (the mantle of the game, 0.2 s).
            climbing = false;
            b.x += w.0 * 0.25;
            b.z += w.1 * 0.25;
            b.y = g.at(b.x, b.z).0;
            n += 12;
            continue;
        }
        // On the ground the stamina is full again after 3 s.
        if !falling && !b.air && angle(s) <= WALK { stamina = (stamina + DT / 3.0).min(1.0); }
        if how == How::Today {
            // Off the floor: over an edge that is too steep to stand on.
            if falling || angle(s) > WALK {
                if !falling { falling = true; b.v[1] = 0.0; }
                let t = (w.0 * 3.2 - b.v[0], w.1 * 3.2 - b.v[2]);
                let m = t.0.hypot(t.1);
                let c = if m < 18.0 * 0.45 * DT { 1.0 } else { 18.0 * 0.45 * DT / m };
                b.v[0] += t.0 * c;
                b.v[2] += t.1 * c;
                b.v[1] = (b.v[1] - G * 1.4 * DT).max(-25.0);
                b.x += b.v[0] * DT;
                b.z += b.v[2] * DT;
                let to = g.at(b.x, b.z);
                b.y = (b.y + b.v[1] * DT).max(to.0);
                if b.y <= to.0 + 1e-3 && angle(to) <= WALK {
                    falling = false;
                    if -b.v[1] >= 8.0 { out.tumbles += 1; down = TUMBLE_S; b.v = [0.0; 3]; }
                    b.v[1] = 0.0;
                }
                continue;
            }
            b.step(g, Rule::Today, w, false);
        } else {
            let rise = (g.at(b.x + w.0 * 1.5, b.z + w.1 * 1.5).0 - b.y) / 1.5;
            let seat = angle(s) > WALK || (b.tuck && angle(s) > 30.0);
            let tuck = how == How::NewTuck && (rise < -0.24 || (b.tuck && b.speed() > 3.6 && rise < 0.2));
            if seat && b.speed() < 1.1 {
                // Sits down over the edge.
                let q = s.1.hypot(s.2).max(1e-4);
                b.v = [-s.1 / q * 1.2, 0.0, -s.2 / q * 1.2];
                b.v[1] = s.1 * b.v[0] + s.2 * b.v[2];
            }
            b.hit = 0.0;
            b.step(g, Rule::Slope(k), w, seat || tuck);
            if b.tuck { out.slide += DT; }
            // The paws hold the speed of a slide, as far as the ground has grip.
            let most = 7.0 + 8.0 * (0.7 - g.grip(b.x, b.z)).max(0.0);
            if b.tuck && !b.air && b.speed() > most { let c = (1.0 - 12.0 * DT / b.speed()).max(most / b.speed()); for v in &mut b.v { *v *= c; } }
            if b.hit >= 8.0 { out.tumbles += 1; down = TUMBLE_S; b.v = [0.0; 3]; b.air = false; b.tuck = false; b.y = g.at(b.x, b.z).0; }
        }
    }
    Err(1)
}

pub fn run(grounds: &[(u32, Ground)]) {
    const LONG: f32 = 60.0;
    let mut walks = Vec::new();
    for (seed, g) in grounds {
        let mut r = Rng(u64::from(*seed) * 104_729);
        let mut got = 0;
        for _ in 0..4000 {
            if got == 60 { break; }
            let a = (100.0 + r.unit() * 824.0, 100.0 + r.unit() * 824.0);
            let e = r.unit() * std::f32::consts::TAU;
            let d = (e.cos(), e.sin());
            let p = |i: usize| (a.0 + d.0 * i as f32 * 0.25, a.1 + d.1 * i as f32 * 0.25);
            if angle(g.at(a.0, a.1)) < 30.0 && (0..=240).all(|i| !g.wet(p(i).0, p(i).1)) { walks.push((g, a, d)); got += 1; }
        }
    }
    let k = Numbers::default();
    let hows = [How::Today, How::New, How::NewTuck];
    let all: Vec<Vec<Result<Trip, u8>>> = hows.iter().map(|&h| walks.iter().map(|&(g, a, d)| go(g, a, d, LONG, h, k)).collect()).collect();
    println!("steep land: {} dry lines of {LONG} m; {:.0}% of them meet ground over 50 degrees", walks.len(), 100.0 * walks.iter().filter(|(g, a, d)| (0..=240).any(|i| angle(g.at(a.0 + d.0 * i as f32 * 0.25, a.1 + d.1 * i as f32 * 0.25)) > 50.0)).count() as f32 / walks.len() as f32);
    // Only the lines that all three finish are compared.
    let both: Vec<usize> = (0..walks.len()).filter(|&i| all.iter().all(|a| a[i].is_ok())).collect();
    for (h, a) in hows.iter().zip(&all) {
        let fail = |c: u8| 100.0 * a.iter().filter(|r| r.is_err_and(|e| e == c)).count() as f32 / a.len() as f32;
        let ok: Vec<Trip> = both.iter().map(|&i| a[i].unwrap()).collect();
        let mut t: Vec<f32> = ok.iter().map(|t| t.time).collect();
        let sum: f32 = t.iter().sum();
        let tum: u32 = ok.iter().map(|t| t.tumbles).sum();
        println!("  {h:?}: out of stamina {:.1}%, never there {:.1}% | {} lines that all finish: mean {:.1} s, middle {:.1} s | tumbles a line {:.3}, lines with one {:.1}% | climbing {:.0}% and sliding {:.0}% of the time", fail(0), fail(1), ok.len(), sum / ok.len() as f32, quantile(&mut t, 0.5), tum as f32 / ok.len() as f32, 100.0 * ok.iter().filter(|t| t.tumbles > 0).count() as f32 / ok.len() as f32, 100.0 * ok.iter().map(|t| t.climb).sum::<f32>() / sum, 100.0 * ok.iter().map(|t| t.slide).sum::<f32>() / sum);
    }
    let drop = |i: usize| { let (g, a, d) = walks[i]; g.at(a.0 + d.0 * LONG, a.1 + d.1 * LONG).0 - g.at(a.0, a.1).0 };
    for (name, lo, hi) in [("down 10 m or more", -999.0, -10.0), ("within 10 m", -10.0, 10.0), ("up 10 m or more", 10.0, 999.0)] {
        let set: Vec<usize> = both.iter().copied().filter(|&i| drop(i) >= lo && drop(i) < hi).collect();
        print!("  {name} ({}):", set.len());
        for (h, a) in hows.iter().zip(&all) {
            let m = |f: fn(&Trip) -> f32| set.iter().map(|&i| f(&a[i].unwrap())).sum::<f32>() / set.len() as f32;
            print!(" {h:?} {:.1} s, {:.2} tumbles;", m(|t| t.time), m(|t| t.tumbles as f32));
        }
        println!();
    }
}
