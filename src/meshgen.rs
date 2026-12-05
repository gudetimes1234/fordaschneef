//! Procedural mesh building: a small mesh builder plus every static prop in the marsh.
use crate::util::*;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

pub const MAX_V: usize = 14_000;
pub const MAX_I: usize = 80_000;

#[derive(Clone, Copy)]
pub struct Ring {
    pub c: Vec3,
    pub r: f32,
    pub col: Color,
    pub e: f32,
}

pub fn ring(y: f32, r: f32, col: Color, e: f32) -> Ring {
    Ring { c: vec3(0.0, y, 0.0), r, col, e }
}

/// Mesh builder. `sway` is stamped on every vertex pushed while it is set.
#[derive(Default, Clone)]
pub struct MB {
    pub v: Vec<Vertex>,
    pub i: Vec<u16>,
    pub sway: f32,
    pub water: bool,
}

impl MB {
    pub fn new() -> MB {
        MB::default()
    }

    pub fn push(&mut self, p: Vec3, n: Vec3, c: Color, e: f32) -> u16 {
        self.v.push(Vertex {
            position: p,
            uv: vec2(if self.water { 1.0 } else { 0.0 }, self.sway),
            color: c.into(),
            normal: n.extend(e),
        });
        (self.v.len() - 1) as u16
    }

    pub fn tri(&mut self, p0: Vec3, p1: Vec3, p2: Vec3, c: Color, e: f32) {
        let mut n = (p1 - p0).cross(p2 - p0).normalize_or_zero();
        if n.y < 0.0 {
            n = -n;
        }
        let a = self.push(p0, n, c, e);
        let b = self.push(p1, n, c, e);
        let d = self.push(p2, n, c, e);
        self.i.extend([a, b, d]);
    }

    /// Flat quad with an explicit normal.
    pub fn quad(&mut self, p: [Vec3; 4], n: Vec3, c: Color, e: f32) {
        let a = self.push(p[0], n, c, e);
        let b = self.push(p[1], n, c, e);
        let d = self.push(p[2], n, c, e);
        let f = self.push(p[3], n, c, e);
        self.i.extend([a, b, d, a, d, f]);
    }

    /// Surface of revolution through `rings` (trace profiles bottom -> out -> top so normals face out).
    pub fn tube(&mut self, rings: &[Ring], segs: usize, m: Mat4, wob: f32, phase: f32) {
        let base = self.v.len();
        let n = rings.len();
        for (i, rg) in rings.iter().enumerate() {
            let p = &rings[i.saturating_sub(1)];
            let q = &rings[(i + 1).min(n - 1)];
            let dy = q.c.y - p.c.y;
            let dr = q.r - p.r;
            for j in 0..=segs {
                let a = j as f32 / segs as f32 * TAU;
                let (s, c) = a.sin_cos();
                let w = 1.0 + wob * ((a * 3.0 + phase).sin() * 0.6 + (a * 5.0 + phase * 1.7).sin() * 0.4);
                let pos = rg.c + vec3(c * rg.r * w, 0.0, s * rg.r * w);
                let mut nn = vec3(c * dy, -dr, s * dy);
                if nn.length_squared() < 1e-9 {
                    nn = Vec3::Y;
                }
                self.push(m.transform_point3(pos), m.transform_vector3(nn).normalize_or_zero(), rg.col, rg.e);
            }
        }
        for i in 0..n - 1 {
            for j in 0..segs {
                let a = (base + i * (segs + 1) + j) as u16;
                let b = a + 1;
                let c = a + (segs + 1) as u16;
                let d = c + 1;
                self.i.extend([a, c, b, b, c, d]);
            }
        }
    }

