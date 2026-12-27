//! Pictures of a world at the height of the bear.
//! `look OUT.png "seed,x,z,yaw,pitch,up;..."`, or `look OUT.png foot 301,302 [count]`:
//! places in front of the foot of a high wall, the same ones each time.
use lab_land::{eye, land, list};
use bf_worldgen::scatter::{chunk_instances, exclusions, Class, ScatterParams};
use bf_worldgen::Zone;

/// Places 24 m in front of a wall, on ground to walk on, that look at it.
fn feet(z: &Zone, most: usize) -> Vec<eye::View> {
    let h = |x: f32, y: f32| z.heights.sample_world(x, y);
    let mut out: Vec<eye::View> = Vec::new();
    for k in 0..40000 {
        let r = |s: u32| bf_worldgen::noise::hash01(k, 11, z.seed ^ s) * 2.0 - 1.0;
        let (x, y) = (r(1) * 520.0, r(2) * 520.0);
        let slope = (h(x + 2.0, y) - h(x - 2.0, y)).hypot(h(x, y + 2.0) - h(x, y - 2.0)) / 4.0;
        if x.hypot(y) > 520.0 || slope > 0.35 || z.water.body_at(x, y).is_some() {
            continue;
        }
        let yaw = r(3) * 180.0;
        let (s, c) = yaw.to_radians().sin_cos();
        let at = |d: f32| h(x - s * d, y - c * d) - h(x, y);
        if at(18.0) > 6.0 || at(18.0) < -4.0 || at(34.0) < 14.0 || at(9.0) > 3.0 {
            continue;
        }
        // A wall, and not only a hill.
        let wall = (4..15).any(|k| at(2.0 * k as f32 + 2.0) - at(2.0 * k as f32) > 3.4);
        if !wall || at(16.0) > 3.0 && at(12.0) > 3.0 {
            continue;
        }
        if out.iter().any(|v| (v.x - x).hypot(v.z - y) < 150.0) {
            continue;
        }
        out.push(eye::View { x, z: y, yaw, pitch: 6.0, up: 1.1 });
        if out.len() == most {
            break;
        }
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    // LOOK_W: the width of a picture.
    let w = std::env::var("LOOK_W").map_or(640, |v| v.parse().unwrap());
    let h = w * 9 / 16;
    let mut views: Vec<(u32, eye::View)> = Vec::new();
    if a[1] != "foot" {
        for v in a[1].split(';') {
            let n: Vec<f32> = v.split(',').map(|n| n.parse().unwrap()).collect();
            views.push((n[0] as u32, eye::View { x: n[1], z: n[2], yaw: n[3], pitch: n[4], up: n[5] }));
        }
    } else {
        for s in list(&a[2]) {
            let most = a.get(3).map_or(2, |n| n.parse().unwrap());
            views.extend(feet(&land(s).0, most).into_iter().map(|v| (s, v)));
        }
    }
    let mut rows = Vec::new();
    let mut last: Option<(u32, Zone, bf_worldgen::recipe::ZoneRecipe, Vec<[u8; 3]>)> = None;
    for (seed, v) in &views {
        if last.as_ref().is_none_or(|l| l.0 != *seed) {
            let (z, r) = land(*seed);
            let c = z.ground_colours_in(&r.looks.ground);
            last = Some((*seed, z, r, c));
        }
        let (_, z, r, colours) = last.as_ref().unwrap();
        let p: &ScatterParams = &r.scatter;
        let ex = exclusions(z, &[], p);
        let mut tris = Vec::new();
        let mut text = String::new();
        for (class, far) in [(Class::Rock, 320.0f32), (Class::Pebble, 50.0), (Class::Shrub, 110.0), (Class::Reed, 55.0)] {
            let m = p.chunk_m(class);
            let (mut n, before) = (0, tris.len());
            for cz in ((v.z - far) / m).floor() as i32..=((v.z + far) / m).floor() as i32 {
                for cx in ((v.x - far) / m).floor() as i32..=((v.x + far) / m).floor() as i32 {
                    let mut l = chunk_instances(z, p, &ex, class, cx, cz);
                    l.retain(|i| (i.pos[0] - v.x).hypot(i.pos[2] - v.z) < far);
                    n += l.len();
                    eye::props(&l, class, p, &mut tris);
                }
            }
            text += &format!(" {} {n} ({} tris)", class.name(), tris.len() - before);
        }
        println!("{seed},{:.0},{:.0},{:.0},{:.0},{:.1} {} |{text}", v.x, v.z, v.yaw, v.pitch, v.up,
            z.geology.as_ref().map_or("", |g| g.rock.name()));
        for px in eye::picture(z, &r.looks, colours, &tris, v, w, h) {
            rows.extend(px);
        }
    }
    eye::save(&a[0], w, &rows);
}
