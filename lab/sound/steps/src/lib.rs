//! S12: the sound of a step, made by code. A paw of felt lands (a thud), and
//! the grains of the ground jump and fall for a moment (Cook's model of
//! particles: each grain that lands is a small damped tone, and their energy
//! runs down). Six grounds are six sets of numbers. Nothing is allocated, and
//! only + - * / and sqrt are used, so every machine makes the same bits.
//!
//! The numbers of the grounds are guesses from what the ground is made of.
//! Nobody has heard them yet.

pub const RATE: f32 = 48_000.0;
/// Samples made at once; the tones and the energy change once a block.
pub const BLOCK: usize = 32;
/// How many grains can ring at once.
pub const VOICES: usize = 16;
const LANES: usize = 4;

/// What the ground is made of, as numbers.
#[derive(Clone, Copy, Debug)]
pub struct Ground {
    pub name: &'static str,
    /// The thud of the paw: its tone in Hz, how long it lasts in s, its level.
    pub thud: [f32; 3],
    /// Grains that land in a second at full energy.
    pub rate: f32,
    /// The lowest and the highest tone of a grain, in Hz.
    pub tone: [f32; 2],
    /// How many turns a grain rings.
    pub ring: f32,
    /// How long the grains keep moving, in s, and their level.
    pub time: f32,
    pub level: f32,
    /// How unlike the grains are: 0 all alike, 1 a few are far louder.
    pub uneven: f32,
    /// How fast a tone rises, in parts of itself a second (bubbles).
    pub rise: f32,
    /// The hiss of what is too fine to hear grain by grain: its level, and how
    /// bright it is, 0 to 1.
    pub hiss: [f32; 2],
    /// How long after the paw the grains begin, in s.
    pub late: f32,
}

#[rustfmt::skip]
pub const GROUNDS: [Ground; 6] = [
    Ground { name: "rock",    thud: [165.0, 0.035, 0.45], rate: 45.0,   tone: [1800.0, 5200.0], ring: 5.0,  time: 0.030, level: 0.10, uneven: 0.8, rise: 0.0, hiss: [0.030, 0.35], late: 0.000 },
    Ground { name: "sand",    thud: [ 85.0, 0.045, 0.26], rate: 2600.0, tone: [2600.0, 9000.0], ring: 1.5,  time: 0.070, level: 0.055, uneven: 0.2, rise: 0.0, hiss: [0.115, 0.85], late: 0.004 },
    Ground { name: "gravel",  thud: [120.0, 0.040, 0.30], rate: 240.0,  tone: [ 900.0, 3800.0], ring: 6.0,  time: 0.085, level: 0.14, uneven: 0.7, rise: 0.0, hiss: [0.020, 0.60], late: 0.000 },
    Ground { name: "salt",    thud: [140.0, 0.030, 0.30], rate: 420.0,  tone: [3200.0, 8500.0], ring: 11.0, time: 0.040, level: 0.15, uneven: 0.9, rise: 0.0, hiss: [0.030, 0.95], late: 0.006 },
    Ground { name: "snow",    thud: [ 70.0, 0.060, 0.28], rate: 600.0,  tone: [ 350.0, 1500.0], ring: 2.0,  time: 0.095, level: 0.100, uneven: 0.3, rise: 0.0, hiss: [0.050, 0.18], late: 0.010 },
    Ground { name: "water",   thud: [ 95.0, 0.045, 0.22], rate: 130.0,  tone: [ 420.0, 1900.0], ring: 14.0, time: 0.110, level: 0.13, uneven: 0.6, rise: 2.2, hiss: [0.085, 0.45], late: 0.018 },
];

/// A small stream of chance (SplitMix32).
#[derive(Clone, Copy)]
struct Chance(u32);
impl Chance {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9);
        let mut z = self.0;
        z = (z ^ (z >> 16)).wrapping_mul(0x21F0_AAAD);
        z = (z ^ (z >> 15)).wrapping_mul(0x735A_2D97);
        z ^ (z >> 15)
    }
    /// 0 up to 1.
    fn part(&mut self) -> f32 {
        (self.next() >> 8) as f32 * (1.0 / 16_777_216.0)
    }
    /// -1 to 1.
    fn side(&mut self) -> f32 {
        self.part() * 2.0 - 1.0
    }
}

/// 2 to the power of `x`, for x from -20 to 20.
fn two_to(x: f32) -> f32 {
    let whole = if x < 0.0 { x as i32 - 1 } else { x as i32 };
    let t = x - whole as f32;
    let p = 1.0 + t * (0.693_147_2 + t * (0.240_226_5 + t * (0.055_504_1 + t * (0.009_618_1 + t * 0.001_333_4))));
    p * f32::from_bits(((whole + 127) as u32) << 23)
}
/// e to the power of `x`.
fn exp(x: f32) -> f32 {
    two_to(x * 1.442_695)
}
/// The cosine of `x`, from 0 to pi.
fn cos(x: f32) -> f32 {
    let y = x - 1.570_796_4;
    let s = y * y;
    -y * (1.0 + s * (-0.166_666_67 + s * (0.008_333_33 + s * (-0.000_198_41 + s * 0.000_002_75))))
}

