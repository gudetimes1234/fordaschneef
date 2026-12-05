//! Marsh creatures: models made of parts and the poses that animate them.
use crate::meshgen::*;
use crate::util::*;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

pub struct EKind {
    pub name: &'static str,
    pub hp: f32,
    pub hp_lvl: f32,
    pub dmg: f32,
    pub dmg_lvl: f32,
    pub speed: f32,
    pub aggro: f32,
    pub range: f32,
    pub atk_cd: f32,
    pub radius: f32,
    pub height: f32,
    pub fly: f32,
}

pub const LURKER: usize = 0;
pub const BAT: usize = 1;
pub const STRIDER: usize = 2;
pub const GIANT: usize = 3;
pub const SHROOMLING: usize = 4;

pub const EKINDS: [EKind; 4] = [
    EKind { name: "Bog Lurker", hp: 38.0, hp_lvl: 16.0, dmg: 5.0, dmg_lvl: 1.8, speed: 4.2, aggro: 11.0, range: 1.9, atk_cd: 1.9, radius: 0.6, height: 1.9, fly: 0.0 },
    EKind { name: "Spore Bat", hp: 26.0, hp_lvl: 11.0, dmg: 4.0, dmg_lvl: 1.5, speed: 6.4, aggro: 13.0, range: 1.7, atk_cd: 1.4, radius: 0.5, height: 2.9, fly: 2.0 },
    EKind { name: "Marsh Strider", hp: 70.0, hp_lvl: 22.0, dmg: 8.0, dmg_lvl: 2.2, speed: 3.6, aggro: 12.0, range: 2.8, atk_cd: 2.3, radius: 1.0, height: 5.4, fly: 0.0 },
    EKind { name: "Old Mirejaw", hp: 1500.0, hp_lvl: 0.0, dmg: 14.0, dmg_lvl: 1.6, speed: 3.1, aggro: 27.0, range: 4.6, atk_cd: 2.6, radius: 2.2, height: 8.2, fly: 0.0 },
];

#[derive(Clone, Copy, Default)]
pub struct CAnim {
    pub t: f32,
    pub walk: f32,
    pub amt: f32,
    pub attack: f32,
    pub dead: f32,
    pub flash: f32,
}

