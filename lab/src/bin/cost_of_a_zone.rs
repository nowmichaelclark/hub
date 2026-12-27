//! Where does the time of a zone go today? The steps of the game's own
//! code, on one thread. `cargo run --release --bin cost_of_a_zone`

use bf_worldgen::cave_mesh::{apply_ground_rules, build_chunk, chunk_origin, split_saddles, surface};
use bf_worldgen::cave_mesh::{CaveMeshParams, CaveWorld, ChunkInput, SADDLE_RINGS, SAMPLES, VOXEL_M};
use bf_worldgen::caves::Caves;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::{ms, seeds};

fn main() {
    lab::machine();
    for seed in seeds(&[1, 2, 3, 4, 5]) {
        let recipe = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
        let (t_gen, zone) =
            ms(|| bf_worldgen::highlands::generate(recipe.zone_seed(), 2048, 1.0, &recipe.highlands));
        let (t_caves, caves) = ms(|| Caves::generate(&zone, &recipe.smoke, &recipe.caves));
        let (t_world, world) = ms(|| CaveWorld::new(caves, zone.heights.clone(), zone.ground_colours()));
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
        let m = SAMPLES as usize + 2 * SADDLE_RINGS;
        let mut t = [0.0f64; 6];
        for &k in &world.wall_chunks {
            let origin = chunk_origin(k);
            let start = origin.map(|o| o - SADDLE_RINGS as f32 * VOXEL_M);
            let mut big = Vec::new();
            t[0] += ms(|| world.caves.fill_air(&world.ground, start, VOXEL_M, [m, m, m], &mut big)).0;
            let (a, field) = ms(|| split_saddles(&big, m));
            t[1] += a;
            let (a, raw) = ms(|| surface(&field, origin));
            t[2] += a;
            t[3] += ms(|| apply_ground_rules(&input, k, &raw)).0;
            t[4] += ms(|| build_chunk(&input, k)).0;
        }
        t[5] = t[4] - t[0] - t[1] - t[2] - t[3];
        println!(
            "seed {seed}: ground {t_gen:.0} ms, cave graph {t_caves:.0}, cave world {t_world:.0}, {} chunks {:.0} ms: field {:.0}, saddles {:.0}, surface {:.0}, colors and light {:.0}, rest {:.0}",
            world.wall_chunks.len(), t[4], t[0], t[1], t[2], t[3], t[5]
        );
    }
}
