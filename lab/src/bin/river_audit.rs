//! E4: the game's own world audit, on today's ranges and on ranges that rivers
//! made. `cargo run --release --bin river_audit [seeds] [part]`
//! The parts are those of the audit: water, falls, props, caves, ways, start,
//! rocks. With none, all rules run (slow: about 10 s of work for each zone).

use bf_worldgen::audit::{audit_part, RULES};
use bf_worldgen::erosion_filter::ErosionParams;
use bf_worldgen::evolve::EvolveParams;
use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};

fn main() {
    lab::machine();
    let only = std::env::args().nth(2);
    let seeds = lab::seeds(&(1..=20).collect::<Vec<_>>());
    let mut over = vec![[0u64; 2]; RULES.len()];
    let mut gate = vec![[0usize; 2]; RULES.len()];
    let mut worst = vec![[0f32; 2]; RULES.len()];
    let mut clean = [0; 2];
    for &seed in &seeds {
        for way in 0..2 {
            let mut r = ZoneRecipe::plain(seed, &Base::default());
            if way == 1 {
                r.highlands.evolve = Some(EvolveParams { creep_m: 25.0, ..Default::default() });
                r.highlands.relief_m = 340.0;
                r.highlands.erosion = ErosionParams { scale: 0.05, strength: 0.12, ..r.highlands.erosion };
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
            println!("seed {seed} {}: {} rules over the gate{}", ["today", "rivers"][way], faults.len(), faults.iter().map(|f| format!("\n    {}", f.split(": ").nth(1).unwrap_or(""))).collect::<String>());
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
