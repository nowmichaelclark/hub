//! E39: hashes of the ground, of the cave field and of one cave mesh in eight.
//! `bits 301-340` on the game with and without a patch says what the patch moves.
use bf_worldgen::cave_mesh::{build_chunk, CaveMeshParams, CaveWorld, ChunkInput};
use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};

fn mix(h: u64, v: u32) -> u64 {
    (h ^ u64::from(v)).wrapping_mul(0x0100_0000_01B3).rotate_left(17)
}

fn main() {
    for seed in lab_land::list(&std::env::args().nth(1).unwrap()) {
        let r = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
        let g = game_zone_of(&r);
        let ground = g.zone.heights.data.iter().fold(7, |h, v| mix(h, v.to_bits()));
        let mut field = 7;
        for i in 0..400_000u32 {
            let at = |k: u32, from: f32, to: f32| from + (to - from) * (i.wrapping_mul(k) >> 12) as f32 / 1_048_576.0;
            let p = [at(2_654_435_761, -1000.0, 1000.0), at(1_610_612_741, -160.0, 200.0), at(805_306_457, -1000.0, 1000.0)];
            field = mix(field, g.caves.cave_value(p).to_bits());
        }
        let world = CaveWorld::new(g.caves.clone(), g.zone.heights.clone(), g.zone.ground_colours_in(&r.looks.ground));
        let mesh = world.wall_chunks.iter().step_by(8).fold(7, |h, k| {
            let m = build_chunk(&ChunkInput { caves: &world.caves, ground: &world.ground, colours: &world.colours,
                rim: &world.rim, edge: &world.edge, params: &CaveMeshParams::default(), water: Some(&world.water) }, *k);
            m.positions.iter().flatten().fold(h, |h, v| mix(h, v.to_bits()))
        });
        println!("{seed} {} ground {ground:016x} field {field:016x} mesh {mesh:016x}", g.zone.geology.as_ref().map_or("", |g| g.rock.name()));
    }
}
