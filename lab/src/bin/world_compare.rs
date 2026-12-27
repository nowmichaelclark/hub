//! E2: how far apart are the worlds of two builds?
//! `world_compare <folder> <folder> <seeds>`
fn main() {
    let arg = |i| std::env::args().nth(i).expect("two folders and a number");
    let read = |dir: &str, name: &str| -> Vec<f32> {
        let b = std::fs::read(format!("{dir}/{name}")).expect("a file");
        b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()
    };
    let n: u32 = arg(3).parse().expect("a number");
    for seed in 1..=n {
        let (a, b) = (read(&arg(1), &format!("{seed}-heights")), read(&arg(2), &format!("{seed}-heights")));
        let d: Vec<f32> = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).collect();
        let over = |m: f32| d.iter().filter(|x| **x > m).count();
        let (o, q) = (read(&arg(1), &format!("{seed}-obstacles")), read(&arg(2), &format!("{seed}-obstacles")));
        let moved = o.chunks(3).zip(q.chunks(3)).filter(|(x, y)| x.iter().zip(*y).any(|(i, j)| (i - j).abs() > 0.01)).count();
        println!(
            "seed {seed}: {} of {} heights differ, {} by more than 1 cm, the most {:.6} m; obstacles {} and {}, {moved} moved",
            over(0.0), a.len(), over(0.01), d.iter().copied().fold(0.0, f32::max), o.len() / 3, q.len() / 3
        );
    }
}
