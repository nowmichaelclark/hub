//! E35: from where the bear starts, how much of the ground it reaches on foot.
//! `start 301-340`
use lab_land::{land, list};
use bf_worldgen::walk;

fn main() {
    for seed in list(&std::env::args().nth(1).unwrap()) {
        let (mut z, _) = land(seed);
        let new = z.start.take();
        let old = z.start_point();
        let t = std::time::Instant::now();
        let again = walk::start(&z);
        let ms = t.elapsed().as_secs_f32() * 1000.0;
        assert_eq!(new, again);
        let pieces = walk::Pieces::new(&z);
        let share = |p: (f32, f32)| pieces.at(p.0, p.1).map_or(0.0, |p| p.1);
        let now = new.unwrap_or(old);
        println!("{seed} was {:.2} now {:.2} moved_m {:.0} ms {ms:.0}", share(old), share(now), (now.0 - old.0).hypot(now.1 - old.1));
    }
}