    pub fn ellipsoid(&mut self, center: Vec3, radii: Vec3, lo: Color, hi: Color, e: f32, segs: usize, m: Mat4) {
        let rn = (segs / 2).max(3);
        let rings: Vec<Ring> = (0..=rn)
            .map(|k| {
                let t = k as f32 / rn as f32;
                ring(-(t * PI).cos(), (t * PI).sin(), mixc(lo, hi, t), e)
            })
            .collect();
        self.tube(&rings, segs, m * Mat4::from_translation(center) * Mat4::from_scale(radii), 0.0, 0.0);
    }

    /// Tapered tube between two arbitrary points.
    pub fn limb(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, ca: Color, cb: Color, e: f32, segs: usize, m: Mat4) {
        let d = b - a;
        let len = d.length().max(1e-4);
        let rot = Quat::from_rotation_arc(Vec3::Y, d / len);
        let rings = [ring(0.0, 0.0, ca, e), ring(0.0, ra, ca, e), ring(len * 0.5, (ra + rb) * 0.5, mixc(ca, cb, 0.5), e), ring(len, rb, cb, e), ring(len, 0.0, cb, e)];
        self.tube(&rings, segs, m * Mat4::from_translation(a) * Mat4::from_quat(rot), 0.0, 0.0);
    }

    pub fn cuboid(&mut self, m: Mat4, half: Vec3, c: Color, e: f32) {
        let h = half;
        let faces: [(Vec3, Vec3, Vec3); 6] = [
            (Vec3::X, Vec3::Y, Vec3::Z),
            (-Vec3::X, Vec3::Z, Vec3::Y),
            (Vec3::Y, Vec3::Z, Vec3::X),
            (-Vec3::Y, Vec3::X, Vec3::Z),
            (Vec3::Z, Vec3::X, Vec3::Y),
            (-Vec3::Z, Vec3::Y, Vec3::X),
        ];
        for (n, u, v) in faces {
            let ctr = n * h;
            let (uu, vv) = (u * h, v * h);
            let nn = m.transform_vector3(n).normalize_or_zero();
            let shade = scalec(c, 0.82 + 0.18 * n.y.max(0.0));
            let p = [ctr - uu - vv, ctr + uu - vv, ctr + uu + vv, ctr - uu + vv].map(|q| m.transform_point3(q));
            self.quad(p, nn, shade, e);
        }
    }

    /// Slab under four top corners (decks, ramps, canopies).
    pub fn slab(&mut self, top: [Vec3; 4], thick: f32, c: Color, e: f32) {
        let n = (top[1] - top[0]).cross(top[3] - top[0]).normalize_or_zero();
        let n = if n.y < 0.0 { -n } else { n };
        let bot = top.map(|p| p - Vec3::Y * thick);
        self.quad(top, n, c, e);
        self.quad(bot, -n, scalec(c, 0.5), e);
        for k in 0..4 {
            let (a, b) = (k, (k + 1) % 4);
            let side = (top[b] - top[a]).cross(Vec3::Y).normalize_or_zero();
            self.quad([top[a], top[b], bot[b], bot[a]], side, scalec(c, 0.7), e);
        }
    }

    pub fn append(&mut self, o: &MB, m: Mat4) {
        let base = self.v.len() as u16;
        for v in &o.v {
            let n = m.transform_vector3(v.normal.truncate()).normalize_or_zero();
            self.v.push(Vertex { position: m.transform_point3(v.position), uv: v.uv, color: v.color, normal: n.extend(v.normal.w) });
        }
        self.i.extend(o.i.iter().map(|i| i + base));
    }

    pub fn append_raw(&mut self, o: &MB) {
        let base = self.v.len() as u16;
        self.v.extend_from_slice(&o.v);
        self.i.extend(o.i.iter().map(|i| i + base));
    }

    pub fn mesh(self) -> Mesh {
        Mesh { vertices: self.v, indices: self.i, texture: None }
    }
}

/// Collects static geometry into draw-call-sized meshes.
#[derive(Default)]
pub struct Batcher {
    pub done: Vec<MB>,
    pub cur: MB,
}

