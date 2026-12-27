//! A plan of 512 m of a world: the ground in gray, its walls dark, the reach of
//! the fallen rock in orange, and each rock of 0.5 m and more as a dot.
//! `fallen_map OUT.png seed x z`
use lab_land::{eye, land};
use bf_worldgen::scatter::{chunk_instances, Class};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize| a[i].parse::<f32>().unwrap();
    let (z, r) = land(n(1) as u32);
    let mut ms: Vec<f32> = (0..9)
        .map(|_| {
            let t = std::time::Instant::now();
            assert!(!bf_worldgen::fallen::Fallen::new(&z.heights).is_empty());
            t.elapsed().as_secs_f32() * 1000.0
        })
        .collect();
    ms.sort_by(f32::total_cmp);
    println!("the grid of the fallen rock: {:.1} ms", ms[4]);
    let (x0, z0) = (n(2) - 256.0, n(3) - 256.0);
    const W: usize = 1024;
    let mut px = vec![[0u8; 3]; W * W];
    let h = |x: f32, y: f32| z.heights.sample_world(x, y);
    for j in 0..W {
        for i in 0..W {
            let (x, y) = (x0 + i as f32 * 0.5, z0 + j as f32 * 0.5);
            let (dx, dz) = (h(x + 1.0, y) - h(x - 1.0, y), h(x, y + 1.0) - h(x, y - 1.0));
            let s = dx.hypot(dz) * 0.5;
            let l = 200.0 - 90.0 * (dx + dz) / (1.0 + dx.hypot(dz));
            let l = if s > 1.43 { l * 0.35 } else if s > 0.9 { l * 0.7 } else { l };
            let d = (z.fallen.at(x, y).drive / 4.0).min(1.0) * 0.5;
            let wet = z.water.body_at(x, y).is_some();
            let c = if wet { [70.0, 110.0, 190.0] } else { [l, l * (1.0 - 0.45 * d), l * (1.0 - d)] };
            px[j * W + i] = c.map(|v| v.clamp(0.0, 255.0) as u8);
        }
    }
    let m = r.scatter.chunk_m(Class::Rock);
    for cz in (z0 / m).floor() as i32..=((z0 + 512.0) / m) as i32 {
        for cx in (x0 / m).floor() as i32..=((x0 + 512.0) / m) as i32 {
            for i in chunk_instances(&z, &r.scatter, &[], Class::Rock, cx, cz) {
                let s = i.scale[0].max(i.scale[2]);
                if s < 0.5 {
                    continue;
                }
                let (u, v) = ((i.pos[0] - x0) * 2.0, (i.pos[2] - z0) * 2.0);
                for q in (v - s) as i32..=(v + s) as i32 {
                    for p in (u - s) as i32..=(u + s) as i32 {
                        if (0..W as i32).contains(&p) && (0..W as i32).contains(&q) {
                            px[q as usize * W + p as usize] = [160, 0, 0];
                        }
                    }
                }
            }
        }
    }
    eye::save(&a[0], W, px.as_flattened());
}
