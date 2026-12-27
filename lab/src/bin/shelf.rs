//! E21: does a score of how different two worlds are agree with a blind look,
//! and does it fill a better shelf of seeds than chance?
//!
//! - `shelf sets DIR a-b`: the sheets of the sets a to b (three worlds each)
//! - `shelf pairs DIR a-b`: the sheets of two worlds each
//! - `shelf judge SETS PAIRS`: the answers against the scores
//! - `shelf pick DIR`: the shelf against 200 random ones, and the blind sheets

use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::looks::{self, Groups, Ruler};
use lab::{ms, Rng};
use rayon::prelude::*;

fn recipe(seed: u32) -> ZoneRecipe {
    ZoneRecipe::seeded(seed, 0, 0, &Base::default())
}
const SETS: usize = 60;
const TWICE: usize = 15;
const FULL: usize = 2048;
const SMALL: usize = 256;

/// The 75 cards of the blind look: the set, and if B and C are changed over.
fn cards() -> Vec<(usize, bool)> {
    let mut v: Vec<(usize, bool)> = (0..SETS).map(|i| (i, false)).chain((0..TWICE).map(|i| (i * 4, true))).collect();
    let mut r = Rng(21);
    for i in (1..v.len()).rev() {
        v.swap(i, (r.unit() * (i + 1) as f64) as usize);
    }
    v
}
fn worlds_of(set: usize) -> [u32; 3] {
    [0, 1, 2].map(|k| 1001 + (set * 3 + k) as u32)
}
/// The 40 pairs; the two sides are random already.
fn pair(i: usize) -> [u32; 2] {
    [1301 + 2 * i as u32, 1302 + 2 * i as u32]
}
fn range(s: &str) -> std::ops::RangeInclusive<usize> {
    let (a, b) = s.split_once('-').unwrap();
    a.parse().unwrap()..=b.parse().unwrap()
}
fn look(seed: u32) -> Vec<u8> {
    let r = recipe(seed);
    looks::picture(&r, &looks::world(&r, FULL))
}
/// The finished measures of many seeds, kept in a file, since each takes
/// seconds.
fn finished(seeds: &[u32], size: usize) -> Vec<Groups> {
    seeds.iter().map(|&s| { let r = recipe(s); looks::of_world(&r, &looks::world(&r, size)) }).collect()
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a[0].as_str() {
        "sets" => {
            let cards = cards();
            for i in range(&a[2]) {
                let Some(&(set, over)) = cards.get(i - 1) else { continue };
                let mut w = worlds_of(set);
                if over { w.swap(1, 2) }
                looks::sheet(&format!("{}/set{i:02}.png", a[1]), &w.map(look), 3, 12);
            }
        }
        "pairs" => {
            for i in range(&a[2]) {
                looks::sheet(&format!("{}/pair{i:02}.png", a[1]), &pair(i - 1).map(look), 2, 12);
            }
        }
        "judge" => judge(&a[1], &a[2]),
        "pick" => pick(&a[1]),
        _ => panic!("sets, pairs, judge or pick"),
    }
}

/// One letter for each card, spaces and new lines left out.
fn answers(path: &str) -> Vec<char> {
    std::fs::read_to_string(path).unwrap().lines().filter(|l| !l.starts_with('#')).flat_map(|l| l.chars().filter(|c| c.is_alphabetic()).collect::<Vec<_>>()).collect()
}

fn judge(sets: &str, pairs: &str) {
    let seeds: Vec<u32> = (0..SETS).flat_map(worlds_of).collect();
    let (ta, by_recipe) = ms(|| seeds.iter().map(|&s| looks::of_recipe(&recipe(s))).collect::<Vec<_>>());
    let (tb, by_small) = ms(|| finished(&seeds, SMALL));
    let (tc, by_full) = ms(|| finished(&seeds, FULL));
    let n = seeds.len() as f64;
    println!("one world: recipe {:.3} ms, small map {:.1} ms, finished {:.0} ms", ta / n, tb / n, tc / n);
    let said = answers(sets);
    let cards = cards();
    assert_eq!(said.len(), cards.len());
    // What the eye said for each set, B and C as in the list of worlds.
    let real = |i: usize| { let over = cards[i].1; if (said[i] == 'B') != over { 1 } else { 2 } };
    let first: Vec<usize> = (0..SETS).map(|s| real(cards.iter().position(|c| *c == (s, false)).unwrap())).collect();
    let same = cards.iter().enumerate().filter(|(i, c)| c.1 && real(*i) == first[c.0]).count();
    println!("the look agrees with itself in {same} of {TWICE}");
    let mut votes = Vec::new();
    for (name, m) in [("recipe", &by_recipe), ("small map", &by_small), ("finished", &by_full)] {
        let r = Ruler::new(m);
        let nearer = |f: &dyn Fn(&Groups, &Groups) -> f32| -> Vec<(usize, f32)> {
            (0..SETS).map(|s| {
                let (b, c) = (f(&m[s * 3], &m[s * 3 + 1]), f(&m[s * 3], &m[s * 3 + 2]));
                (if b < c { 1 } else { 2 }, (b - c).abs())
            }).collect()
        };
        let v = nearer(&|p, q| r.between(p, q));
        let hit = |v: &[(usize, f32)]| v.iter().zip(&first).filter(|(a, b)| a.0 == **b).count();
        let mut order: Vec<usize> = (0..SETS).collect();
        order.sort_by(|a, b| v[*b].1.total_cmp(&v[*a].1));
        let sure = order[..SETS / 2].iter().filter(|&&s| v[s].0 == first[s]).count();
        print!("{name}: {} of {SETS}; {sure} of {} where the score is surest; each group alone:", hit(&v), SETS / 2);
        for g in 0..m[0].len() {
            print!(" {}", hit(&nearer(&|p, q| r.part(g, p, q))));
        }
        println!();
        votes.push(v);
    }
    let agree = |a: usize, b: usize| (0..SETS).filter(|&s| votes[a][s].0 == votes[b][s].0).count();
    println!("recipe and finished agree in {}, small map and finished in {}", agree(0, 2), agree(1, 2));
    // The second question: which world is the better one to walk into.
    let said = answers(pairs);
    let (mut wild, mut inside, mut big) = (0, 0, 0);
    for (i, c) in said.iter().enumerate() {
        let r = pair(i).map(recipe);
        let z = [looks::world(&r[0], SMALL), looks::world(&r[1], SMALL)];
        let v = [looks::inside(&z[0]), looks::inside(&z[1])];
        let q = [0, 1].map(|k| { let (lo, hi) = z[k].heights.min_max(); hi - lo });
        let left = *c == 'L';
        wild += usize::from((r[0].dials.wild > r[1].dials.wild) == left);
        inside += usize::from((v[0] > v[1]) == left);
        big += usize::from((q[0] > q[1]) == left);
    }
    println!("which one to walk into, of {}: wildness {wild}, variety inside {inside}, height range {big}", said.len());
}

