//! The Sporefen: terrain, water, the town of Glimmercap, mushrooms, collision and spawn points.
use crate::meshgen::*;
use crate::util::*;
use macroquad::prelude::*;
use std::f32::consts::TAU;

pub const HALF: f32 = 200.0;
pub const CELL: f32 = 2.5;
pub const N: usize = 160;
pub const HOLLOW: Vec2 = Vec2::new(0.0, -150.0);
pub const PERCH: Vec2 = Vec2::new(-26.0, -16.0);
pub const PERCH_Y: f32 = 6.0;
pub const FONT: Vec2 = Vec2::new(0.0, 13.0);
pub const SPOT_ELDER: Vec2 = Vec2::new(4.6, 10.5);
pub const SPOT_TAILOR: Vec2 = Vec2::new(-11.0, 15.0);
pub const SPOT_VENDOR: Vec2 = Vec2::new(11.0, 15.0);
pub const SPOT_ENCHANTER: Vec2 = Vec2::new(15.0, -4.0);
pub const HUTS: [(f32, f32, f32); 6] = [(22.0, -18.0, 3.4), (30.0, 2.0, 3.0), (24.0, 22.0, 3.6), (-24.0, 22.0, 3.2), (-31.0, 4.0, 3.5), (4.0, -28.0, 3.8)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Zone {
    Town,
    Bog,
    Grove,
    Hollow,
}

impl Zone {
    pub fn name(self) -> &'static str {
        match self {
            Zone::Town => "Glimmercap",
            Zone::Bog => "The Drowned Bog",
            Zone::Grove => "Emberglow Grove",
            Zone::Hollow => "Mirejaw's Hollow",
        }
    }
}

pub fn zone_at(x: f32, z: f32) -> Zone {
    if (x * x + z * z).sqrt() < 52.0 {
        Zone::Town
    } else if vec2(x, z).distance(HOLLOW) < 58.0 {
        Zone::Hollow
    } else if x > 30.0 && x > z.abs() * 0.6 {
        Zone::Grove
    } else {
        Zone::Bog
    }
}

pub struct Chunk {
    pub mesh: Mesh,
    pub center: Vec3,
    pub radius: f32,
    pub far: f32,
}

pub struct Glow {
    pub pos: Vec3,
    pub col: Color,
    pub size: f32,
}

/// Walkable surface above the terrain: a rotated rectangle (optionally sloped) or a disc.
pub struct Platform {
    pub c: Vec2,
    pub hx: f32,
    pub hz: f32,
    pub yaw: f32,
    pub y0: f32,
    pub y1: f32,
    pub round: bool,
}

impl Platform {
    fn height_at(&self, x: f32, z: f32) -> Option<f32> {
        let d = vec2(x, z) - self.c;
        if self.round {
            return (d.length() <= self.hx).then_some(self.y0);
        }
        let (s, c) = self.yaw.sin_cos();
        let lz = d.x * s + d.y * c;
        let lx = d.x * c - d.y * s;
        (lx.abs() <= self.hx && lz.abs() <= self.hz).then(|| self.y0 + (self.y1 - self.y0) * (lz + self.hz) / (2.0 * self.hz))
    }
}

pub struct Spawn {
    pub pos: Vec2,
    pub kind: usize,
    pub level: u32,
}

pub struct World {
    heights: Vec<f32>,
    pub chunks: Vec<Chunk>,
    pub water: Mesh,
    pub colliders: Vec<(Vec2, f32)>,
    /// Things the camera may not enter: centre, radius, top height.
    pub blockers: Vec<(Vec2, f32, f32)>,
    pub platforms: Vec<Platform>,
    pub glows: Vec<Glow>,
    pub spawns: Vec<Spawn>,
    pub map_tex: Texture2D,
}