pub fn build(kind: usize) -> Vec<MB> {
    let id = Mat4::IDENTITY;
    let mut rng = Rng::new(kind as u64 + 40);
    match kind {
        LURKER => {
            let (lo, hi) = (col(34, 50, 44), col(78, 104, 72));
            let mut b = MB::new();
            let z = |y: f32, r: f32, dz: f32, c: Color| Ring { c: vec3(0.0, y, dz), r, col: c, e: 0.0 };
            b.tube(&[z(0.36, 0.0, 0.0, lo), z(0.42, 0.42, 0.0, lo), z(0.8, 0.52, 0.0, mixc(lo, hi, 0.4)), z(1.15, 0.44, 0.06, hi), z(1.4, 0.33, 0.2, hi), z(1.56, 0.2, 0.26, mixc(lo, hi, 0.5)), z(1.62, 0.0, 0.26, lo)], 10, id, 0.07, 1.0);
            for sx in [-1.0f32, 1.0] {
                b.ellipsoid(vec3(0.13 * sx, 1.44, 0.5), Vec3::splat(0.065), col(255, 220, 70), col(255, 250, 180), 1.0, 6, id);
            }
            b.cuboid(Mat4::from_translation(vec3(0.0, 1.27, 0.5)), vec3(0.2, 0.035, 0.06), col(20, 12, 16), 0.0);
            for k in 0..4 {
                let y = 1.5 - k as f32 * 0.25;
                let zb = 0.02 - 0.2 - k as f32 * 0.06;
                b.tri(vec3(-0.07, y, zb), vec3(0.07, y, zb), vec3(0.0, y + 0.22, zb - 0.26), col(70, 210, 190), 0.6);
            }
            let pal = pal_bog(&mut rng);
            mushroom(&mut b, &mut rng, vec3(0.25, 1.2, -0.25), 0.3, 0.2, &pal, 6, 0);
            mushroom(&mut b, &mut rng, vec3(-0.2, 1.3, -0.2), 0.22, 0.15, &pal, 6, 0);
            let mut parts = vec![b];
            for _ in 0..2 {
                let mut a = MB::new();
                a.limb(vec3(0.0, 0.0, 0.0), vec3(0.0, -0.72, 0.1), 0.12, 0.08, hi, lo, 0.0, 6, id);
                for c in [-0.06f32, 0.0, 0.06] {
                    a.limb(vec3(c, -0.7, 0.1), vec3(c * 1.5, -0.9, 0.22), 0.03, 0.005, col(220, 220, 190), col(240, 240, 220), 0.0, 4, id);
                }
                parts.push(a);
            }
            for _ in 0..2 {
                let mut l = MB::new();
                l.limb(vec3(0.0, 0.05, 0.0), vec3(0.0, -0.4, 0.0), 0.15, 0.11, lo, lo, 0.0, 6, id);
                l.ellipsoid(vec3(0.0, -0.4, 0.08), vec3(0.14, 0.07, 0.22), lo, hi, 0.0, 6, id);
                parts.push(l);
            }
            parts
        }
        BAT => {
            let (lo, hi) = (col(60, 36, 70), col(132, 84, 140));
            let mut b = MB::new();
            b.ellipsoid(Vec3::ZERO, vec3(0.22, 0.2, 0.4), lo, hi, 0.0, 8, id);
            b.ellipsoid(vec3(0.0, 0.06, 0.38), vec3(0.16, 0.15, 0.17), lo, hi, 0.0, 8, id);
            for sx in [-1.0f32, 1.0] {
                b.ellipsoid(vec3(0.075 * sx, 0.1, 0.52), Vec3::splat(0.035), col(255, 120, 90), col(255, 220, 180), 1.0, 5, id);
                b.tri(vec3(0.06 * sx, 0.16, 0.36), vec3(0.16 * sx, 0.16, 0.34), vec3(0.15 * sx, 0.42, 0.3), hi, 0.0);
            }
            b.limb(vec3(0.0, 0.0, -0.35), vec3(0.0, -0.25, -0.85), 0.07, 0.03, lo, hi, 0.0, 5, id);
            b.ellipsoid(vec3(0.0, -0.3, -0.92), vec3(0.13, 0.16, 0.13), col(255, 170, 70), col(255, 240, 180), 1.0, 7, id);
            let mut parts = vec![b];
            for sx in [-1.0f32, 1.0] {
                let mut w = MB::new();
                let p = |x: f32, y: f32, z: f32| vec3(x * sx, y, z);
                let (m1, m2) = (col(96, 52, 108), col(190, 110, 170));
                let pts = [p(0.0, 0.0, 0.2), p(0.75, 0.08, 0.32), p(1.2, 0.1, 0.0), p(0.85, 0.02, -0.42), p(0.5, 0.0, -0.5), p(0.0, 0.0, -0.22)];
                for k in 1..pts.len() - 1 {
                    w.tri(pts[0], pts[k], pts[k + 1], if k % 2 == 0 { m1 } else { mixc(m1, m2, 0.35) }, 0.08);
                }
                for k in 1..4 {
                    w.limb(pts[0], pts[k], 0.025, 0.008, lo, m2, 0.0, 4, id);
                }
                parts.push(w);
            }
            parts
        }
        STRIDER => {
            let (lo, hi) = (col(52, 70, 104), col(140, 164, 186));
            let mut b = MB::new();
            b.ellipsoid(Vec3::ZERO, vec3(0.75, 0.55, 0.95), lo, hi, 0.0, 12, id);
            b.ellipsoid(vec3(0.0, -0.3, 0.85), vec3(0.3, 0.26, 0.36), lo, hi, 0.0, 8, id);
            for sx in [-1.0f32, 1.0] {
                b.ellipsoid(vec3(0.17 * sx, -0.26, 1.14), Vec3::splat(0.07), col(120, 255, 240), WHITE, 1.0, 6, id);
                for k in 0..5 {
                    let z = -0.6 + k as f32 * 0.3;
                    let x = (1.0 - (z / 0.95) * (z / 0.95)).max(0.0).sqrt() * 0.74;
                    b.ellipsoid(vec3(x * sx, 0.05, z), Vec3::splat(0.06), col(90, 230, 240), WHITE, 0.9, 5, id);
                }
            }
            b.sway = 0.05;
            for k in 0..6 {
                let a = k as f32 / 6.0 * TAU;
                let p = vec3(a.cos() * 0.35, -0.45, a.sin() * 0.45);
                b.limb(p, p + vec3(a.cos() * 0.1, -1.1 - 0.3 * (k % 2) as f32, a.sin() * 0.1), 0.05, 0.012, lo, col(110, 220, 230), 0.25, 4, id);
            }
            b.sway = 0.0;
            let mut parts = vec![b];
            for _ in 0..3 {
                let mut l = MB::new();
                l.limb(vec3(0.3, 0.0, 0.0), vec3(1.35, 0.55, 0.0), 0.13, 0.1, lo, hi, 0.0, 6, id);
                l.ellipsoid(vec3(1.35, 0.55, 0.0), Vec3::splat(0.14), lo, hi, 0.0, 6, id);
                l.limb(vec3(1.35, 0.55, 0.0), vec3(1.95, -4.3, 0.0), 0.1, 0.045, hi, lo, 0.0, 6, id);
                parts.push(l);
            }
            parts
        }
        GIANT => {
            let (lo, hi) = (col(36, 50, 38), col(92, 112, 70));
            let mut b = MB::new();
            let z = |y: f32, r: f32, dz: f32, c: Color| Ring { c: vec3(0.0, y, dz), r, col: c, e: 0.0 };
            b.tube(&[z(2.5, 0.0, 0.0, lo), z(2.7, 1.3, 0.0, lo), z(4.0, 1.75, 0.1, mixc(lo, hi, 0.4)), z(5.4, 1.95, 0.0, hi), z(6.2, 1.15, 0.2, hi), z(6.9, 0.75, 0.45, mixc(lo, hi, 0.6)), z(7.4, 0.5, 0.5, lo), z(7.55, 0.0, 0.5, lo)], 14, Mat4::from_scale(vec3(1.0, 1.0, 0.8)), 0.09, 2.0);
            for sx in [-1.0f32, 1.0] {
                b.ellipsoid(vec3(0.3 * sx, 6.95, 1.0), Vec3::splat(0.15), col(255, 120, 40), col(255, 230, 150), 1.0, 7, id);
            }
            b.cuboid(Mat4::from_translation(vec3(0.0, 6.45, 0.98)), vec3(0.5, 0.1, 0.12), col(16, 10, 10), 0.0);
            for (x, y, zz) in [(0.5f32, 4.3f32, 1.38f32), (-0.6, 3.8, 1.35), (0.1, 5.0, 1.48), (-0.3, 3.2, 1.22)] {
                b.ellipsoid(vec3(x, y, zz), vec3(0.2, 0.3, 0.1), col(170, 255, 80), WHITE, 0.9, 6, id);
            }
            let pal = pal_hollow(&mut rng);
            for (x, zz, h, r) in [(1.5f32, -0.3f32, 2.0f32, 1.2f32), (-1.4, -0.5, 1.5, 0.9), (0.3, -1.0, 2.6, 1.5), (-0.6, -0.3, 1.0, 0.6)] {
                mushroom(&mut b, &mut rng, vec3(x, 5.5, zz), h, r, &pal, 9, 2);
            }
            let mut parts = vec![b];
            for sx in [-1.0f32, 1.0] {
                let mut a = MB::new();
                a.limb(Vec3::ZERO, vec3(0.35 * sx, -3.5, 0.2), 0.6, 0.45, hi, lo, 0.0, 9, id);
                a.ellipsoid(vec3(0.35 * sx, -3.8, 0.25), vec3(0.62, 0.66, 0.62), lo, hi, 0.0, 8, id);
                parts.push(a);
            }
            for _ in 0..2 {
                let mut l = MB::new();
                l.limb(vec3(0.0, 0.2, 0.0), vec3(0.0, -2.7, 0.0), 0.75, 0.6, mixc(lo, hi, 0.3), lo, 0.0, 9, id);
                l.ellipsoid(vec3(0.0, -2.65, 0.3), vec3(0.72, 0.36, 1.0), lo, hi, 0.0, 8, id);
                parts.push(l);
            }
            parts
        }
        _ => {
            let pal = ShroomPal { stem_lo: col(190, 200, 180), stem_hi: col(236, 240, 220), top: col(40, 150, 120), top2: col(120, 230, 170), under: col(150, 255, 170), spot: col(230, 255, 220), glow: 0.8 };
            let mut b = MB::new();
            mushroom(&mut b, &mut rng, vec3(0.0, 0.18, 0.0), 0.45, 0.36, &pal, 9, 4);
            for sx in [-1.0f32, 1.0] {
                b.ellipsoid(vec3(0.07 * sx, 0.5, 0.1), Vec3::splat(0.035), col(20, 20, 30), col(20, 20, 30), 0.0, 5, id);
            }
            let mut parts = vec![b];
            for _ in 0..2 {
                let mut l = MB::new();
                l.ellipsoid(vec3(0.0, -0.12, 0.04), vec3(0.07, 0.07, 0.11), col(190, 200, 180), col(236, 240, 220), 0.0, 6, id);
                parts.push(l);
            }
            parts
        }
    }
}

