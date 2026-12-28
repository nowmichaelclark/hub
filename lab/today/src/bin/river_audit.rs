//! E4: the game's own world audit, on today's ranges and on ranges that rivers
//! made. `cargo run --release --bin river_audit [seeds] [part]`
//! The parts are those of the audit: water, falls, props, caves, ways, start,
//! rocks. With none, all rules run (slow: about 10 s of work for each zone).

use bf_worldgen::audit::{audit_part, RULES};
use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};

fn main() {

    let only = std::env::args().nth(2);
    let seeds = { let v: Vec<u32> = std::env::args().nth(1).unwrap().split(",").flat_map(|s| match s.split_once("-") { Some((a,b)) => (a.parse().unwrap()..=b.parse().unwrap()).collect::<Vec<u32>>(), None => vec![s.parse().unwrap()] }).collect(); v };
    let mut over = vec![[0u64; 2]; RULES.len()];
    let mut gate = vec![[0usize; 2]; RULES.len()];
    let mut worst = vec![[0f32; 2]; RULES.len()];
    let mut clean = [0; 2];
    for &seed in &seeds {
        for way in std::env::var("WAY").map_or(0, |v| v.parse().unwrap())..2 {
            let mut r = ZoneRecipe::plain(seed, &Base::default());
            if way == 1 {
                bf_worldgen::evolve::turn_on(&mut r.highlands);
                let env = |n: &str| std::env::var(n).ok().map(|v| v.split(',').map(|v| v.parse::<f32>().unwrap()).collect::<Vec<f32>>());
                if let Some(v) = env("LOOSE") {
                    r.highlands.falls.guarantee_loose = v[0];
                }
                if let Some(v) = env("WIDE") {
                    r.highlands.falls.class_widths[3] = (22.0, v[0]);
                    r.highlands.falls.class_widths[4] = (v[0], v[1]);
                }
                if let Some(v) = env("SPILL") {
                    r.highlands.falls.wall_part = v[0];
                    r.highlands.falls.spill_part = v[1];
                }
                if let (Ok(v), Some(e)) = (std::env::var("PART"), r.highlands.evolve.as_mut()) {
                    e.lake_part = v.parse().unwrap();
                }
            }
            let g = game_zone_of(&r);
            let a = audit_part(seed + 1000, &g, 0.0, only.as_deref());
            let faults = a.gate_faults();
            clean[way] += usize::from(faults.is_empty());
            for (k, f) in a.findings.iter().enumerate() {
                over[k][way] += f.over;
                worst[k][way] = worst[k][way].max(f.worst);
                gate[k][way] += faults.iter().filter(|t| t.contains(&format!(": {} has", RULES[k].id))).count();
            }
            let lakes: f32 = g.zone.water.bodies.iter().filter(|b| b.kind == bf_worldgen::water::WaterKind::Lake).map(|b| b.area_m2).sum();
            println!("seed {seed} {}, lakes {lakes:.0} m2: {} rules over the gate{}", ["today", "rivers"][way], faults.len(), faults.iter().map(|f| format!("\n    {}", f.split(": ").nth(1).unwrap_or(""))).collect::<String>());
        }
    }
    println!("clean zones: today {}, rivers {} of {}", clean[0], clean[1], seeds.len());
    println!("{:<28} {:>7} {:>7}   {:>5} {:>5}   {:>8} {:>8}", "rule", "over", "", "gate", "", "worst", "");
    for (k, r) in RULES.iter().enumerate() {
        if over[k] != [0, 0] {
            println!("{:<28} {:>7} {:>7}   {:>5} {:>5}   {:>8.2} {:>8.2}", r.id, over[k][0], over[k][1], gate[k][0], gate[k][1], worst[k][0], worst[k][1]);
        }
    }
}
