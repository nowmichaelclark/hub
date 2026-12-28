//! Makes some worlds and prints, for each, the time of its parts and hashes
//! of what came out.
//! `lab-check [runs] [zones] [cave worlds] [one chunk of so many]`
use bf_worldgen::cave_mesh::{build_chunk, CaveMeshParams, CaveWorld, ChunkInput};
use bf_worldgen::caves::Caves;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use rayon::prelude::*;
use std::fmt::Write;
use std::time::Instant;

/// The same number on each computer (FNV-1a).
struct Fnv(u64);
impl Fnv {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
    fn bytes(&mut self, b: &[u8]) {
        for v in b {
            self.0 = (self.0 ^ u64::from(*v)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    fn floats(&mut self, f: &[f32]) {
        for v in f {
            self.bytes(&v.to_bits().to_le_bytes());
        }
    }
}
impl Write for Fnv {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.bytes(s.as_bytes());
        Ok(())
    }
}

fn middle(mut t: Vec<f64>) -> f64 {
    t.sort_by(f64::total_cmp);
    t[t.len() / 2]
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e3
}

fn main() {
    // The first thread of a program is small on Windows.
    let all = std::thread::Builder::new().stack_size(16 << 20).spawn(work);
    all.expect("a thread").join().expect("the test");
}

fn work() {
    let arg = |k: usize, or: usize| std::env::args().nth(k).map_or(or, |v| v.parse().expect("a number"));
    let (runs, zones, cave_worlds, share) = (arg(1, 3), arg(2, 4), arg(3, 2), arg(4, 8));
    println!("threads {}", rayon::current_num_threads());
    let base = Base::default();
    for k in 0..zones.max(cave_worlds) * 2 {
        let (seed, plain) = (k as u32 / 2 + 1, k % 2 == 0);
        let kind = if plain { "plain" } else { "seeded" };
        let r = if plain {
            ZoneRecipe::plain(seed, &base)
        } else {
            ZoneRecipe::seeded(seed, 0, 0, &base)
        };
        let make = || bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands);
        let t = Instant::now();
        let zone = make();
        let mut times = vec![ms(t)];
        if k / 2 < zones {
            for _ in 1..runs {
                let t = Instant::now();
                std::hint::black_box(make());
                times.push(ms(t));
            }
            let mut h = Fnv::new();
            h.floats(&zone.heights.data);
            let heights = h.0;
            h.bytes(&zone.riverbed);
            h.bytes(&zone.lakebed);
            for o in &zone.water.owner {
                h.bytes(&o.to_le_bytes());
            }
            write!(h, "{:?} {:?}", zone.water, zone.carves).unwrap();
            println!("ground {kind} {seed} ms {:.0} heights {heights:016x} all {:016x}", middle(times), h.0);
        }
        if k / 2 < cave_worlds {
            let caves = Caves::generate(&zone, &r.smoke, &r.caves);
            let world = CaveWorld::new(caves, zone.heights.clone(), zone.ground_colours());
            let params = CaveMeshParams::default();
            let input = ChunkInput {
                caves: &world.caves,
                ground: &world.ground,
                colours: &world.colours,
                rim: &world.rim,
                edge: &world.edge,
                params: &params,
                water: Some(&world.water),
            };
            // One chunk of `share`, by a hash of its place: a version of the
            // game that looks at more empty chunks still takes the same ones.
            let mut keys: Vec<_> = world.wall_chunks.clone();
            keys.sort_unstable();
            keys.retain(|k| {
                let h = k.iter().fold(7u32, |h, &v| (h ^ v as u32).wrapping_mul(0x9E37_79B1));
                (h >> 16) as usize % share == 0
            });
            let mut times = Vec::new();
            let mut meshes = Vec::new();
            for _ in 0..runs {
                let t = Instant::now();
                meshes = keys.par_iter().map(|&k| build_chunk(&input, k)).collect();
                times.push(ms(t));
            }
            // The shape first, then all with the light and the colours.
            let mut h = Fnv::new();
            meshes.retain(|m| !m.positions.is_empty());
            for m in &meshes {
                write!(h, "{:?} {:?}", m.positions, m.indices).unwrap();
            }
            let shape = h.0;
            for m in &meshes {
                write!(h, "{m:?}").unwrap();
            }
            println!(
                "caves {kind} {seed} ms {:.0} chunks {} shape {shape:016x} all {:016x}",
                middle(times),
                meshes.len(),
                h.0
            );
        }
    }
}