impl Batcher {
    pub fn add(&mut self, o: &MB) {
        if self.cur.v.len() + o.v.len() > MAX_V || self.cur.i.len() + o.i.len() > MAX_I {
            self.done.push(std::mem::take(&mut self.cur));
        }
        self.cur.append_raw(o);
    }
    pub fn finish(mut self) -> Vec<Mesh> {
        if !self.cur.v.is_empty() {
            self.done.push(std::mem::take(&mut self.cur));
        }
        self.done.into_iter().map(|m| m.mesh()).collect()
    }
}

/// Per-frame batch for animated things: parts are transformed on the CPU so they share draw calls.
pub struct DynBatch {
    pub mesh: Mesh,
}

impl DynBatch {
    pub fn new() -> DynBatch {
        DynBatch { mesh: Mesh { vertices: Vec::with_capacity(MAX_V), indices: Vec::with_capacity(MAX_I), texture: None } }
    }
    /// `flash` 0..1 washes the part toward white (hit feedback).
    pub fn emit_flash(&mut self, part: &MB, m: Mat4, flash: f32) {
        if self.mesh.vertices.len() + part.v.len() > MAX_V || self.mesh.indices.len() + part.i.len() > MAX_I {
            self.flush();
        }
        let base = self.mesh.vertices.len() as u16;
        for v in &part.v {
            let n = m.transform_vector3(v.normal.truncate()).normalize_or_zero();
            let mut color = v.color;
            if flash > 0.0 {
                for c in &mut color[..3] {
                    *c = (*c as f32 + (255.0 - *c as f32) * flash) as u8;
                }
            }
            self.mesh.vertices.push(Vertex { position: m.transform_point3(v.position), uv: v.uv, color, normal: n.extend(v.normal.w + flash * 0.5) });
        }
        self.mesh.indices.extend(part.i.iter().map(|i| i + base));
    }
    /// Camera-facing soft quad (for the additive material).
    pub fn billboard(&mut self, p: Vec3, size: f32, c: Color, right: Vec3, up: Vec3) {
        if self.mesh.vertices.len() + 4 > MAX_V || self.mesh.indices.len() + 6 > MAX_I {
            self.flush();
        }
        let base = self.mesh.vertices.len() as u16;
        let (r, u) = (right * size, up * size);
        let col: [u8; 4] = c.into();
        for (o, uv) in [(-r - u, vec2(0.0, 0.0)), (r - u, vec2(1.0, 0.0)), (r + u, vec2(1.0, 1.0)), (-r + u, vec2(0.0, 1.0))] {
            self.mesh.vertices.push(Vertex { position: p + o, uv, color: col, normal: Vec4::ZERO });
        }
        self.mesh.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    pub fn flush(&mut self) {
        if !self.mesh.vertices.is_empty() {
            draw_mesh(&self.mesh);
            self.mesh.vertices.clear();
            self.mesh.indices.clear();
        }
    }
}

// ---------------------------------------------------------------- props

#[derive(Clone, Copy)]
pub struct ShroomPal {
    pub stem_lo: Color,
    pub stem_hi: Color,
    pub top: Color,
    pub top2: Color,
    pub under: Color,
    pub spot: Color,
    pub glow: f32,
}

/// Blue-teal marsh caps with cyan gills.
pub fn pal_bog(rng: &mut Rng) -> ShroomPal {
    let t = rng.f();
    ShroomPal {
        stem_lo: col(46, 58, 78),
        stem_hi: col(150, 176, 190),
        top: mixc(col(38, 74, 128), col(64, 52, 132), t),
        top2: mixc(col(70, 130, 170), col(108, 96, 180), t),
        under: mixc(col(70, 230, 235), col(110, 180, 255), rng.f()),
        spot: col(150, 240, 255),
        glow: 0.85,
    }
}

/// Warm grove caps: violet tops, amber and rose gills.
pub fn pal_grove(rng: &mut Rng) -> ShroomPal {
    let t = rng.f();
    ShroomPal {
        stem_lo: col(66, 50, 74),
        stem_hi: col(206, 182, 170),
        top: mixc(col(112, 44, 120), col(150, 56, 70), t),
        top2: mixc(col(190, 96, 170), col(214, 132, 92), t),
        under: mixc(col(255, 176, 70), col(255, 110, 150), rng.f()),
        spot: col(255, 226, 150),
        glow: 0.9,
    }
}

/// Sickly hollow caps.
pub fn pal_hollow(rng: &mut Rng) -> ShroomPal {
    let t = rng.f();
    ShroomPal {
        stem_lo: col(30, 34, 30),
        stem_hi: col(96, 104, 84),
        top: mixc(col(44, 58, 40), col(60, 40, 62), t),
        top2: mixc(col(84, 104, 60), col(96, 70, 100), t),
        under: mixc(col(170, 255, 70), col(210, 90, 255), rng.f()),
        spot: col(200, 255, 120),
        glow: 0.8,
    }
}

/// Mushroom cap sitting on `top`. Underside glows.
pub fn cap(mb: &mut MB, rng: &mut Rng, top: Vec3, r: f32, inner_r: f32, pal: &ShroomPal, segs: usize, spots: usize) {
    let droop = r * rng.range(0.1, 0.36);
    let th = r * rng.range(0.16, 0.3);
    let rim = mixc(pal.top, pal.top2, 0.6);
    let prof = [
        (inner_r, 0.0, scalec(pal.under, 0.75), pal.glow * 0.8),
        (0.5 * r, -droop * 0.25 + 0.02 * r, pal.under, pal.glow),
        (0.93 * r, -droop, pal.under, pal.glow * 0.8),
        (r, -droop + 0.04 * r, rim, 0.12),
        (0.9 * r, -droop * 0.55 + th * 0.55, pal.top2, 0.04),
        (0.65 * r, th * 0.85 - droop * 0.15, pal.top, 0.0),
        (0.35 * r, th, mixc(pal.top, pal.top2, 0.45), 0.0),
        (0.0, th * 1.08, pal.top, 0.0),
    ];
    let rings: Vec<Ring> = prof.iter().map(|&(rr, y, c, e)| Ring { c: top + Vec3::Y * y, r: rr, col: c, e }).collect();
    mb.tube(&rings, segs, Mat4::IDENTITY, 0.05, rng.range(0.0, 6.0));
    for _ in 0..spots {
        let rr = rng.range(0.15, 0.8);
        let a = rng.range(0.0, TAU);
        let y = th * 1.02 - rr * rr * (th * 0.45 + droop * 0.9);
        let s = r * rng.range(0.05, 0.11);
        let p = top + vec3(a.cos() * rr * r, y, a.sin() * rr * r);
        mb.ellipsoid(p, vec3(s, s * 0.4, s), pal.spot, pal.spot, pal.glow * 0.9, 6, Mat4::IDENTITY);
    }
}

/// Whole mushroom. Returns the point under the cap (where the glow sits).
pub fn mushroom(mb: &mut MB, rng: &mut Rng, base: Vec3, h: f32, cap_r: f32, pal: &ShroomPal, segs: usize, spots: usize) -> Vec3 {
    let stem_r = (cap_r * 0.1 + h * 0.012).max(0.04);
    let lean = vec3(rng.range(-1.0, 1.0), 0.0, rng.range(-1.0, 1.0)) * h * 0.1;
    let n = 7;
    let rings: Vec<Ring> = (0..n)
        .map(|k| {
            let t = k as f32 / (n - 1) as f32;
            Ring {
                c: base + lean * t * t + Vec3::Y * (h * t - if k == 0 { 0.6 } else { 0.0 }),
                r: stem_r * (1.0 + 1.2 * (1.0 - t).powi(3) - 0.25 * t),
                col: mixc(pal.stem_lo, pal.stem_hi, t),
                e: 0.3 * smooth(0.7, 1.0, t) * pal.glow,
            }
        })
        .collect();
    mb.tube(&rings, segs.max(5), Mat4::IDENTITY, 0.06, rng.range(0.0, 6.0));
    let top = base + lean + Vec3::Y * h;
    cap(mb, rng, top, cap_r, stem_r * 0.75, pal, segs, spots);
    top
}

pub fn reeds(mb: &mut MB, rng: &mut Rng, base: Vec3, n: usize, h: f32) {
    let lo = col(22, 52, 54);
    let hi = col(74, 138, 120);
    for _ in 0..n {
        let a = rng.range(0.0, TAU);
        let d = rng.range(0.0, 0.6);
        let p = base + vec3(a.cos() * d, -0.2, a.sin() * d);
        let hh = h * rng.range(0.6, 1.2);
        let w = vec3(a.sin(), 0.0, -a.cos()) * 0.06;
        let tip = p + vec3(rng.range(-0.3, 0.3), hh, rng.range(-0.3, 0.3));
        let n = vec3(0.2 * a.cos(), 1.0, 0.2 * a.sin()).normalize();
        mb.sway = 0.0;
        let i0 = mb.push(p - w, n, lo, 0.0);
        let i1 = mb.push(p + w, n, lo, 0.0);
        mb.sway = 0.07 * hh;
        let i2 = mb.push(tip, n, hi, 0.05);
        mb.sway = 0.0;
        mb.i.extend([i0, i1, i2]);
    }
}

/// Thin stalk with a glowing bulb. Returns the bulb position.
pub fn glowbulb(mb: &mut MB, rng: &mut Rng, base: Vec3, h: f32, c: Color) -> Vec3 {
    let lean = vec3(rng.range(-0.25, 0.25), 0.0, rng.range(-0.25, 0.25)) * h;
    let rings = [
        Ring { c: base - Vec3::Y * 0.2, r: 0.05, col: col(40, 70, 70), e: 0.0 },
        Ring { c: base + lean * 0.4 + Vec3::Y * h * 0.6, r: 0.035, col: col(70, 110, 100), e: 0.0 },
        Ring { c: base + lean + Vec3::Y * h, r: 0.025, col: scalec(c, 0.7), e: 0.4 },
    ];
    mb.sway = 0.02 * h;
    mb.tube(&rings, 4, Mat4::IDENTITY, 0.0, 0.0);
    let top = base + lean + Vec3::Y * (h + 0.1);
    mb.ellipsoid(top, vec3(0.14, 0.2, 0.14), c, WHITE, 1.0, 6, Mat4::IDENTITY);
    mb.sway = 0.0;
    top
}

pub fn rock(mb: &mut MB, rng: &mut Rng, base: Vec3, r: f32) {
    let start = mb.v.len();
    let radii = vec3(r * rng.range(0.8, 1.3), r * rng.range(0.5, 0.9), r * rng.range(0.8, 1.3));
    mb.ellipsoid(base, radii, col(34, 36, 52), col(84, 92, 112), 0.0, 8, Mat4::from_rotation_y(rng.range(0.0, TAU)));
    let seed = rng.int(1000) as u32;
    for v in &mut mb.v[start..] {
        let p = v.position;
        let d = (vnoise(p.x * 1.3 / r + p.y, p.z * 1.3 / r - p.y, seed) - 0.5) * r * 0.5;
        v.position += v.normal.truncate() * d;
    }
}

/// Round stucco hut with a mushroom-cap roof. Door faces local +Z.
pub fn hut(mb: &mut MB, rng: &mut Rng, pos: Vec3, yaw: f32, r: f32, wall_h: f32, pal: &ShroomPal) {
    let m = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw);
    let lo = col(120, 104, 100);
    let hi = col(214, 198, 172);
    let rings = [
        ring(-1.0, r * 1.08, scalec(lo, 0.6), 0.0),
        ring(0.0, r * 1.06, lo, 0.0),
        ring(wall_h * 0.5, r, hi, 0.0),
        ring(wall_h, r * 0.94, hi, 0.0),
    ];
    mb.tube(&rings, 12, m, 0.02, 1.0);
    // door + frame
    mb.cuboid(m * Mat4::from_translation(vec3(0.0, 1.0, r * 0.99)), vec3(0.62, 1.1, 0.12), col(70, 48, 40), 0.0);
    mb.cuboid(m * Mat4::from_translation(vec3(0.0, 0.95, r * 1.02)), vec3(0.48, 0.95, 0.12), col(42, 30, 30), 0.0);
    mb.ellipsoid(vec3(0.3, 1.0, r * 1.14), Vec3::splat(0.06), col(255, 200, 90), WHITE, 1.0, 5, m);
    // round glowing windows
    for a in [-1.0f32, 1.0, 2.6] {
        let d = vec3(a.sin(), 0.0, a.cos());
        mb.ellipsoid(d * r * 0.97 + Vec3::Y * wall_h * 0.62, vec3(0.42, 0.42, 0.42), col(255, 170, 70), col(255, 226, 150), 0.95, 8, m);
    }
    let mut cm = MB::new();
    cap(&mut cm, rng, vec3(0.0, wall_h - 0.1, 0.0), r * 1.75, r * 0.5, pal, 14, 5);
    mb.append(&cm, m);
}

