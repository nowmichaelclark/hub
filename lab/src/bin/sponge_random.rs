//! E12, method C: a sponge from a random field that surely joins its doors.
//!
//!     cargo run --release --bin sponge_random -- lab/results/e12-sponge-ways.txt [picture folder]
//!
//! Reads the real sponge rooms and their doors from the results of
//! `sponge_ways`. For six seeds each, it finds the most rock that the room
//! can hold while a ball of 1 m still gets from every door to every other:
//! for the pattern of the game (a gyroid or Schwarz P) and for smooth noise.

use bf_worldgen::caves::forms::Sponge;
use lab::ms;
use lab::space::{Grid, Join};

/// Smooth noise in three dimensions: gradients on a grid of 1.
fn noise3(p: [f32; 3], seed: u64) -> f32 {
    let i = p.map(|v| v.floor());
    let f: [f32; 3] = std::array::from_fn(|a| p[a] - i[a]);
    let w = f.map(|t| t * t * t * (t * (t * 6.0 - 15.0) + 10.0));
    let mut sum = 0.0;
    for k in 0..8u32 {
        let o = [k & 1, k >> 1 & 1, k >> 2 & 1];
        let c: [i64; 3] = std::array::from_fn(|a| i[a] as i64 + i64::from(o[a]));
        let h = lab::mix(seed ^ (c[0] as u64).wrapping_mul(0x9E37_79B1) ^ (c[1] as u64).wrapping_mul(0x85EB_CA77_0001) ^ (c[2] as u64).wrapping_mul(0xC2B2_AE3D_0000_0003));
        // The twelve edges of a cube.
        let d: [f32; 3] = std::array::from_fn(|a| f[a] - o[a] as f32);
        let (u, v) = match h % 3 { 0 => (d[0], d[1]), 1 => (d[1], d[2]), _ => (d[2], d[0]) };
        let g = (if h & 64 == 0 { u } else { -u }) + if h & 128 == 0 { v } else { -v };
        let weight: f32 = (0..3).map(|a| if o[a] == 1 { w[a] } else { 1.0 - w[a] }).product();
        sum += g * weight;
    }
    sum
}

struct Room {
    rx: f32,
    hy: f32,
    floor: f32,
    cell: f32,
    mix: f32,
    level: f32,
    doors: Vec<([f32; 3], f32)>,
}