/// One step that sounds.
pub struct Step {
    ground: Ground,
    chance: Chance,
    /// How loud, and how long against the numbers of the ground.
    gain: f32,
    long: f32,
    time: f32,
    /// The thud: a damped tone, with a soft start.
    thud: [f32; 2],
    thud_turn: [f32; 2],
    thud_on: f32,
    /// The grains: each a damped tone, as two parts that turn, all at once.
    x: [f32; VOICES],
    y: [f32; VOICES],
    hz: [f32; VOICES],
    fall: [f32; VOICES],
    next: usize,
    /// The hiss, through two soft filters.
    low: [f32; 2],
    hiss_part: f32,
}

impl Step {
    /// A step on `ground` (a place in `GROUNDS`) at `speed` m/s with `weight`
    /// (1 for the bear). `seed` makes each step another one.
    #[must_use]
    pub fn new(ground: usize, speed: f32, weight: f32, seed: u32) -> Step {
        let mut g = GROUNDS[ground % GROUNDS.len()];
        let mut chance = Chance(seed ^ 0x5354_4550);
        // No two steps land alike: a little more or less of each number.
        let mut vary = |x: f32, by: f32| x * (1.0 + by * (2.0 * chance.part() - 1.0));
        g.thud = [vary(g.thud[0], 0.10), vary(g.thud[1], 0.15), vary(g.thud[2], 0.20)];
        g.rate = vary(g.rate, 0.30);
        let tone = vary(1.0, 0.12);
        g.tone = [g.tone[0] * tone, g.tone[1] * tone];
        g.time = vary(g.time, 0.20);
        g.level = vary(g.level, 0.20);
        g.hiss[0] = vary(g.hiss[0], 0.25);
        // Loudness by the root of the speed: a run is about 5 dB louder.
        let speed = speed.clamp(0.2, 8.0) / 1.4;
        let gain = speed.sqrt() * weight.clamp(0.1, 4.0).sqrt();
        // A slow paw rolls on, a fast one slaps.
        let long = 1.0 / (0.6 + 0.4 * speed.sqrt());
        let heavy = weight.clamp(0.1, 4.0).sqrt().sqrt();
        let w = core::f32::consts::TAU * g.thud[0] / (heavy * RATE);
        let k = exp(-1.0 / (g.thud[1] * long * RATE));
        let c = cos(w);
        Step {
            ground: g,
            chance,
            gain,
            long,
            time: 0.0,
            thud: [0.0, 1.0],
            thud_turn: [k * c, k * (1.0 - c * c).max(0.0).sqrt()],
            thud_on: 0.0,
            x: [0.0; VOICES],
            y: [0.0; VOICES],
            hz: [1000.0; VOICES],
            fall: [0.0; VOICES],
            next: 0,
            low: [0.0; 2],
            hiss_part: 0.0,
        }
    }

