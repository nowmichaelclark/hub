//! E36: what the loose rocks cost: the time to fill a chunk, the triangles in
//! sight with the pebbles, the draw calls, and the solid rocks near the bear.
//! `fill 301-340 [time]`. It runs on the game with and without the patches.
use lab_land::{land, list};
use bf_worldgen::scatter::{chunk_instances, exclusions, Class, Instance};
use std::time::Instant;

/// The ranges of `BfScatter` in the game.
const ROCK_M: f32 = 320.0;
const PEBBLE_M: f32 = 50.0;
/// A rock from this size on is solid when it is this near to the bear. The game
/// has 80 bodies for them.
const SOLID_FROM_M: f32 = 0.25;
const SOLID_M: f32 = 16.0;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    for seed in list(&a[0]) {
        let (z, r) = land(seed);
        let p = &r.scatter;
        let ex = exclusions(&z, &[], p);
        let fill = |class: Class, k: i32| -> Vec<Instance> {
            (0..4 * k * k)
                .flat_map(|c| chunk_instances(&z, p, &ex, class, c % (2 * k) - k, c / (2 * k) - k))
                .collect()
        };
        let time = |class: Class, k: i32| -> f32 {
            (0..5)
                .map(|_| {
                    let t = Instant::now();
                    std::hint::black_box(fill(class, k));
                    t.elapsed().as_secs_f32() * 1.0e3 / (4 * k * k) as f32
                })
                .fold(f32::MAX, f32::min)
        };
        let (chunk, small) = (p.chunk_m(Class::Rock), p.chunk_m(Class::Pebble));
        let (kr, kp) = ((600.0 / chunk).ceil() as i32, (600.0 / small).ceil() as i32);
        let (rock_ms, pebble_ms) = (time(Class::Rock, kr), time(Class::Pebble, kp));
        print!("{seed} rock_ms {rock_ms:.3} pebble_ms {pebble_ms:.3}");
        if a.len() > 1 {
            println!();
            continue;
        }
        let (rocks, pebbles) = (fill(Class::Rock, kr), fill(Class::Pebble, kp));
        let tris: Vec<f32> = (0..Class::Rock.variants())
            .map(|v| match p.stones.get(usize::from(v)).copied().flatten() {
                Some(s) => bf_worldgen::stones::stone_mesh(&s).triangle_count() as f32,
                None => bf_worldgen::props::rock_mesh(v).triangle_count() as f32,
            })
            .collect();
        let pebble: Vec<f32> = (0..Class::Pebble.variants())
            .map(|v| bf_worldgen::props::pebble_mesh(v).triangle_count() as f32)
            .collect();
        let far = |i: &Instance, q: [f32; 2]| (i.pos[0] - q[0]).hypot(i.pos[2] - q[1]);
        let (mut most_t, mut most_r, mut most_c, mut most_s) = (0.0f32, 0, 0, 0);
        // Half of the places lie anywhere, half at a large rock.
        let large: Vec<&Instance> = rocks.iter().filter(|i| i.scale[0] > 1.5).collect();
        for k in 0..400 {
            let u = |s: u32| bf_worldgen::noise::hash01(k, 5, s);
            let mut q = [(u(1) * 2.0 - 1.0) * 420.0, (u(2) * 2.0 - 1.0) * 420.0];
            if k % 2 == 1 && !large.is_empty() {
                let i = large[(u(3) * large.len() as f32) as usize % large.len()];
                q = [i.pos[0], i.pos[2]];
            }
            let mut t = 0.0;
            let mut sets = std::collections::BTreeSet::new();
            let mut set = |i: &Instance, m: f32, class: u8| {
                let c = |v: f32| (v / m).floor() as i32;
                sets.insert((class, c(i.pos[0]), c(i.pos[2]), i.variant));
            };
            let mut near = 0;
            for i in rocks.iter().filter(|i| far(i, q) < ROCK_M) {
                t += tris[usize::from(i.variant)];
                set(i, chunk, 0);
                near += u32::from(far(i, q) < SOLID_M && i.scale[0].max(i.scale[2]) >= SOLID_FROM_M);
            }
            most_r = most_r.max(rocks.iter().filter(|i| far(i, q) < ROCK_M).count());
            for i in pebbles.iter().filter(|i| far(i, q) < PEBBLE_M) {
                t += pebble[usize::from(i.variant)];
                set(i, small, 1);
            }
            most_t = most_t.max(t);
            most_c = most_c.max(sets.len());
            most_s = most_s.max(near);
        }
        println!(" rocks {} pebbles {} tris {most_t:.0} in_sight {most_r} calls {most_c} solid {most_s}", rocks.len(), pebbles.len());
    }
}