pub fn draw(parts: &[MB], kind: usize, pos: Vec3, yaw: f32, scale: f32, a: &CAnim, batch: &mut DynBatch) {
    let mut root = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw);
    let swing = a.walk.sin() * a.amt;
    match kind {
        LURKER => {
            if a.dead > 0.0 {
                root = root * Mat4::from_translation(vec3(0.0, -0.25 * a.dead, 0.0)) * Mat4::from_rotation_z(a.dead * PI * 0.5);
            }
            root = root * Mat4::from_scale(Vec3::splat(scale));
            let bob = Mat4::from_translation(vec3(0.0, (a.walk * 2.0).sin().abs() * 0.05 * a.amt, 0.0)) * Mat4::from_rotation_x(0.12 + a.attack * 0.3);
            batch.emit_flash(&parts[0], root * bob, a.flash);
            for (i, sx) in [(1usize, -1.0f32), (2, 1.0)] {
                let ang = swing * 0.6 * sx - a.attack * 1.9;
                batch.emit_flash(&parts[i], root * Mat4::from_translation(vec3(0.47 * sx, 1.05, 0.08)) * Mat4::from_rotation_z(0.2 * sx) * Mat4::from_rotation_x(ang), a.flash);
                batch.emit_flash(&parts[i + 2], root * Mat4::from_translation(vec3(0.22 * sx, 0.42, 0.0)) * Mat4::from_rotation_x(-swing * 0.7 * sx), a.flash);
            }
        }
        BAT => {
            let drop = a.dead * EKINDS[BAT].fly;
            root = root * Mat4::from_translation(vec3(0.0, EKINDS[BAT].fly - drop + (a.t * 2.3).sin() * 0.18 * (1.0 - a.dead), 0.0)) * Mat4::from_rotation_z(a.dead * 2.4) * Mat4::from_scale(Vec3::splat(scale));
            batch.emit_flash(&parts[0], root * Mat4::from_rotation_x(-a.attack * 0.6), a.flash);
            let flap = (a.t * 13.0).sin() * 0.65 * (1.0 - a.dead) + 0.15;
            batch.emit_flash(&parts[1], root * Mat4::from_translation(vec3(-0.15, 0.05, 0.0)) * Mat4::from_rotation_z(-flap), a.flash);
            batch.emit_flash(&parts[2], root * Mat4::from_translation(vec3(0.15, 0.05, 0.0)) * Mat4::from_rotation_z(flap), a.flash);
        }
        STRIDER => {
            let h = 4.3 * (1.0 - a.dead * 0.8);
            root = root * Mat4::from_scale(Vec3::splat(scale)) * Mat4::from_translation(vec3(0.0, h + (a.walk * 2.0).sin() * 0.1 * a.amt, 0.0));
            batch.emit_flash(&parts[0], root * Mat4::from_rotation_x(a.attack * 0.7) * Mat4::from_rotation_z(a.dead * 0.5), a.flash);
            for k in 0..3 {
                let ph = k as f32 * TAU / 3.0;
                let lift = (a.walk + ph).sin() * 0.11 * a.amt + a.dead * 0.75;
                let step = (a.walk + ph).cos() * 0.16 * a.amt;
                batch.emit_flash(&parts[k + 1], root * Mat4::from_rotation_y(ph + PI / 6.0 + step) * Mat4::from_rotation_z(lift), a.flash);
            }
        }
        GIANT => {
            if a.dead > 0.0 {
                root = root * Mat4::from_translation(vec3(0.0, -1.2 * a.dead, 0.0)) * Mat4::from_rotation_x(a.dead * PI * 0.47);
            }
            root = root * Mat4::from_scale(Vec3::splat(scale));
            let bob = Mat4::from_translation(vec3(0.0, (a.walk * 2.0).sin().abs() * 0.12 * a.amt, 0.0)) * Mat4::from_rotation_x(0.08 + a.attack * 0.25);
            batch.emit_flash(&parts[0], root * bob, a.flash);
            for (i, sx) in [(1usize, -1.0f32), (2, 1.0)] {
                let ang = swing * 0.35 * sx - a.attack * 2.5;
                batch.emit_flash(&parts[i], root * bob * Mat4::from_translation(vec3(2.05 * sx, 5.3, 0.0)) * Mat4::from_rotation_z(0.12 * sx) * Mat4::from_rotation_x(ang), a.flash);
                batch.emit_flash(&parts[i + 2], root * Mat4::from_translation(vec3(0.78 * sx, 2.8, 0.0)) * Mat4::from_rotation_x(-swing * 0.4 * sx), a.flash);
            }
        }
        _ => {
            let hop = (a.walk * 2.0).sin().abs() * 0.16 * a.amt + (a.t * 3.0).sin().abs() * 0.03;
            root = root * Mat4::from_scale(Vec3::splat(scale)) * Mat4::from_translation(vec3(0.0, hop, 0.0));
            batch.emit_flash(&parts[0], root * Mat4::from_rotation_x(a.attack * 0.6), a.flash);
            batch.emit_flash(&parts[1], root * Mat4::from_translation(vec3(-0.1, 0.18, 0.0)) * Mat4::from_rotation_x(swing), a.flash);
            batch.emit_flash(&parts[2], root * Mat4::from_translation(vec3(0.1, 0.18, 0.0)) * Mat4::from_rotation_x(-swing), a.flash);
        }
    }
}