/// Plank deck on posts. `yaw` rotates around `c`; top surface at `c.y`.
pub fn deck(mb: &mut MB, c: Vec3, hx: f32, hz: f32, yaw: f32, post_to: f32) {
    let m = Mat4::from_translation(c) * Mat4::from_rotation_y(yaw);
    let n = ((hx * 2.0) / 0.55).ceil() as i32;
    let w = hx * 2.0 / n as f32;
    for k in 0..n {
        let x = -hx + w * (k as f32 + 0.5);
        let shade = 0.82 + 0.18 * hash2(k, (c.x * 7.0) as i32, 5);
        mb.cuboid(m * Mat4::from_translation(vec3(x, -0.08, 0.0)), vec3(w * 0.47, 0.08, hz), scalec(col(128, 96, 80), shade), 0.0);
    }
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let p = m.transform_point3(vec3(sx * (hx - 0.2), 0.0, sz * (hz - 0.2)));
        let h = (p.y - post_to).max(0.5);
        mb.cuboid(Mat4::from_translation(p - Vec3::Y * (h * 0.5 + 0.1)), vec3(0.14, h * 0.5, 0.14), col(74, 56, 52), 0.0);
    }
}

/// Sloped walkway between two points, with rope rails.
pub fn ramp(mb: &mut MB, a: Vec3, b: Vec3, half_w: f32) {
    let dir = (b - a).normalize_or_zero();
    let side = vec3(dir.z, 0.0, -dir.x).normalize_or_zero() * half_w;
    mb.slab([a - side, a + side, b + side, b - side], 0.16, col(118, 88, 74), 0.0);
    let len = (b - a).length();
    let n = (len / 2.2).ceil() as i32;
    for s in [-1.0f32, 1.0] {
        let mut prev = a + side * s + Vec3::Y * 1.0;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let p = a + (b - a) * t + side * s;
            mb.cuboid(Mat4::from_translation(p + Vec3::Y * 0.5), vec3(0.06, 0.55, 0.06), col(74, 56, 52), 0.0);
            let top = p + Vec3::Y * 1.0;
            if k > 0 {
                let mid = (prev + top) * 0.5 - Vec3::Y * 0.12;
                let rope = col(170, 150, 110);
                let t = Vec3::Y * 0.035;
                mb.quad([prev - t, mid - t, mid + t, prev + t], side.normalize_or_zero() * s, rope, 0.0);
                mb.quad([mid - t, top - t, top + t, mid + t], side.normalize_or_zero() * s, rope, 0.0);
            }
            prev = top;
        }
    }
}