const SHELF: usize = 24;

/// The mean distance from each world of a shelf to the nearest other one.
fn lonely(m: &[&Groups], r: &Ruler) -> f32 {
    let near = |i: usize| (0..m.len()).filter(|&j| j != i).map(|j| r.between(m[i], m[j])).fold(f32::MAX, f32::min);
    (0..m.len()).map(near).sum::<f32>() / m.len() as f32
}

/// Picks `n` worlds, each one as far as can be from those before it.
fn far(m: &[Groups], r: &Ruler, n: usize) -> Vec<usize> {
    let mut gap: Vec<f32> = m.par_iter().map(|a| r.between(a, &m[0])).collect();
    let mut out = vec![0];
    while out.len() < n {
        let best = (0..m.len()).max_by(|a, b| gap[*a].total_cmp(&gap[*b])).unwrap();
        out.push(best);
        gap.par_iter_mut().zip(m).for_each(|(g, a)| *g = g.min(r.between(a, &m[best])));
    }
    out
}

fn pick(dir: &str) {
    let many: Vec<u32> = (2001..=4000).collect();
    let (t, m) = ms(|| many.iter().map(|&s| looks::of_recipe(&recipe(s))).collect::<Vec<_>>());
    let ruler = Ruler::new(&m[..300]);
    let (t2, picked) = ms(|| far(&m, &ruler, SHELF));
    let picked: Vec<u32> = picked.iter().map(|&i| many[i]).collect();
    println!("2,000 recipes in {t:.0} ms, the pick in {t2:.0} ms: {picked:?}");
    // The random shelves come from 200 other seeds, made in full.
    let pool: Vec<u32> = (5001..=5200).collect();
    let full = finished(&pool, FULL);
    let mine = finished(&picked, FULL);
    let by = Ruler::new(&full);
    let kinds = |s: &[u32]| {
        let mut k: Vec<String> = s.iter().map(|&s| { let r = recipe(s); format!("{:?} {}", r.highlands.land.as_ref().map(|l| l.kind), r.looks.palette_name()) }).collect();
        k.sort();
        k.dedup();
        k.len()
    };
    let mut rng = Rng(77);
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for _ in 0..200 {
        let mut ids: Vec<usize> = Vec::new();
        while ids.len() < SHELF {
            let i = (rng.unit() * pool.len() as f64) as usize;
            if !ids.contains(&i) { ids.push(i) }
        }
        a.push(f64::from(lonely(&ids.iter().map(|&i| &full[i]).collect::<Vec<_>>(), &by)));
        b.push(kinds(&ids.iter().map(|&i| pool[i]).collect::<Vec<_>>()) as f64);
    }
    a.sort_by(f64::total_cmp);
    b.sort_by(f64::total_cmp);
    let q = lab::quantile;
    println!("nearest other world, finished measure: picked {:.3}, random {:.3} (middle), {:.3} (best 5%)", lonely(&mine.iter().collect::<Vec<_>>(), &by), q(&a, 0.5), q(&a, 0.95));
    println!("pairs of land and palette among {SHELF}: picked {}, random {:.0} (middle), {:.0} (best 5%)", kinds(&picked), q(&b, 0.5), q(&b, 0.95));
    // Six blind pairs of sheets: 12 picked worlds and 12 of chance.
    let mut key = String::new();
    for i in 0..6 {
        let from = 6001 + 2000 * i as u32;
        let s: Vec<u32> = (from..from + 2000).collect();
        let m: Vec<Groups> = s.iter().map(|&s| looks::of_recipe(&recipe(s))).collect();
        let mine: Vec<u32> = far(&m, &ruler, 12).iter().map(|&i| s[i]).collect();
        let chance: Vec<u32> = (0..12).map(|k| 20001 + i as u32 * 12 + k).collect();
        let left = rng.unit() < 0.5;
        key += if left { "L" } else { "R" };
        for (name, seeds) in [("L", if left { &mine } else { &chance }), ("R", if left { &chance } else { &mine })] {
            looks::sheet(&format!("{dir}/shelf{}{name}.png", i + 1), &seeds.iter().map(|&s| look(s)).collect::<Vec<_>>(), 6, 8);
        }
    }
    std::fs::write(format!("{dir}/key.txt"), key).unwrap();
}