fn raw_height(x: f32, z: f32) -> f32 {
    let n = fbm(x * 0.011 + 50.0, z * 0.011 + 50.0, 5, 7);
    let mut h = (n - 0.47) * 15.0;
    h += (fbm(x * 0.06, z * 0.06, 3, 91) - 0.5) * 1.4;
    // the grove sits higher and drier, the bog lower
    h += 1.6 * smooth(40.0, 100.0, x) - 0.7 * smooth(-30.0, -110.0, x);
    let d = (x * x + z * z).sqrt();
    // town island
    let t = 1.0 - smooth(30.0, 54.0, d);
    h = h * (1.0 - t) + (1.0 + (vnoise(x * 0.2, z * 0.2, 3) - 0.5) * 0.25) * t;
    // causeway north to the hollow
    let cw = (1.0 - smooth(3.0, 9.0, (x - (z * 0.05).sin() * 6.0).abs())) * smooth(-40.0, -55.0, z) * (1.0 - smooth(-112.0, -122.0, z));
    h = h.max(0.55) * cw + h * (1.0 - cw);
    // hollow: flat basin inside a ridge with a gap facing the town
    let p = vec2(x, z) - HOLLOW;
    let dh = p.length();
    let basin = 1.0 - smooth(26.0, 40.0, dh);
    h = h * (1.0 - basin) + 0.6 * basin;
    let gap = smooth(0.55, 0.3, p.x.atan2(p.y).abs());
    h += 6.5 * smooth(36.0, 44.0, dh) * (1.0 - smooth(46.0, 58.0, dh)) * (1.0 - gap);
    // world edge sinks into open water
    let e = smooth(168.0, 198.0, x.abs().max(z.abs()));
    (h * (1.0 - e) - 5.0 * e).max(-5.0)
}

