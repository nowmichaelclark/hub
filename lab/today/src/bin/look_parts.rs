//! E40: the cost of each question that a cave vertex asks.
use bf_worldgen::cave_mesh::*;
use bf_worldgen::caves::Caves;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use std::hint::black_box;
use std::time::Instant;
fn main() {
    for seed in [1, 2] { for plain in [true, false] {
        let base = Base::default();
        let r = if plain { ZoneRecipe::plain(seed, &base) } else { ZoneRecipe::seeded(seed, 0, 0, &base) };
        let zone = bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands);
        let caves = Caves::generate(&zone, &r.smoke, &r.caves);
        let w = CaveWorld::new(caves, zone.heights.clone(), zone.ground_colours());
        let params = CaveMeshParams::default();
        let input = ChunkInput { caves: &w.caves, ground: &w.ground, colours: &w.colours, rim: &w.rim, edge: &w.edge, params: &params, water: Some(&w.water) };
        let (mut p, mut n) = (vec![], vec![]);
        for &k in w.wall_chunks.iter().step_by(17) { let m = build_chunk(&input, k); p.extend(m.positions); n.extend(m.normals); }
        let c = &w.caves; let g = &w.ground;
        let t = |name: &str, f: &dyn Fn(usize)| { let a = Instant::now(); for i in 0..p.len() { f(i); } print!("{name} {:.2}  ", a.elapsed().as_secs_f64() * 1e6 / p.len() as f64); };
        print!("{} {seed}, microseconds each, {} vertices: ", if plain { "plain" } else { "seeded" }, p.len());
        t("wall", &|i| { black_box(c.wall_value(p[i])); });
        t("air", &|i| { black_box(c.air_value(g, p[i])); });
        t("sky", &|i| { black_box(c.sky_visibility(g, [0, 1, 2].map(|k| p[i][k] + n[i][k]))); });
        t("look", &|i| { black_box(rock_look(c, g, p[i], n[i], &params)); });
        t("layer", &|i| { black_box(c.rock_layer(p[i])); });
        t("material", &|i| { black_box(c.material(p[i])); });
        t("kind", &|i| { black_box(c.kind_at(p[i])); });
        t("mineral", &|i| { black_box(mineral(p[i], 0.0, &params)); });
        t("damp", &|i| { black_box(w.water.damp(p[i])); });
        t("lamps", &|i| { black_box(w.water.lamps.at(p[i], n[i])); });
        println!();
    }}
}