/// Lamp post with a spore lantern. Returns the lantern position.
pub fn lamp(mb: &mut MB, base: Vec3, h: f32, c: Color) -> Vec3 {
    let rings = [ring(-0.5, 0.11, col(60, 46, 46), 0.0), ring(h * 0.7, 0.07, col(88, 68, 60), 0.0), ring(h, 0.05, col(88, 68, 60), 0.0)];
    mb.tube(&rings, 5, Mat4::from_translation(base), 0.0, 0.0);
    let arm = base + vec3(0.35, h, 0.0);
    mb.cuboid(Mat4::from_translation(base + vec3(0.18, h, 0.0)), vec3(0.22, 0.035, 0.035), col(88, 68, 60), 0.0);
    let p = arm - Vec3::Y * 0.3;
    mb.ellipsoid(p, vec3(0.2, 0.27, 0.2), c, WHITE, 1.0, 7, Mat4::IDENTITY);
    p
}

pub fn stall(mb: &mut MB, pos: Vec3, yaw: f32, c1: Color, c2: Color) {
    let m = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw);
    for (x, z) in [(-1.4, -0.9), (1.4, -0.9), (1.4, 0.9), (-1.4, 0.9)] {
        mb.cuboid(m * Mat4::from_translation(vec3(x, 1.2, z)), vec3(0.07, 1.3, 0.07), col(84, 62, 54), 0.0);
    }
    mb.cuboid(m * Mat4::from_translation(vec3(0.0, 0.55, 0.75)), vec3(1.45, 0.5, 0.3), col(110, 80, 64), 0.0);
    for k in 0..6 {
        let x0 = -1.6 + k as f32 * (3.2 / 6.0);
        let x1 = x0 + 3.2 / 6.0;
        let c = if k % 2 == 0 { c1 } else { c2 };
        let top = [vec3(x0, 2.75, -1.1), vec3(x1, 2.75, -1.1), vec3(x1, 2.3, 1.25), vec3(x0, 2.3, 1.25)].map(|p| m.transform_point3(p));
        mb.slab(top, 0.05, c, 0.0);
    }
    // wares
    for k in 0..4 {
        let x = -1.0 + k as f32 * 0.66;
        let cc = [col(90, 220, 230), col(255, 160, 90), col(190, 120, 255), col(140, 255, 140)][k];
        mb.ellipsoid(vec3(x, 1.2, 0.75), vec3(0.13, 0.17, 0.13), cc, WHITE, 0.8, 6, m);
    }
}