/// The part of the room that is rock when every door is only just joined, the
/// part that is rock today, and the picture of the level cut.
fn most_rock(room: &Room, g: &Grid, value: &[f32], slope: f32, today: Option<f32>) -> Option<(f64, f32)> {
    // The room: cells that are air without a sponge.
    let inside: Vec<bool> = (0..g.cells())
        .map(|i| {
            let p = g.at(i);
            (p[0].hypot(p[2]) / room.rx).hypot(p[1] / room.hy) < 1.0 && p[1] > room.floor
        })
        .collect();
    // At each door the nearest cell of the room, and the space of the door
    // is always free.
    let marks: Vec<usize> = room
        .doors
        .iter()
        .filter_map(|(q, _)| {
            (0..g.cells()).filter(|i| inside[*i]).min_by(|a, b| {
                let d = |i: usize| { let p = g.at(i); (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f32>() };
                d(*a).total_cmp(&d(*b))
            })
        })
        .collect();
    let level = |i: usize| {
        let p = g.at(i);
        let free = room.doors.iter().zip(&marks).any(|((_, r), m)| {
            let q = g.at(*m);
            (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f32>() < (r + 2.0) * (r + 2.0)
        });
        // The ball needs 1 m more on each side.
        if free { f32::MIN } else { value[i] + slope }
    };
    let mut order: Vec<(f32, u32)> = (0..g.cells()).filter(|i| inside[*i]).map(|i| (level(i), i as u32)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut join = Join::new(g.cells());
    let mut on = vec![false; g.cells()];
    let stride = [1, g.n[0], g.n[0] * g.n[1]];
    let mut need = today;
    for (v, i) in &order {
        if today.is_some() {
            break;
        }
        let i = *i as usize;
        on[i] = true;
        let c = g.cell(i);
        for a in 0..3 {
            for (ok, o) in [(c[a] > 0, i.wrapping_sub(stride[a])), (c[a] + 1 < g.n[a], i + stride[a])] {
                if ok && on[o] {
                    join.join(i, o);
                }
            }
        }
        let first = join.root(marks[0]);
        if marks.iter().all(|m| on[*m]) && marks.iter().all(|m| join.root(*m) == first) {
            need = Some(*v);
            break;
        }
    }
    let need = need?;
    let cells = order.len();
    let rock = order.iter().filter(|(_, i)| value[*i as usize] > need && level(*i as usize) > f32::MIN).count();
    Some((rock as f64 / cells as f64, need))
}

fn main() {
    let file = std::env::args().nth(1).expect("the results of sponge_ways");
    let text = std::fs::read_to_string(file).expect("a file");
    let mut all: [Vec<f64>; 4] = Default::default();
    let (mut t_game, mut t_noise, mut t_level, mut joined, mut tries) = (0.0, 0.0, 0.0, 0, 0);
    for (k, line) in text.lines().filter(|l| l.starts_with("room ")).enumerate() {
        let v: Vec<f32> = line.split_whitespace().skip(1).map(|w| w.parse().expect("a number")).collect();
        let room = Room {
            rx: v[1], hy: v[2], floor: v[3], cell: v[4], level: v[5], mix: v[6],
            doors: v[8..].chunks_exact(4).map(|d| ([d[0], d[1], d[2]], d[3])).collect(),
        };
        let step = 1.5;
        let g = Grid {
            n: [(2.0 * room.rx / step) as usize + 2, ((room.hy - room.floor) / step) as usize + 2, (2.0 * room.rx / step) as usize + 2],
            origin: [-room.rx, room.floor, -room.rx],
            step,
        };
        for turn in 0..6u32 {
            let mut rng = lab::Rng(u64::from(v[0] as u32) << 32 | u64::from(turn) << 8 | 77);
            let s = Sponge {
                at: [0.0; 3], rx: 1e4, hy: 1e4, cell_m: room.cell, level: 0.0, mix: room.mix, noise: false,
                shift: std::array::from_fn(|_| rng.unit() as f32 * 40.0), lanes: Vec::new(), seed: v[0] as u32 ^ turn,
            };
            // The pattern of the game as a value that grows into the rock.
            let (t, game) = ms(|| (0..g.cells()).map(|i| -s.dist(g.at(i))).collect::<Vec<f32>>());
            t_game += t;
            // Noise with rooms about as far apart as the pattern has them.
            let size = room.cell * 0.55;
            let seed = lab::mix(u64::from(v[0] as u32) << 8 | u64::from(turn));
            let (t, noise) = ms(|| (0..g.cells()).map(|i| noise3(g.at(i).map(|p| p / size + 100.0), seed)).collect::<Vec<f32>>());
            t_noise += t;
            // Today's level, the most rock of the pattern, and of the noise.
            // How much each value changes in 1 m, where it is steep.
            let steep = |v: &[f32]| {
                let mut d: Vec<f64> = (0..v.len() - 1).step_by(7).map(|i| f64::from((v[i + 1] - v[i]).abs() / g.step)).collect();
                d.sort_by(f64::total_cmp);
                lab::quantile(&d, 0.9) as f32
            };
            let k_now = std::f32::consts::TAU / room.cell;
            let now = most_rock(&room, &g, &game, 0.0, Some(room.level / (1.9 * k_now)));
            let most = most_rock(&room, &g, &game, steep(&game), None);
            let (t, rand) = ms(|| most_rock(&room, &g, &noise, steep(&noise), None));
            t_level += t;
            tries += 1;
            joined += rand.is_some() as usize;
            if let (Some(a), Some(b), Some(c)) = (now, most, rand) {
                all[0].push(a.0);
                all[1].push(b.0);
                all[2].push(c.0);
                if turn == 0 {
                    println!("room {} of {:.0} x {:.0} m, {} doors, mix {:.2}: rock today {:.0} %, most of the pattern {:.0} %, most of the noise {:.0} %", v[0], room.rx * 2.0, room.hy - room.floor, room.doors.len(), room.mix, a.0 * 100.0, b.0 * 100.0, c.0 * 100.0);
                }
                if let (Some(dir), 0, true) = (std::env::args().nth(2), turn, k < 4) {
                    for (name, v, l) in [("today", &game, a.1), ("pattern", &game, b.1), ("noise", &noise, c.1)] {
                        // A cut 2 m over the floor.
                        let y = (2.0 / step) as usize;
                        let cut: Vec<f32> = (0..g.n[0] * g.n[2])
                            .map(|i| {
                                let c = [i % g.n[0], y, i / g.n[0]];
                                let p = g.at(g.index(c));
                                if (p[0].hypot(p[2]) / room.rx).hypot(p[1] / room.hy) >= 1.0 { 0.45 } else if v[g.index(c)] > l { 0.3 } else { 1.0 }
                            })
                            .collect();
                        lab::gray(&format!("{dir}/sponge-{k}-{name}.png"), g.n[0], &cut, 0.0, 1.0);
                    }
                }
            }
        }
    }
    for (v, name) in all.iter_mut().zip(["today's level", "most rock, the game's pattern", "most rock, noise"]) {
        v.sort_by(f64::total_cmp);
        if !v.is_empty() {
            println!("# {name}: least {:.0} %, half {:.0} %, most {:.0} %", v[0] * 100.0, lab::quantile(v, 0.5) * 100.0, v[v.len() - 1] * 100.0);
        }
    }
    println!("# noise: all doors joined in {joined} of {tries}; time for the values {:.2} of the pattern's, with the search for the level {:.2}", t_noise / t_game, (t_noise + t_level) / t_game);
}
