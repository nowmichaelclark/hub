//! E24: a list of 100 checked worlds.
//!
//! - `hundred order N`: the first N seeds of 1 to 20,000, each as far as can be
//!   from those before it, by the score of E21
//! - `hundred check 5,17,30 [all]`: one line for each world: what it passes
//!   (with `all` every rule of the game's audit, else those of the caves)
//! - `hundred varied FILE`: is the list more varied than random hundreds
//! - `hundred sheet FILE OUT.png [cols] [from-to]`: the pictures of the list

use bf_worldgen::audit::audit_part;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::looks::{self, Groups, Ruler};
use lab::ways::World;
use lab::Rng;
use rayon::prelude::*;

const MANY: u32 = 20_000;

fn recipe(seed: u32) -> ZoneRecipe {
    ZoneRecipe::seeded(seed, 0, 0, &Base::default())
}

/// The first word of each line.
fn list(path: &str) -> Vec<u32> {
    std::fs::read_to_string(path).unwrap().lines().filter_map(|l| l.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()).collect()
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a[0].as_str() {
        "order" => order(a[1].parse().unwrap()),
        "check" => a[1].split(',').for_each(|s| check(s.parse().unwrap(), a.len() > 2)),
        "varied" => varied(&list(&a[1])),
        "sheet" => {
            let mut seeds = list(&a[1]);
            if let Some((from, to)) = a.get(4).and_then(|r| r.split_once('-')) {
                seeds = seeds[from.parse::<usize>().unwrap() - 1..to.parse::<usize>().unwrap().min(seeds.len())].to_vec();
            }
            let pictures: Vec<_> = seeds.par_iter().with_max_len(1).map(|&s| { let r = recipe(s); looks::picture(&r, &looks::world(&r, 2048)) }).collect();
            looks::sheet(&a[2], &pictures, a.get(3).map_or(10, |c| c.parse().unwrap()), 8);
        }
        _ => panic!("order, check, varied or sheet"),
    }
}

fn order(n: usize) {
    let m: Vec<Groups> = (1..=MANY).into_par_iter().map(|s| looks::of_recipe(&recipe(s))).collect();
    let ruler = Ruler::weighted(&m[..2000], &looks::EYE);
    let mut gap = vec![f32::INFINITY; m.len()];
    let mut next = 0;
    for _ in 0..n {
        println!("{}", next + 1);
        gap.par_iter_mut().zip(&m).for_each(|(g, a)| *g = g.min(ruler.between(a, &m[next])));
        next = (0..m.len()).max_by(|a, b| gap[*a].total_cmp(&gap[*b])).unwrap();
    }
}

fn check(seed: u32, all: bool) {
    let r = recipe(seed);
    let w = World::new(&r);
    let (ahead, _, traps) = w.traps();
    let in_caves = |t: &lab::ways::Trap| t.nodes.iter().any(|&i| i as usize >= w.ground);
    let caves: Vec<f32> = traps.iter().filter(|t| t.rest_m2 >= 4.0 && in_caves(t)).map(|t| t.rest_m2).collect();
    let open: Vec<f32> = traps.iter().filter(|t| t.rest_m2 >= 1000.0 && !in_caves(t)).map(|t| t.rest_m2).collect();
    let rest = |f: &dyn Fn(usize) -> bool| (0..w.ground).filter(|&i| w.kind[i] == lab::ways::Kind::Rest && f(i)).map(|i| w.area[i]).sum::<f32>();
    let reach = rest(&|i| ahead[i].is_finite()) / rest(&|_| true).max(1.0);
    let audit = audit_part(seed, &w.g, 0.0, if all { None } else { Some("caves") });
    let over = |id: &str| bf_worldgen::audit::RULES.iter().zip(&audit.findings).find(|(r, _)| r.id == id).map_or(0, |(_, f)| f.over);
    // Rule, how many over the limit, how many the gate lets pass.
    let mut gates: Vec<String> = audit.gate_faults().iter().map(|g| { let w: Vec<&str> = g.split([' ', ')']).collect(); format!("{} {}", w[2], w[4]) }).collect();
    gates.sort();
    println!(
        "{seed} | {:?}, {} | stuck {} of {:.0} m2 | open ground {} | shut rooms {} | shut ways {} | perch {} | reach {reach:.3} | systems {} | gates {}",
        r.highlands.land.as_ref().map(|l| l.kind), r.looks.palette_name(), caves.len(), caves.iter().sum::<f32>(), open.len(),
        over("cave_room_shut"), over("cave_way_closed"), w.perch, w.g.caves.systems.len(), gates.join("; ")
    );
}

/// The distance to the nearest other world, in the middle of the list.
fn lonely(m: &[&Groups], r: &Ruler) -> f32 {
    let near: Vec<f32> = (0..m.len()).map(|i| (0..m.len()).filter(|j| *j != i).map(|j| r.between(m[i], m[j])).fold(f32::INFINITY, f32::min)).collect();
    near.iter().sum::<f32>() / near.len() as f32
}

fn varied(mine: &[u32]) {
    let all = |s: &[u32]| -> Vec<Groups> { s.par_iter().with_max_len(1).map(|&s| { let r = recipe(s); looks::of_world(&r, &looks::world(&r, 2048)) }).collect() };
    let pool: Vec<Groups> = all(&(30_001..=30_400).collect::<Vec<_>>());
    let list = all(mine);
    let by = Ruler::new(&pool);
    let mut rng = Rng(24);
    let mut chance: Vec<f64> = (0..200).map(|_| {
        let mut ids: Vec<usize> = (0..pool.len()).collect();
        for i in 0..mine.len() {
            let j = i + (rng.unit() * (ids.len() - i) as f64) as usize;
            ids.swap(i, j);
        }
        f64::from(lonely(&ids[..mine.len()].iter().map(|&i| &pool[i]).collect::<Vec<_>>(), &by))
    }).collect();
    chance.sort_by(f64::total_cmp);
    println!("nearest other world: the list {:.3}, {} random worlds {:.3} (middle), {:.3} (best 5%)", lonely(&list.iter().collect::<Vec<_>>(), &by), mine.len(), lab::quantile(&chance, 0.5), lab::quantile(&chance, 0.95));
}