pub fn barrel(mb: &mut MB, pos: Vec3, s: f32) {
    let c = col(112, 80, 62);
    let rings = [
        ring(0.0, 0.0, c, 0.0),
        ring(0.0, 0.34 * s, c, 0.0),
        ring(0.5 * s, 0.42 * s, scalec(c, 1.15), 0.0),
        ring(1.0 * s, 0.34 * s, c, 0.0),
        ring(1.0 * s, 0.0, scalec(c, 0.7), 0.0),
    ];
    mb.tube(&rings, 8, Mat4::from_translation(pos), 0.0, 0.0);
}

/// The Sporefont: a low stone basin of glowing water.
pub fn font(mb: &mut MB, pos: Vec3, r: f32) {
    let st = col(96, 100, 124);
    let rings = [
        ring(-0.6, r * 1.1, scalec(st, 0.6), 0.0),
        ring(0.5, r * 1.05, st, 0.0),
        ring(0.7, r, scalec(st, 1.2), 0.0),
        ring(0.7, r * 0.85, scalec(st, 1.1), 0.0),
        ring(0.45, r * 0.82, col(90, 230, 240), 0.9),
        ring(0.45, 0.0, col(190, 255, 255), 1.0),
    ];
    mb.tube(&rings, 16, Mat4::from_translation(pos), 0.0, 0.0);
}
