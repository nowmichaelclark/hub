//! The shapes of the broken stones: faces, corners, triangles and proportions of
//! 400 of each kind, and a sheet of 24. `stones OUT.png`
use lab_land::eye::{self, cross, dot, norm, sub, V3};
use bf_worldgen::stones::{stone_mesh, Kind, Stone};

fn main() {
    let out = std::env::args().nth(1).unwrap();
    for kind in Kind::ALL {
        let mut sum = [0.0f32; 5];
        let mut most = 0;
        for seed in 0..400 {
            let m = stone_mesh(&Stone { kind, seed });
            let mut faces: Vec<(V3, f32)> = Vec::new();
            for t in 0..m.triangle_count() {
                let [a, b, c] = [0, 1, 2].map(|k| m.positions[3 * t + k]);
                let n = norm(cross(sub(b, a), sub(c, a)));
                let d = dot(n, a);
                if !faces.iter().any(|f| dot(f.0, n) > 0.9998 && (f.1 - d).abs() < 2e-3) {
                    faces.push((n, d));
                }
            }
            // The spread of the corners along three axes, from their middle.
            let p = m.unique_points();
            let k = p.len() as f32;
            let mid = [0, 1, 2].map(|i| p.iter().map(|q| q[i]).sum::<f32>() / k);
            let mut cov = [[0.0f32; 3]; 3];
            for q in &p {
                for i in 0..3 {
                    for j in 0..3 {
                        cov[i][j] += (q[i] - mid[i]) * (q[j] - mid[j]) / k;
                    }
                }
            }
            let e = roots(cov);
            most = most.max(m.triangle_count());
            for (s, v) in sum.iter_mut().zip([faces.len() as f32, k, m.triangle_count() as f32,
                (e[0] / e[2]).max(0.0).sqrt(), m.bounds().1[1]]) {
                *s += v / 400.0;
            }
        }
        println!("{kind:?}: faces {:.1} corners {:.1} triangles {:.1} (most {most}) shortest to longest {:.2} high {:.2}",
            sum[0], sum[1], sum[2], sum[3], sum[4]);
    }
    // The sheet: three rows of eight.
    let (w, h) = (960usize, 360usize);
    let mut px = vec![[205u8, 200, 192]; w * h];
    let mut deep = vec![f32::MAX; w * h];
    let sun = norm([0.5, 0.8, 0.45]);
    for (row, kind) in [Kind::Piece, Kind::Splinter, Kind::Column].into_iter().enumerate() {
        for col in 0..8 {
            let m = stone_mesh(&Stone { kind, seed: 40 + col as u32 });
            for t in 0..m.triangle_count() {
                let p = [0, 1, 2].map(|k| m.positions[3 * t + k]);
                let n = norm(cross(sub(p[2], p[0]), sub(p[1], p[0])));
                // Seen from the front, 25 degrees from above.
                let q = p.map(|p| {
                    let (a, b) = (0.8 * p[0] + 0.6 * p[2], -0.6 * p[0] + 0.8 * p[2]);
                    [col as f32 * 120.0 + 60.0 + a * 95.0,
                     row as f32 * 120.0 + 92.0 - (0.906 * p[1] - 0.423 * b) * 95.0,
                     -(0.423 * p[1] + 0.906 * b)]
                });
                let l = 60.0 + 150.0 * dot(n, sun).max(0.0) + 25.0 * n[1];
                let area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]);
                for y in 0..h {
                    for x in col as usize * 120..(col as usize + 1) * 120 {
                        let e = |a: usize, b: usize| ((q[b][0] - q[a][0]) * (y as f32 - q[a][1])
                            - (x as f32 - q[a][0]) * (q[b][1] - q[a][1])) / area;
                        let (u, v, s) = (e(1, 2), e(2, 0), e(0, 1));
                        if u >= 0.0 && v >= 0.0 && s >= 0.0 {
                            let z = u * q[0][2] + v * q[1][2] + s * q[2][2];
                            if z < deep[y * w + x] {
                                deep[y * w + x] = z;
                                px[y * w + x] = [l, l * 0.95, l * 0.88].map(|v| v.min(255.0) as u8);
                            }
                        }
                    }
                }
            }
        }
    }
    eye::save(&out, w, px.as_flattened());
}

/// The three roots of a symmetric matrix, from small to large (Jacobi).
fn roots(mut a: [[f32; 3]; 3]) -> [f32; 3] {
    for _ in 0..12 {
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if a[p][q].abs() < 1e-12 {
                continue;
            }
            let t = 0.5 * (2.0 * a[p][q]).atan2(a[q][q] - a[p][p]);
            let (s, c) = t.sin_cos();
            for k in 0..3 {
                let (x, y) = (a[k][p], a[k][q]);
                (a[k][p], a[k][q]) = (c * x - s * y, s * x + c * y);
            }
            for k in 0..3 {
                let (x, y) = (a[p][k], a[q][k]);
                (a[p][k], a[q][k]) = (c * x - s * y, s * x + c * y);
            }
        }
    }
    let mut r = [a[0][0], a[1][1], a[2][2]];
    r.sort_by(f32::total_cmp);
    r
}