impl World {
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let fx = ((x + HALF) / CELL).clamp(0.0, N as f32 - 0.001);
        let fz = ((z + HALF) / CELL).clamp(0.0, N as f32 - 0.001);
        let (ix, iz) = (fx as usize, fz as usize);
        let (tx, tz) = (fx - ix as f32, fz - iz as f32);
        let g = |i: usize, j: usize| self.heights[j * (N + 1) + i];
        let a = g(ix, iz) + (g(ix + 1, iz) - g(ix, iz)) * tx;
        let b = g(ix, iz + 1) + (g(ix + 1, iz + 1) - g(ix, iz + 1)) * tx;
        a + (b - a) * tz
    }

    /// Height something standing at (x,z) with feet at `cur_y` rests on. Wading floor is capped so deep water means swimming.
    pub fn ground_at(&self, x: f32, z: f32, cur_y: f32) -> f32 {
        let mut best = self.height(x, z).max(-1.15);
        for p in &self.platforms {
            if let Some(h) = p.height_at(x, z) {
                if h <= cur_y + 0.9 && h > best {
                    best = h;
                }
            }
        }
        best
    }

    /// Push a circle out of static colliders.
    pub fn collide(&self, pos: &mut Vec3, r: f32) {
        for &(c, cr) in &self.colliders {
            let d = vec2(pos.x, pos.z) - c;
            let min = r + cr;
            if d.x.abs() < min && d.y.abs() < min {
                let len = d.length();
                if len < min && len > 1e-4 && (pos.y < 5.0 || c == PERCH || c == Vec2::ZERO) {
                    let push = d / len * (min - len);
                    pos.x += push.x;
                    pos.z += push.y;
                }
            }
        }
        pos.x = pos.x.clamp(-HALF + 6.0, HALF - 6.0);
        pos.z = pos.z.clamp(-HALF + 6.0, HALF - 6.0);
    }

    /// How far a camera can pull back from `focus` along `-look` before it enters a stem or a hut.
    pub fn cam_clear(&self, focus: Vec3, look: Vec3, dist: f32) -> f32 {
        let mut t = 0.5;
        while t < dist {
            let p = focus - look * t;
            let q = vec2(p.x, p.z);
            if self.blockers.iter().any(|&(c, r, top)| p.y < top && (q - c).length_squared() < r * r) {
                return (t - 0.35).max(0.6);
            }
            t += 0.2;
        }
        dist
    }

    pub fn draw_opaque(&self, cam: Vec3, fwd: Vec3) {
        for c in &self.chunks {
            let d = c.center - cam;
            if d.length() - c.radius > c.far || d.dot(fwd) < -c.radius {
                continue;
            }
            draw_mesh(&c.mesh);
        }
    }

    pub fn generate() -> World {
        let mut rng = Rng::new(20261204);
        let side = N + 1;
        let mut heights = vec![0.0; side * side];
        for iz in 0..side {
            for ix in 0..side {
                heights[iz * side + ix] = raw_height(-HALF + ix as f32 * CELL, -HALF + iz as f32 * CELL);
            }
        }
        let mut w = World {
            heights,
            chunks: vec![],
            water: Mesh { vertices: vec![], indices: vec![], texture: None },
            colliders: vec![],
            blockers: vec![],
            platforms: vec![],
            glows: vec![],
            spawns: vec![],
            map_tex: Texture2D::empty(),
        };

        // ---- prop buckets (50 m grid) for distance culling
        const B: usize = 8;
        let mut buckets: Vec<Batcher> = (0..B * B).map(|_| Batcher::default()).collect();
        let bucket_of = |p: Vec3| -> usize {
            let bx = (((p.x + HALF) / 50.0) as usize).min(B - 1);
            let bz = (((p.z + HALF) / 50.0) as usize).min(B - 1);
            bz * B + bx
        };
        // terrain glow bake: (pos, radius, colour, strength)
        let mut bakes: Vec<(Vec2, f32, Color, f32)> = vec![];
        let mut giants: Vec<Chunk> = vec![];
        let mut big_spots: Vec<(Vec2, f32)> = vec![];

        // ---- Glimmercap
        let mut town = MB::new();
        let ground = |w: &World, x: f32, z: f32| vec3(x, w.height(x, z), z);
        {
            // the Elder Cap
            let pal = ShroomPal {
                stem_lo: col(52, 62, 86),
                stem_hi: col(184, 204, 214),
                top: col(52, 62, 148),
                top2: col(104, 128, 206),
                under: col(70, 196, 206),
                spot: col(190, 250, 255),
                glow: 0.7,
            };
            let mut mb = MB::new();
            let top = mushroom(&mut mb, &mut rng, ground(&w, 0.0, 0.0), 27.0, 21.0, &pal, 22, 16);
            w.glows.push(Glow { pos: top - Vec3::Y * 3.0, col: pal.under, size: 30.0 });
            bakes.push((Vec2::ZERO, 34.0, pal.under, 0.5));
            w.colliders.push((Vec2::ZERO, 3.9));
            w.blockers.push((Vec2::ZERO, 5.2, 40.0));
            giants.push(Chunk { mesh: mb.mesh(), center: vec3(0.0, 15.0, 0.0), radius: 34.0, far: 400.0 });
        }
        for (k, &(x, z, r)) in HUTS.iter().enumerate() {
            let pal = if k % 2 == 0 { pal_grove(&mut rng) } else { pal_bog(&mut rng) };
            let yaw = (-x).atan2(-z);
            hut(&mut town, &mut rng, ground(&w, x, z), yaw, r, 3.2, &pal);
            w.colliders.push((vec2(x, z), r + 0.2));
            w.blockers.push((vec2(x, z), r + 0.3, 6.5));
            w.glows.push(Glow { pos: vec3(x, 3.4, z), col: pal.under, size: r * 2.4 });
            bakes.push((vec2(x, z), r * 3.2, col(255, 180, 90), 0.4));
        }
        font(&mut town, ground(&w, FONT.x, FONT.y), 2.6);
        w.colliders.push((FONT, 2.9));
        w.glows.push(Glow { pos: vec3(FONT.x, 2.2, FONT.y), col: col(110, 240, 250), size: 5.0 });
        bakes.push((FONT, 9.0, col(110, 240, 250), 0.7));
        // stalls face the font
        for (s, c1, c2) in [(SPOT_TAILOR, col(170, 70, 130), col(230, 200, 220)), (SPOT_VENDOR, col(60, 120, 150), col(220, 210, 170))] {
            let yaw = (FONT.x - s.x).atan2(FONT.y - 2.0 - s.y);
            let back = vec2(yaw.sin(), yaw.cos()) * -0.2;
            stall(&mut town, ground(&w, s.x + back.x, s.y + back.y), yaw, c1, c2);
            w.colliders.push((s + vec2(yaw.sin(), yaw.cos()) * 0.75, 1.0));
            barrel(&mut town, ground(&w, s.x - yaw.cos() * 2.4, s.y + yaw.sin() * 2.4), 1.0);
            barrel(&mut town, ground(&w, s.x - yaw.cos() * 3.1, s.y + yaw.sin() * 2.9), 0.8);
        }
        // enchanter's table
        {
            let p = ground(&w, SPOT_ENCHANTER.x + 1.8, SPOT_ENCHANTER.y);
            town.cuboid(Mat4::from_translation(p + Vec3::Y * 0.45), vec3(0.55, 0.45, 0.9), col(70, 62, 96), 0.0);
            town.cuboid(Mat4::from_translation(p + Vec3::Y * 0.95), vec3(0.7, 0.06, 1.05), col(110, 100, 150), 0.0);
            town.ellipsoid(p + Vec3::Y * 1.45, vec3(0.2, 0.42, 0.2), col(170, 90, 255), col(240, 200, 255), 1.0, 6, Mat4::IDENTITY);
            w.colliders.push((vec2(p.x, p.z), 1.0));
            w.glows.push(Glow { pos: p + Vec3::Y * 1.5, col: col(180, 110, 255), size: 2.6 });
            bakes.push((vec2(p.x, p.z), 6.0, col(180, 110, 255), 0.6));
        }
        // plaza lamps
        for k in 0..6 {
            let a = k as f32 / 6.0 * TAU + 0.5;
            let (x, z) = (a.cos() * 17.5, a.sin() * 17.5);
            let c = if k % 2 == 0 { col(255, 190, 110) } else { col(120, 240, 230) };
            let p = lamp(&mut town, ground(&w, x, z), 3.4, c);
            w.glows.push(Glow { pos: p, col: c, size: 2.2 });
            bakes.push((vec2(x, z), 7.0, c, 0.5));
            w.colliders.push((vec2(x, z), 0.2));
        }
        // south pier
        deck(&mut town, vec3(0.0, 1.35, 47.0), 2.3, 14.0, 0.0, -4.0);
        w.platforms.push(Platform { c: vec2(0.0, 47.0), hx: 2.3, hz: 14.0, yaw: 0.0, y0: 1.35, y1: 1.35, round: false });
        for z in [36.0, 46.0, 56.0] {
            for x in [-2.2f32, 2.2] {
                let c = col(120, 240, 230);
                let p = lamp(&mut town, vec3(x, 1.35, z), 2.6, c);
                w.glows.push(Glow { pos: p, col: c, size: 1.8 });
            }
        }
        // the Mage's Perch: your home, a deck wrapped round a tall cap
        {
            let pal = pal_bog(&mut rng);
            let base = ground(&w, PERCH.x, PERCH.y);
            let mut mb = MB::new();
            let top = mushroom(&mut mb, &mut rng, base, 15.0, 9.5, &pal, 16, 9);
            giants.push(Chunk { mesh: mb.mesh(), center: base + Vec3::Y * 8.0, radius: 18.0, far: 400.0 });
            w.glows.push(Glow { pos: top - Vec3::Y * 1.5, col: pal.under, size: 13.0 });
            bakes.push((PERCH, 14.0, pal.under, 0.5));
            w.colliders.push((PERCH, 1.7));
            w.blockers.push((PERCH, 2.4, 22.0));
            // disc deck from plank wedges
            let c = vec3(PERCH.x, PERCH_Y, PERCH.y);
            for k in 0..20 {
                let a0 = k as f32 / 20.0 * TAU;
                let a1 = (k + 1) as f32 / 20.0 * TAU;
                let shade = 0.8 + 0.2 * hash2(k, 3, 9);
                let (i0, i1) = (vec3(a0.cos(), 0.0, a0.sin()), vec3(a1.cos(), 0.0, a1.sin()));
                town.slab([c + i0 * 1.2, c + i0 * 5.2, c + i1 * 5.2, c + i1 * 1.2], 0.18, scalec(col(128, 96, 80), shade), 0.0);
                if k % 2 == 0 && k != 2 {
                    let p = c + i0 * 5.05;
                    town.cuboid(Mat4::from_translation(p + Vec3::Y * 0.5), vec3(0.06, 0.55, 0.06), col(74, 56, 52), 0.0);
                    town.cuboid(Mat4::from_translation(c + i0 * 4.2 - Vec3::Y * 2.2), vec3(0.09, 2.2, 0.09), col(74, 56, 52), 0.0);
                }
            }
            w.platforms.push(Platform { c: PERCH, hx: 5.2, hz: 5.2, yaw: 0.0, y0: PERCH_Y, y1: PERCH_Y, round: true });
            // furniture: bedroll, desk, lantern
            town.cuboid(Mat4::from_translation(c + vec3(2.6, 0.12, -2.2)) * Mat4::from_rotation_y(0.6), vec3(0.5, 0.12, 1.0), col(120, 60, 110), 0.0);
            town.cuboid(Mat4::from_translation(c + vec3(-2.6, 0.45, 2.4)), vec3(0.7, 0.45, 0.4), col(100, 74, 60), 0.0);
            town.ellipsoid(c + vec3(-2.6, 1.1, 2.4), vec3(0.16, 0.2, 0.16), col(120, 200, 255), WHITE, 1.0, 6, Mat4::IDENTITY);
            let lp = lamp(&mut town, c + vec3(4.4, 0.0, -2.2), 2.4, col(255, 190, 110));
            w.glows.push(Glow { pos: lp, col: col(255, 190, 110), size: 2.0 });
            // ramp down to the plaza
            let start = ground(&w, -8.0, -5.0) - Vec3::Y * 0.1;
            let dir = (PERCH - vec2(start.x, start.z)).normalize();
            let end2 = PERCH - dir * 4.6;
            let end = vec3(end2.x, PERCH_Y, end2.y);
            ramp(&mut town, start, end, 1.2);
            let mid = (start + end) * 0.5;
            let len = vec2(end.x - start.x, end.z - start.z).length();
            w.platforms.push(Platform { c: vec2(mid.x, mid.z), hx: 1.2, hz: len * 0.5, yaw: dir.x.atan2(dir.y), y0: start.y, y1: end.y, round: false });
        }
        // a few handsome caps round the town edge
        for &(x, z, h, r) in &[(31.0f32, -22.0f32, 9.0f32, 5.0f32), (-36.0, 12.0, 11.0, 6.0), (15.0, 33.0, 7.0, 4.0), (-14.0, 33.0, 8.0, 4.5), (39.0, 12.0, 12.0, 6.5), (-12.0, -34.0, 10.0, 5.5), (16.0, -38.0, 13.0, 7.0)] {
            let pal = if x > 0.0 { pal_grove(&mut rng) } else { pal_bog(&mut rng) };
            let base = ground(&w, x, z);
            let top = mushroom(&mut town, &mut rng, base, h, r, &pal, 14, 6);
            w.glows.push(Glow { pos: top - Vec3::Y * r * 0.2, col: pal.under, size: r * 1.5 });
            bakes.push((vec2(x, z), r * 1.7 + 2.0, pal.under, 0.6));
            w.colliders.push((vec2(x, z), r * 0.14 + 0.25));
            w.blockers.push((vec2(x, z), r * 0.2 + 0.5, base.y + h));
            big_spots.push((vec2(x, z), r));
        }
        buckets[bucket_of(vec3(-10.0, 0.0, -10.0))].add(&town);

        // ---- wild mushrooms
        let pal_for = |rng: &mut Rng, x: f32, z: f32| match zone_at(x, z) {
            Zone::Grove => pal_grove(rng),
            Zone::Hollow => pal_hollow(rng),
            _ => {
                // bleed some grove colour into the east bog
                if x > 0.0 && rng.chance(0.25) { pal_grove(rng) } else { pal_bog(rng) }
            }
        };
        let free = |w: &World, x: f32, z: f32, min_h: f32| -> bool {
            let d = (x * x + z * z).sqrt();
            d > 46.0 && vec2(x, z).distance(HOLLOW) > 23.0 && w.height(x, z) > min_h && x.abs() < 188.0 && z.abs() < 188.0
        };
        // giants
        let mut placed = 0;
        let mut tries = 0;
        while placed < 46 && tries < 4000 {
            tries += 1;
            let (x, z) = (rng.range(-185.0, 185.0), rng.range(-185.0, 185.0));
            if !free(&w, x, z, -1.4) || big_spots.iter().any(|&(p, r)| p.distance(vec2(x, z)) < r + 16.0) {
                continue;
            }
            let grove = zone_at(x, z) == Zone::Grove;
            let h = rng.range(16.0, if grove { 40.0 } else { 32.0 });
            let r = h * rng.range(0.32, 0.52);
            let pal = pal_for(&mut rng, x, z);
            let base = ground(&w, x, z);
            let mut mb = MB::new();
            let top = mushroom(&mut mb, &mut rng, base, h, r, &pal, 16, 10);
            giants.push(Chunk { mesh: mb.mesh(), center: base + Vec3::Y * h * 0.6, radius: h * 0.7 + r, far: 400.0 });
            w.glows.push(Glow { pos: top - Vec3::Y * r * 0.18, col: pal.under, size: r * 1.5 });
            bakes.push((vec2(x, z), r * 1.6 + 3.0, pal.under, 0.6));
            w.colliders.push((vec2(x, z), r * 0.14 + h * 0.016 + 0.2));
            w.blockers.push((vec2(x, z), r * 0.2 + h * 0.024 + 0.5, base.y + h));
            big_spots.push((vec2(x, z), r));
            placed += 1;
        }
        // mid-size
        placed = 0;
        tries = 0;
        while placed < 150 && tries < 8000 {
            tries += 1;
            let (x, z) = (rng.range(-188.0, 188.0), rng.range(-188.0, 188.0));
            if !free(&w, x, z, -0.9) || big_spots.iter().any(|&(p, r)| p.distance(vec2(x, z)) < r * 0.5 + 3.0) {
                continue;
            }
            let h = rng.range(4.0, 13.0);
            let r = h * rng.range(0.35, 0.6);
            let pal = pal_for(&mut rng, x, z);
            let base = ground(&w, x, z);
            let mut mb = MB::new();
            let top = mushroom(&mut mb, &mut rng, base, h, r, &pal, 11, 4);
            buckets[bucket_of(base)].add(&mb);
            w.glows.push(Glow { pos: top - Vec3::Y * r * 0.15, col: pal.under, size: r * 1.4 });
            bakes.push((vec2(x, z), r * 1.7 + 2.0, pal.under, 0.6));
            w.colliders.push((vec2(x, z), r * 0.13 + 0.25));
            w.blockers.push((vec2(x, z), r * 0.19 + 0.5, base.y + h));
            big_spots.push((vec2(x, z), r));
            placed += 1;
        }
        // small clusters, reeds, bulbs, rocks (these may crowd into the town edge too)
        for _ in 0..520 {
            let (x, z) = (rng.range(-190.0, 190.0), rng.range(-190.0, 190.0));
            let d = (x * x + z * z).sqrt();
            if d < 33.0 || w.height(x, z) < -0.5 || vec2(x, z).distance(HOLLOW) < 20.0 || (x.abs() < 4.0 && z > 30.0 && z < 62.0) {
                continue;
            }
            let pal = pal_for(&mut rng, x, z);
            let mut mb = MB::new();
            let n = 1 + rng.int(4);
            for _ in 0..n {
                let (ox, oz) = (x + rng.range(-1.6, 1.6), z + rng.range(-1.6, 1.6));
                let h = rng.range(0.4, 2.4);
                let r = h * rng.range(0.4, 0.75);
                mushroom(&mut mb, &mut rng, ground(&w, ox, oz), h, r, &pal, 7, 0);
            }
            bakes.push((vec2(x, z), 3.5, pal.under, 0.35));
            buckets[bucket_of(vec3(x, 0.0, z))].add(&mb);
        }
        for _ in 0..900 {
            let (x, z) = (rng.range(-192.0, 192.0), rng.range(-192.0, 192.0));
            let h = w.height(x, z);
            let d = (x * x + z * z).sqrt();
            if !(-0.9..0.7).contains(&h) || d < 30.0 || (x.abs() < 4.0 && z > 30.0 && z < 62.0) {
                continue;
            }
            let mut mb = MB::new();
            let (rn, rh) = (5 + rng.int(6), rng.range(1.2, 2.6));
            reeds(&mut mb, &mut rng, vec3(x, h.max(0.0), z), rn, rh);
            buckets[bucket_of(vec3(x, 0.0, z))].add(&mb);
        }
        for _ in 0..260 {
            let (x, z) = (rng.range(-190.0, 190.0), rng.range(-190.0, 190.0));
            let h = w.height(x, z);
            let d = (x * x + z * z).sqrt();
            if h < -0.7 || d < 24.0 || (d < 46.0 && HUTS.iter().any(|&(hx, hz, r)| vec2(hx, hz).distance(vec2(x, z)) < r + 1.5)) {
                continue;
            }
            let c = pal_for(&mut rng, x, z).under;
            let mut mb = MB::new();
            let bh = rng.range(0.9, 2.2);
            let p = glowbulb(&mut mb, &mut rng, vec3(x, h.max(0.0), z), bh, c);
            buckets[bucket_of(p)].add(&mb);
            w.glows.push(Glow { pos: p, col: c, size: 0.9 });
            bakes.push((vec2(x, z), 4.0, c, 0.45));
        }
        for _ in 0..170 {
            let (x, z) = (rng.range(-190.0, 190.0), rng.range(-190.0, 190.0));
            let d = (x * x + z * z).sqrt();
            let near_hollow = vec2(x, z).distance(HOLLOW) < 60.0;
            if d < 40.0 || (w.height(x, z) < -1.5 && !near_hollow) {
                continue;
            }
            let r = rng.range(0.4, if near_hollow { 2.6 } else { 1.6 });
            let mut mb = MB::new();
            rock(&mut mb, &mut rng, ground(&w, x, z) + Vec3::Y * r * 0.15, r);
            buckets[bucket_of(vec3(x, 0.0, z))].add(&mb);
            if r > 0.8 {
                w.colliders.push((vec2(x, z), r * 0.85));
            }
        }

        // ---- terrain with baked glow
        let mut acc = vec![(0.0f32, 0.0f32, 0.0f32, 0.0f32); side * side];
        for &(p, r, c, s) in &bakes {
            let ix0 = (((p.x - r + HALF) / CELL).floor().max(0.0)) as usize;
            let ix1 = (((p.x + r + HALF) / CELL).ceil().min(N as f32)) as usize;
            let iz0 = (((p.y - r + HALF) / CELL).floor().max(0.0)) as usize;
            let iz1 = (((p.y + r + HALF) / CELL).ceil().min(N as f32)) as usize;
            for iz in iz0..=iz1 {
                for ix in ix0..=ix1 {
                    let q = vec2(-HALF + ix as f32 * CELL, -HALF + iz as f32 * CELL);
                    let f = (1.0 - q.distance(p) / r).max(0.0);
                    let k = f * f * s;
                    let a = &mut acc[iz * side + ix];
                    a.0 += c.r * k;
                    a.1 += c.g * k;
                    a.2 += c.b * k;
                    a.3 += k;
                }
            }
        }
        let hs = w.heights.clone();
        let hgt = |ix: usize, iz: usize| hs[iz.min(N) * side + ix.min(N)];
        const CH: usize = 16;
        for cz in 0..N / CH {
            for cx in 0..N / CH {
                let mut mb = MB::new();
                for jz in 0..=CH {
                    for jx in 0..=CH {
                        let (ix, iz) = (cx * CH + jx, cz * CH + jz);
                        let (x, z) = (-HALF + ix as f32 * CELL, -HALF + iz as f32 * CELL);
                        let h = hgt(ix, iz);
                        let n = vec3(hgt(ix.saturating_sub(1), iz) - hgt(ix + 1, iz), 2.0 * CELL, hgt(ix, iz.saturating_sub(1)) - hgt(ix, iz + 1)).normalize();
                        let nz = vnoise(x * 0.13, z * 0.13, 17);
                        let zone = zone_at(x, z);
                        let land = match zone {
                            Zone::Town => mixc(col(96, 88, 92), col(52, 92, 88), smooth(18.0, 34.0, (x * x + z * z).sqrt()) * 0.8 + nz * 0.25),
                            Zone::Grove => mixc(col(62, 62, 92), col(84, 100, 82), nz),
                            Zone::Hollow => mixc(col(40, 46, 42), col(64, 62, 50), nz),
                            Zone::Bog => mixc(col(36, 80, 82), col(60, 104, 84), nz),
                        };
                        let mut c = if h < 0.0 {
                            mixc(col(46, 62, 66), col(18, 24, 40), smooth(0.0, -3.0, h))
                        } else {
                            mixc(col(50, 64, 62), land, smooth(0.1, 0.7, h))
                        };
                        if n.y < 0.86 {
                            c = mixc(col(54, 56, 76), c, smooth(0.7, 0.86, n.y));
                        }
                        let a = acc[iz * side + ix];
                        let mut e = 0.0;
                        if a.3 > 0.001 {
                            let k = (a.3 * 0.75).min(0.6) * if h < 0.0 { 0.75 } else { 1.0 };
                            c = mixc(c, Color::new(a.0 / a.3, a.1 / a.3, a.2 / a.3, 1.0), k * 0.75);
                            e = k * 0.6;
                        }
                        mb.push(vec3(x, h, z), n, c, e);
                    }
                }
                for jz in 0..CH {
                    for jx in 0..CH {
                        let a = (jz * (CH + 1) + jx) as u16;
                        let b = a + 1;
                        let c = a + (CH + 1) as u16;
                        let d = c + 1;
                        mb.i.extend([a, c, b, b, c, d]);
                    }
                }
                let ctr = vec3(-HALF + (cx * CH + CH / 2) as f32 * CELL, 0.0, -HALF + (cz * CH + CH / 2) as f32 * CELL);
                w.chunks.push(Chunk { mesh: mb.mesh(), center: ctr, radius: 32.0, far: 330.0 });
            }
        }
        for (k, b) in buckets.into_iter().enumerate() {
            let ctr = vec3(-HALF + (k % B) as f32 * 50.0 + 25.0, 4.0, -HALF + (k / B) as f32 * 50.0 + 25.0);
            for mesh in b.finish() {
                w.chunks.push(Chunk { mesh, center: ctr, radius: 48.0, far: 210.0 });
            }
        }
        w.chunks.extend(giants);

        // ---- water
        let mut wm = MB::new();
        wm.water = true;
        let s = 1400.0;
        wm.quad([vec3(-s, 0.0, -s), vec3(s, 0.0, -s), vec3(s, 0.0, s), vec3(-s, 0.0, s)], Vec3::Y, Color::new(0.07, 0.22, 0.28, 0.8), 0.0);
        w.water = wm.mesh();

        // ---- spawns
        let spawn = |w: &mut World, rng: &mut Rng, kind: usize, count: usize, ok: &dyn Fn(f32, f32, f32) -> Option<u32>| {
            let (mut n, mut t) = (0, 0);
            while n < count && t < 6000 {
                t += 1;
                let (x, z) = (rng.range(-180.0, 180.0), rng.range(-180.0, 180.0));
                let h = w.height(x, z);
                if w.spawns.iter().any(|s| s.pos.distance(vec2(x, z)) < 11.0) {
                    continue;
                }
                if let Some(level) = ok(x, z, h) {
                    w.spawns.push(Spawn { pos: vec2(x, z), kind, level });
                    n += 1;
                }
            }
        };
        let town_d = |x: f32, z: f32| (x * x + z * z).sqrt();
        spawn(&mut w, &mut rng, 0, 24, &|x, z, h| {
            let d = town_d(x, z);
            (zone_at(x, z) == Zone::Bog && (62.0..150.0).contains(&d) && h > -0.9 && z > -95.0).then(|| 1 + ((d - 60.0) / 24.0) as u32)
        });
        spawn(&mut w, &mut rng, 1, 16, &|x, z, _| {
            let d = town_d(x, z);
            (zone_at(x, z) != Zone::Hollow && (75.0..175.0).contains(&d) && z > -110.0).then(|| 3 + ((d - 75.0) / 30.0) as u32)
        });
        spawn(&mut w, &mut rng, 2, 13, &|x, z, h| (zone_at(x, z) == Zone::Grove && x > 70.0 && h > -1.0).then(|| 6 + ((x - 70.0) / 30.0) as u32));
        spawn(&mut w, &mut rng, 0, 7, &|x, z, h| {
            let d = vec2(x, z).distance(HOLLOW);
            ((20.0..34.0).contains(&d) && h > 0.0).then_some(9 + (x.abs() as u32 % 2))
        });
        w.spawns.push(Spawn { pos: HOLLOW, kind: 3, level: 12 });

        // ---- map texture
        let size = 256u16;
        let mut img = Image::gen_image_color(size, size, BLACK);
        for py in 0..size as u32 {
            for px in 0..size as u32 {
                let (x, z) = (-HALF + (px as f32 + 0.5) / size as f32 * 2.0 * HALF, -HALF + (py as f32 + 0.5) / size as f32 * 2.0 * HALF);
                let h = w.height(x, z);
                let mut c = if h < 0.0 {
                    mixc(col(40, 110, 124), col(14, 40, 62), smooth(0.0, -3.5, h))
                } else {
                    let base = match zone_at(x, z) {
                        Zone::Town => col(150, 140, 130),
                        Zone::Grove => col(120, 86, 130),
                        Zone::Hollow => col(70, 84, 60),
                        Zone::Bog => col(52, 124, 110),
                    };
                    scalec(base, 0.75 + h * 0.06)
                };
                for &(p, r) in &big_spots {
                    if p.distance(vec2(x, z)) < r * 0.6 {
                        c = mixc(c, col(150, 230, 240), 0.55);
                    }
                }
                img.set_pixel(px, py, c);
            }
        }
        w.map_tex = Texture2D::from_image(&img);
        w.map_tex.set_filter(FilterMode::Linear);
        w
    }
}