    /// Adds the next block to `out`. False when the step is over.
    pub fn add(&mut self, out: &mut [f32; BLOCK]) -> bool {
        let g = self.ground;
        let dt = BLOCK as f32 / RATE;
        let life = g.time * self.long;
        // The energy of the grains: up in 3 ms while the paw presses, then down.
        let t = self.time - g.late;
        let energy = if t < 0.0 { 0.0 } else { (t / 0.003).min(1.0) * exp(-t / life) };
        let end = g.late + 4.0 * life.max(g.thud[1] * self.long);
        // The last quarter fades, so the end is no click.
        let fade = |t: f32| ((end - t) / (0.25 * end)).clamp(0.0, 1.0);
        let (from, to) = (fade(self.time), fade(self.time + dt));
        for v in 0..VOICES {
            // A tone that nobody hears is off: numbers near 0 are very slow.
            if self.x[v].abs() + self.y[v].abs() < 1e-4 {
                self.x[v] = 0.0;
                self.y[v] = 0.0;
            }
        }
        // New grains: as many as chance gives, at any sample of the block.
        let mut start = [0.0f32; BLOCK];
        let many = g.rate * dt * energy;
        let (mut left, mut grains) = (many, false);
        while left > 0.0 {
            if self.chance.part() < left {
                grains = true;
                let size = self.chance.part();
                let size = 1.0 - g.uneven + g.uneven * 3.0 * size * size * size * size;
                let hit = g.level * energy * size;
                // The first place that is quiet, or else the next one.
                let v = (0..VOICES).find(|&v| self.x[v] == 0.0 && self.y[v] == 0.0).unwrap_or(self.next);
                self.next = (v + 1) % VOICES;
                let place = self.chance.part();
                self.hz[v] = g.tone[0] * two_to(place * log2(g.tone[1] / g.tone[0]));
                self.fall[v] = self.hz[v] / g.ring;
                // It starts at a crossing of zero, so it does not click.
                self.y[v] += if self.chance.next() & 1 == 0 { hit } else { -hit };
                start[self.chance.next() as usize % BLOCK] += hit * 0.15;
            }
            left -= 1.0;
        }
        // Each tone's turn in a sample.
        let mut used = 0;
        let (mut a, mut b) = ([0.0f32; VOICES], [0.0f32; VOICES]);
        for v in 0..VOICES {
            if self.x[v] == 0.0 && self.y[v] == 0.0 {
                continue;
            }
            used = v / LANES + 1;
            self.hz[v] *= 1.0 + g.rise * dt;
            let w = core::f32::consts::TAU * self.hz[v].min(0.4 * RATE) / RATE;
            let k = exp(-self.fall[v] / RATE);
            let c = cos(w);
            a[v] = k * c;
            b[v] = k * (1.0 - c * c).max(0.0).sqrt();
        }
        for z in [&mut self.low, &mut self.thud] {
            if z[0].abs() + z[1].abs() < 3e-5 {
                *z = [0.0; 2];
            }
        }
        // The tones, four at a time.
        let mut tones = [0.0f32; BLOCK];
        for f in (0..used * LANES).step_by(LANES) {
            let get = |s: &[f32; VOICES]| -> [f32; LANES] { core::array::from_fn(|l| s[f + l]) };
            let (mut x, mut y, a, b) = (get(&self.x), get(&self.y), get(&a), get(&b));
            for o in &mut tones {
                let was = x;
                for l in 0..LANES {
                    x[l] = was[l] * a[l] + y[l] * b[l];
                    y[l] = y[l] * a[l] - was[l] * b[l];
                }
                *o += (x[0] + x[1]) + (x[2] + x[3]);
            }
            self.x[f..f + LANES].copy_from_slice(&x);
            self.y[f..f + LANES].copy_from_slice(&y);
        }
        // The hiss, through two soft filters.
        let hiss_to = g.hiss[0] * energy;
        let hiss_step = (hiss_to - self.hiss_part) / BLOCK as f32;
        if grains || hiss_to > 1e-4 || self.low != [0.0; 2] {
            let bright = 0.02 + 0.9 * g.hiss[1] * g.hiss[1];
            let (mut part, [mut p, mut q], mut chance) = (self.hiss_part, self.low, self.chance);
            for (o, start) in tones.iter_mut().zip(start) {
                part += hiss_step;
                let white = chance.side() * part + start;
                p += (white - p) * bright;
                q += (p - q) * bright;
                *o += q;
            }
            (self.hiss_part, self.low, self.chance) = (part, [p, q], chance);
        }
        // The thud.
        if self.thud != [0.0; 2] {
            let ([mut p, mut q], [c, s], mut on) = (self.thud, self.thud_turn, self.thud_on);
            for o in &mut tones {
                (p, q) = (p * c + q * s, q * c - p * s);
                on += (1.0 - on) * 0.012;
                *o += p * on * g.thud[2];
            }
            (self.thud, self.thud_on) = ([p, q], on);
        }
        let step = (to - from) * self.gain / BLOCK as f32;
        for (n, (o, x)) in out.iter_mut().zip(tones).enumerate() {
            *o += x * (from * self.gain + step * n as f32);
        }
        self.time += dt;
        self.time < end
    }
}

/// The logarithm of `x` to the base 2, from 1 to 32.
fn log2(x: f32) -> f32 {
    let bits = x.to_bits();
    let whole = (bits >> 23) as i32 - 127;
    let m = f32::from_bits((bits & 0x007F_FFFF) | 0x3F80_0000);
    let s = (m - 1.0) / (m + 1.0);
    let q = s * s;
    whole as f32 + 2.885_39 * s * (1.0 + q * (0.333_333_3 + q * (0.2 + q * 0.142_857)))
}

/// A hash of the bits of a step (FNV-1a), for the comparison of machines.
#[unsafe(no_mangle)]
pub extern "C" fn step_bits(ground: u32, speed: f32, weight: f32, seed: u32) -> u32 {
    let mut s = Step::new(ground as usize, speed, weight, seed);
    let mut h = 0x811C_9DC5u32;
    loop {
        let mut out = [0.0f32; BLOCK];
        let on = s.add(&mut out);
        for x in out {
            for b in x.to_bits().to_le_bytes() {
                h = (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
            }
        }
        if !on {
            return h;
        }
    }
}
