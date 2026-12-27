//! The few vector types that the game's animation uses, in place of glam,
//! so that the test needs no package.
use std::ops::*;
macro_rules! vector { ($n:ident, $($f:ident)+) => {
    #[derive(Clone, Copy, Debug, PartialEq, Default)]
    pub struct $n { $(pub $f: f32),+ }
    impl $n {
        pub const ZERO: $n = $n { $($f: 0.0),+ };
        pub const fn new($($f: f32),+) -> $n { $n { $($f),+ } }
        pub fn dot(self, o: $n) -> f32 { 0.0 $(+ self.$f * o.$f)+ }
        pub fn is_finite(self) -> bool { self.dot(self).is_finite() }
        pub fn length_squared(self) -> f32 { self.dot(self) }
        pub fn length(self) -> f32 { self.dot(self).sqrt() }
        pub fn distance(self, o: $n) -> f32 { (self - o).length() }
        pub fn normalize(self) -> $n { self / self.length() }
        pub fn normalize_or(self, o: $n) -> $n { let l = self.length(); if l > 1e-12 { self / l } else { o } }
        pub fn normalize_or_zero(self) -> $n { self.normalize_or($n::ZERO) }
        pub fn clamp_length_max(self, m: f32) -> $n { let l = self.length(); if l > m { self * (m / l) } else { self } }
        pub fn lerp(self, o: $n, k: f32) -> $n { self + (o - self) * k }
    }
    impl std::fmt::Display for $n { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{self:?}") } }
    impl Add for $n { type Output = $n; fn add(self, o: $n) -> $n { $n { $($f: self.$f + o.$f),+ } } }
    impl Sub for $n { type Output = $n; fn sub(self, o: $n) -> $n { $n { $($f: self.$f - o.$f),+ } } }
    impl Neg for $n { type Output = $n; fn neg(self) -> $n { $n { $($f: -self.$f),+ } } }
    impl Mul<f32> for $n { type Output = $n; fn mul(self, k: f32) -> $n { $n { $($f: self.$f * k),+ } } }
    impl Mul<$n> for f32 { type Output = $n; fn mul(self, v: $n) -> $n { v * self } }
    impl Div<f32> for $n { type Output = $n; fn div(self, k: f32) -> $n { $n { $($f: self.$f / k),+ } } }
    impl AddAssign for $n { fn add_assign(&mut self, o: $n) { *self = *self + o; } }
    impl SubAssign for $n { fn sub_assign(&mut self, o: $n) { *self = *self - o; } }
    impl MulAssign<f32> for $n { fn mul_assign(&mut self, k: f32) { *self = *self * k; } }
}; }
vector!(Vec2, x y);
vector!(Vec3, x y z);
impl Vec2 { pub const X: Vec2 = Vec2::new(1.0, 0.0); pub const Y: Vec2 = Vec2::new(0.0, 1.0); pub fn extend(self, z: f32) -> Vec3 { Vec3::new(self.x, self.y, z) } }
impl Vec3 {
    pub const X: Vec3 = Vec3::new(1.0, 0.0, 0.0);
    pub const Y: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    pub const Z: Vec3 = Vec3::new(0.0, 0.0, 1.0);
    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl std::fmt::Display for Quat { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{self:?}") } }
impl Quat {
    pub const IDENTITY: Quat = Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
    pub fn from_axis_angle(a: Vec3, t: f32) -> Quat { let (s, c) = (t / 2.0).sin_cos(); Quat { x: a.x * s, y: a.y * s, z: a.z * s, w: c } }
    pub fn from_rotation_x(t: f32) -> Quat { Quat::from_axis_angle(Vec3::X, t) }
    pub fn from_rotation_y(t: f32) -> Quat { Quat::from_axis_angle(Vec3::Y, t) }
    pub fn from_rotation_z(t: f32) -> Quat { Quat::from_axis_angle(Vec3::Z, t) }
    pub fn from_rotation_arc(a: Vec3, b: Vec3) -> Quat {
        let d = a.dot(b);
        if d > 1.0 - 1e-6 { return Quat::IDENTITY; }
        if d < -1.0 + 1e-6 {
            let n = if a.x.abs() < 0.7 { Vec3::X } else { Vec3::Y };
            return Quat::from_axis_angle(a.cross(n).normalize(), std::f32::consts::PI);
        }
        let c = a.cross(b);
        Quat { x: c.x, y: c.y, z: c.z, w: 1.0 + d }.normalize()
    }
    pub fn from_mat3a(m: &Mat3) -> Quat {
        let (a, b, c) = (m.x_axis, m.y_axis, m.z_axis);
        let t = a.x + b.y + c.z;
        let q = if t > 0.0 {
            let s = (t + 1.0).sqrt() * 2.0;
            Quat { w: s / 4.0, x: (b.z - c.y) / s, y: (c.x - a.z) / s, z: (a.y - b.x) / s }
        } else if a.x > b.y && a.x > c.z {
            let s = (1.0 + a.x - b.y - c.z).sqrt() * 2.0;
            Quat { w: (b.z - c.y) / s, x: s / 4.0, y: (b.x + a.y) / s, z: (c.x + a.z) / s }
        } else if b.y > c.z {
            let s = (1.0 + b.y - a.x - c.z).sqrt() * 2.0;
            Quat { w: (c.x - a.z) / s, x: (b.x + a.y) / s, y: s / 4.0, z: (c.y + b.z) / s }
        } else {
            let s = (1.0 + c.z - a.x - b.y).sqrt() * 2.0;
            Quat { w: (a.y - b.x) / s, x: (c.x + a.z) / s, y: (c.y + b.z) / s, z: s / 4.0 }
        };
        q.normalize()
    }
    pub fn dot(self, o: Quat) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w }
    pub fn scale(self, k: f32) -> Quat { Quat { x: self.x * k, y: self.y * k, z: self.z * k, w: self.w * k } }
    pub fn normalize(self) -> Quat { self.scale(1.0 / self.dot(self).sqrt()) }
    pub fn inverse(self) -> Quat { Quat { x: -self.x, y: -self.y, z: -self.z, w: self.w } }
    pub fn is_finite(self) -> bool { self.dot(self).is_finite() }
    pub fn angle_between(self, o: Quat) -> f32 { self.dot(o).abs().min(1.0).acos() * 2.0 }
    pub fn slerp(self, o: Quat, k: f32) -> Quat {
        let mut d = self.dot(o);
        let o = if d < 0.0 { d = -d; o.scale(-1.0) } else { o };
        let (a, b) = if d > 0.9995 { (1.0 - k, k) } else {
            let t = d.acos();
            (((1.0 - k) * t).sin() / t.sin(), (k * t).sin() / t.sin())
        };
        let (p, q) = (self.scale(a), o.scale(b));
        Quat { x: p.x + q.x, y: p.y + q.y, z: p.z + q.z, w: p.w + q.w }.normalize()
    }
}
impl Mul for Quat { type Output = Quat; fn mul(self, b: Quat) -> Quat { let a = self; Quat {
    w: a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z, x: a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
    y: a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x, z: a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w } } }
impl Mul<Vec3> for Quat { type Output = Vec3; fn mul(self, v: Vec3) -> Vec3 {
    let u = Vec3::new(self.x, self.y, self.z); let t = u.cross(v) * 2.0; v + t * self.w + u.cross(t) } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 { pub x_axis: Vec3, pub y_axis: Vec3, pub z_axis: Vec3 }
impl Mat3 {
    pub const IDENTITY: Mat3 = Mat3::from_cols(Vec3::X, Vec3::Y, Vec3::Z);
    pub const fn from_cols(x_axis: Vec3, y_axis: Vec3, z_axis: Vec3) -> Mat3 { Mat3 { x_axis, y_axis, z_axis } }
    pub fn from_quat(q: Quat) -> Mat3 { Mat3::from_cols(q * Vec3::X, q * Vec3::Y, q * Vec3::Z) }
    pub fn from_diagonal(d: Vec3) -> Mat3 { Mat3::from_cols(Vec3::X * d.x, Vec3::Y * d.y, Vec3::Z * d.z) }
    pub fn inverse(self) -> Mat3 {
        let (a, b, c) = (self.x_axis, self.y_axis, self.z_axis);
        let (p, q, r) = (b.cross(c), c.cross(a), a.cross(b));
        let k = 1.0 / a.dot(p);
        Mat3::from_cols(Vec3::new(p.x, q.x, r.x) * k, Vec3::new(p.y, q.y, r.y) * k, Vec3::new(p.z, q.z, r.z) * k)
    }
}
impl Mul<Vec3> for Mat3 { type Output = Vec3; fn mul(self, v: Vec3) -> Vec3 { self.x_axis * v.x + self.y_axis * v.y + self.z_axis * v.z } }
impl Mul for Mat3 { type Output = Mat3; fn mul(self, o: Mat3) -> Mat3 { Mat3::from_cols(self * o.x_axis, self * o.y_axis, self * o.z_axis) } }
impl Mul<f32> for Mat3 { type Output = Mat3; fn mul(self, k: f32) -> Mat3 { Mat3::from_cols(self.x_axis * k, self.y_axis * k, self.z_axis * k) } }
impl Add for Mat3 { type Output = Mat3; fn add(self, o: Mat3) -> Mat3 { Mat3::from_cols(self.x_axis + o.x_axis, self.y_axis + o.y_axis, self.z_axis + o.z_axis) } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine3A { pub matrix3: Mat3, pub translation: Vec3 }
impl Affine3A {
    pub const IDENTITY: Affine3A = Affine3A { matrix3: Mat3::IDENTITY, translation: Vec3::ZERO };
    pub fn is_finite(&self) -> bool { let m = self.matrix3; [m.x_axis, m.y_axis, m.z_axis, self.translation].iter().all(|v| v.is_finite()) }
    pub fn from_mat3(matrix3: Mat3) -> Affine3A { Affine3A { matrix3, translation: Vec3::ZERO } }
    pub fn from_mat3_translation(matrix3: Mat3, translation: Vec3) -> Affine3A { Affine3A { matrix3, translation } }
    pub fn from_translation(translation: Vec3) -> Affine3A { Affine3A { matrix3: Mat3::IDENTITY, translation } }
    pub fn transform_point3(&self, v: Vec3) -> Vec3 { self.matrix3 * v + self.translation }
    pub fn inverse(&self) -> Affine3A { let m = self.matrix3.inverse(); Affine3A { matrix3: m, translation: -(m * self.translation) } }
}
impl Mul for Affine3A { type Output = Affine3A; fn mul(self, o: Affine3A) -> Affine3A { Affine3A { matrix3: self.matrix3 * o.matrix3, translation: self.transform_point3(o.translation) } } }
