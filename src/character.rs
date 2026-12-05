//! The humanoid: races, appearance, and a model built from parts so gear (and underwear) shows.
use crate::meshgen::*;
use crate::util::*;
use macroquad::prelude::*;
use std::f32::consts::PI;

pub struct RaceDef {
    pub name: &'static str,
    pub desc: &'static str,
    pub scale: f32,
    pub head: f32,
    pub slim: f32,
    pub skins: [(u8, u8, u8); 5],
    /// Might, Agility, Intellect, Spirit, Vitality, Luck
    pub bonus: [i32; 6],
}

pub const RACES: [RaceDef; 3] = [
    RaceDef {
        name: "Fenfolk",
        desc: "Marsh-born humans. Stubborn and lucky. +2 Luck, +1 Might, +1 Vitality.",
        scale: 1.0,
        head: 1.0,
        slim: 1.0,
        skins: [(236, 200, 170), (205, 160, 120), (150, 105, 75), (100, 70, 55), (176, 186, 178)],
        bonus: [1, 0, 0, 0, 1, 2],
    },
    RaceDef {
        name: "Sporeling",
        desc: "Small mushroom-capped folk, close to the mycelium. +3 Spirit, +2 Vitality.",
        scale: 0.74,
        head: 1.32,
        slim: 1.12,
        skins: [(232, 222, 200), (206, 176, 196), (164, 204, 194), (222, 194, 144), (146, 156, 204)],
        bonus: [0, 0, 0, 3, 2, 0],
    },
    RaceDef {
        name: "Mirekin",
        desc: "Tall, finned amphibians with eyes that glow. +3 Intellect, +2 Agility.",
        scale: 1.1,
        head: 0.96,
        slim: 0.88,
        skins: [(90, 150, 190), (70, 180, 170), (110, 120, 200), (60, 110, 130), (150, 200, 210)],
        bonus: [0, 2, 3, 0, 0, 0],
    },
];

pub const HAIR_COLS: [(u8, u8, u8); 8] = [(30, 28, 34), (92, 60, 40), (150, 70, 40), (220, 190, 120), (230, 230, 236), (60, 180, 170), (140, 90, 200), (230, 120, 170)];
pub const HAIR_STYLES: [&str; 5] = ["Bald", "Cropped", "Long", "Topknot", "Wild"];

#[derive(Clone)]
pub struct Appearance {
    pub race: usize,
    pub skin: usize,
    pub hair_style: usize,
    pub hair: usize,
}

/// What is visibly worn.
#[derive(Clone, Default)]
pub struct Look {
    pub robe: Option<Color>,
    pub hat: Option<Color>,
    pub staff: Option<Color>,
    pub boots: Option<Color>,
    pub gloves: Option<Color>,
    pub leggings: Option<Color>,
    pub undies: Option<(u8, Color)>,
}

pub struct CharModel {
    pub body: MB,
    pub skirt: MB,
    pub arms: [MB; 2],
    pub legs: [MB; 2],
    pub scale: f32,
    pub has_staff: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub walk: f32,
    pub amt: f32,
    pub cast: f32,
    pub t: f32,
    pub dead: f32,
    pub swim: f32,
}

const SHOULDER: Vec3 = Vec3::new(0.245, 1.38, 0.0);
const HIP: Vec3 = Vec3::new(0.085, 0.86, 0.0);
const TORSO: [(f32, f32); 6] = [(0.86, 0.17), (1.0, 0.155), (1.22, 0.19), (1.40, 0.2), (1.47, 0.09), (1.54, 0.065)];

pub fn build(app: &Appearance, look: &Look) -> CharModel {
    let race = &RACES[app.race % 3];
    let sk = race.skins[app.skin % 5];
    let skin = col(sk.0, sk.1, sk.2);
    let skin_d = scalec(skin, 0.8);
    let hc = HAIR_COLS[app.hair % 8];
    let hair = col(hc.0, hc.1, hc.2);
    let flat = Mat4::from_scale(vec3(race.slim, 1.0, 0.72 * race.slim));
    let id = Mat4::IDENTITY;
    let long_johns = matches!(look.undies, Some((3, _)));

    let mut body = MB::new();
    let mut skirt = MB::new();
    let mut arms = [MB::new(), MB::new()];
    let mut legs = [MB::new(), MB::new()];

    // ---- torso
    let mut rings = vec![ring(0.82, 0.0, skin_d, 0.0)];
    rings.extend(TORSO.iter().map(|&(y, r)| ring(y, r, if y > 1.1 { skin } else { skin_d }, 0.0)));
    body.tube(&rings, 12, flat, 0.0, 0.0);

    // ---- head
    let hs = race.head;
    let hc_y = 1.54 + 0.12 * hs;
    let head_c = vec3(0.0, hc_y, 0.0);
    body.ellipsoid(head_c, vec3(0.125, 0.145, 0.135) * hs, skin_d, skin, 0.0, 12, id);
    body.ellipsoid(head_c + vec3(0.0, -0.015, 0.132) * hs, Vec3::splat(0.022 * hs), skin_d, skin_d, 0.0, 5, id);
    let (eye, eye_e) = if app.race == 2 { (col(255, 230, 120), 1.0) } else { (col(24, 22, 30), 0.0) };
    for sx in [-1.0f32, 1.0] {
        body.ellipsoid(head_c + vec3(0.05 * sx, 0.02, 0.118) * hs, vec3(0.024, 0.028, 0.016) * hs, eye, eye, eye_e, 6, id);
        if app.race == 2 {
            // fins
            let a = head_c + vec3(0.115 * sx, 0.04, 0.0) * hs;
            let fin = scalec(skin, 1.25);
            body.tri(a, head_c + vec3(0.3 * sx, 0.16, -0.08) * hs, head_c + vec3(0.2 * sx, -0.06, -0.06) * hs, fin, 0.25);
            body.tri(a + Vec3::Y * 0.06 * hs, head_c + vec3(0.26 * sx, 0.28, -0.1) * hs, head_c + vec3(0.3 * sx, 0.16, -0.08) * hs, fin, 0.25);
        } else if app.race == 0 {
            body.ellipsoid(head_c + vec3(0.125 * sx, 0.0, 0.0), vec3(0.02, 0.04, 0.03), skin_d, skin, 0.0, 5, id);
        }
    }
    let crown = head_c + Vec3::Y * 0.1 * hs;
    if app.race == 1 {
        // sporelings grow their own hat; a worn hat dyes it
        let top = look.hat.unwrap_or(hair);
        let pal = ShroomPal { stem_lo: skin, stem_hi: skin, top, top2: scalec(top, 1.5), under: mixc(skin, col(255, 240, 200), 0.5), spot: col(250, 240, 220), glow: 0.35 };
        let mut rng = Rng::new(app.hair as u64 * 13 + app.skin as u64 + 5);
        cap(&mut body, &mut rng, crown - Vec3::Y * 0.02, 0.34, 0.1, &pal, 12, 5);
    } else {
        if app.hair_style > 0 {
            body.ellipsoid(head_c + vec3(0.0, 0.035, -0.022) * hs, vec3(0.134, 0.132, 0.146) * hs, scalec(hair, 0.7), hair, 0.0, 10, id);
        }
        match app.hair_style {
            2 => body.ellipsoid(head_c + vec3(0.0, -0.2, -0.1) * hs, vec3(0.115, 0.27, 0.07) * hs, scalec(hair, 0.6), hair, 0.0, 8, id),
            3 => {
                body.ellipsoid(head_c + vec3(0.0, 0.2, -0.04) * hs, Vec3::splat(0.06 * hs), hair, scalec(hair, 1.2), 0.0, 6, id);
            }
            4 => {
                for k in 0..7 {
                    let a = k as f32 * 0.9;
                    let d = vec3(a.cos() * 0.1, 0.12 + 0.03 * (k % 3) as f32, a.sin() * 0.1 - 0.02) * hs;
                    body.limb(head_c + d * 0.6, head_c + d * 1.7, 0.035 * hs, 0.005, hair, scalec(hair, 1.3), 0.0, 4, id);
                }
            }
            _ => {}
        }
        if let Some(hat) = look.hat {
            let lean = |t: f32| vec3(0.0, 0.0, -0.16 * t * t);
            let c = crown - Vec3::Y * 0.035;
            let rings = [
                Ring { c, r: 0.12, col: scalec(hat, 0.6), e: 0.0 },
                Ring { c: c + Vec3::Y * 0.01, r: 0.33, col: scalec(hat, 0.8), e: 0.0 },
                Ring { c: c + Vec3::Y * 0.03, r: 0.15, col: col(214, 176, 80), e: 0.0 },
                Ring { c: c + Vec3::Y * 0.07, r: 0.135, col: hat, e: 0.0 },
                Ring { c: c + Vec3::Y * 0.26 + lean(0.6), r: 0.085, col: hat, e: 0.0 },
                Ring { c: c + Vec3::Y * 0.42 + lean(1.0), r: 0.04, col: scalec(hat, 1.2), e: 0.0 },
                Ring { c: c + Vec3::Y * 0.47 + lean(1.25), r: 0.0, col: scalec(hat, 1.2), e: 0.0 },
            ];
            body.tube(&rings, 12, id, 0.03, 2.0);
        }
    }

    // ---- limbs (built hanging down from their pivot)
    for (i, sx) in [(0usize, -1.0f32), (1, 1.0)] {
        let arm = &mut arms[i];
        let hand = look.gloves.unwrap_or(skin);
        let arm_col = if long_johns { look.undies.unwrap().1 } else { skin };
        arm.tube(
            &[ring(-0.62, 0.0, arm_col, 0.0), ring(-0.6, 0.04, arm_col, 0.0), ring(-0.32, 0.05, arm_col, 0.0), ring(-0.05, 0.06, arm_col, 0.0), ring(0.02, 0.05, arm_col, 0.0), ring(0.04, 0.0, arm_col, 0.0)],
            8,
            id,
            0.0,
            0.0,
        );
        arm.ellipsoid(vec3(0.0, -0.66, 0.0), vec3(0.045, 0.06, 0.035), scalec(hand, 0.85), hand, 0.0, 6, id);
        if let Some(robe) = look.robe {
            arm.tube(&[ring(-0.5, 0.06, scalec(robe, 0.45), 0.0), ring(-0.5, 0.115, col(214, 176, 80), 0.0), ring(-0.44, 0.11, robe, 0.0), ring(-0.1, 0.08, robe, 0.0), ring(0.04, 0.075, robe, 0.0), ring(0.07, 0.0, robe, 0.0)], 8, id, 0.0, 0.0);
        }
        let leg = &mut legs[i];
        let leg_col = look.leggings.unwrap_or(if long_johns { look.undies.unwrap().1 } else { skin });
        leg.tube(
            &[ring(-0.86, 0.0, leg_col, 0.0), ring(-0.84, 0.05, leg_col, 0.0), ring(-0.45, 0.062, leg_col, 0.0), ring(-0.05, 0.085, leg_col, 0.0), ring(0.03, 0.06, leg_col, 0.0), ring(0.04, 0.0, leg_col, 0.0)],
            8,
            Mat4::from_scale(vec3(race.slim, 1.0, race.slim)),
            0.0,
            0.0,
        );
        let foot = look.boots.unwrap_or(skin_d);
        leg.ellipsoid(vec3(0.0, -0.83, 0.05), vec3(0.058, 0.045, 0.115), scalec(foot, 0.8), foot, 0.0, 6, id);
        if let Some(b) = look.boots {
            leg.tube(&[ring(-0.84, 0.066, scalec(b, 0.8), 0.0), ring(-0.6, 0.075, b, 0.0), ring(-0.52, 0.085, scalec(b, 1.2), 0.0), ring(-0.52, 0.06, scalec(b, 0.5), 0.0)], 8, id, 0.0, 0.0);
        }
        if let Some((1, uc)) = look.undies {
            // boxer legs
            leg.tube(&[ring(-0.3, 0.07, scalec(uc, 0.5), 0.0), ring(-0.3, 0.105, scalec(uc, 0.85), 0.0), ring(0.0, 0.1, uc, 0.0), ring(0.05, 0.07, uc, 0.0)], 8, id, 0.0, 0.0);
        }
        let _ = sx;
    }

    // ---- underwear
    if let Some((cut, uc)) = look.undies {
        let band = scalec(uc, 1.25);
        match cut {
            2 => {
                body.tube(&[ring(0.8, 0.09, scalec(uc, 0.6), 0.0), ring(0.86, 0.176, scalec(uc, 0.6), 0.0), ring(0.93, 0.172, scalec(uc, 0.6), 0.0), ring(0.99, 0.17, band, 0.0), ring(0.99, 0.15, band, 0.0)], 12, flat, 0.0, 0.0);
                for sz in [-1.0f32, 1.0] {
                    let z = 0.14 * sz * race.slim;
                    skirt.quad([vec3(-0.1, 0.97, z), vec3(0.1, 0.97, z), vec3(0.12, 0.52, z * 1.15), vec3(-0.12, 0.52, z * 1.15)], Vec3::Z * sz, uc, 0.0);
                    skirt.quad([vec3(-0.12, 0.56, z * 1.16), vec3(0.12, 0.56, z * 1.16), vec3(0.12, 0.52, z * 1.17), vec3(-0.12, 0.52, z * 1.17)], Vec3::Z * sz, band, 0.0);
                }
            }
            3 => {
                let mut r = vec![ring(0.8, 0.09, uc, 0.0)];
                r.extend(TORSO.iter().take(5).map(|&(y, rr)| ring(y, rr + 0.012, uc, 0.0)));
                r.push(ring(1.49, 0.07, band, 0.0));
                body.tube(&r, 12, flat, 0.0, 0.0);
                for k in 0..5 {
                    body.ellipsoid(vec3(0.0, 0.98 + 0.1 * k as f32, 0.15 * race.slim), Vec3::splat(0.014), col(240, 236, 220), WHITE, 0.0, 4, id);
                }
            }
            _ => {
                body.tube(&[ring(0.79, 0.09, scalec(uc, 0.8), 0.0), ring(0.86, 0.18, uc, 0.0), ring(0.96, 0.168, uc, 0.0), ring(0.995, 0.166, band, 0.0), ring(0.995, 0.15, band, 0.0)], 12, flat, 0.0, 0.0);
            }
        }
    }

    // ---- robe
    if let Some(robe) = look.robe {
        let trim = col(214, 176, 80);
        let dark = scalec(robe, 0.7);
        let mut r = vec![ring(0.96, 0.15, dark, 0.0)];
        r.extend(TORSO.iter().skip(1).take(3).map(|&(y, rr)| ring(y, rr + 0.03, robe, 0.0)));
        r.push(ring(1.47, 0.12, robe, 0.0));
        r.push(ring(1.5, 0.125, trim, 0.0));
        r.push(ring(1.5, 0.09, trim, 0.0));
        body.tube(&r, 12, flat, 0.0, 0.0);
        body.tube(&[ring(0.97, 0.19, col(70, 50, 44), 0.0), ring(1.0, 0.2, col(96, 70, 56), 0.0), ring(1.04, 0.19, col(70, 50, 44), 0.0)], 12, flat, 0.0, 0.0);
        body.ellipsoid(vec3(0.0, 1.0, 0.148 * race.slim), vec3(0.03, 0.03, 0.012), trim, WHITE, 0.2, 5, id);
        let sflat = Mat4::from_scale(vec3(race.slim, 1.0, 0.86 * race.slim));
        skirt.tube(&[ring(0.14, 0.33, scalec(robe, 0.35), 0.0), ring(0.14, 0.41, trim, 0.0), ring(0.2, 0.4, dark, 0.0), ring(0.6, 0.29, robe, 0.0), ring(1.0, 0.185, robe, 0.0)], 14, sflat, 0.03, 1.3);
    }

    // ---- staff, in the right hand
    if let Some(orb) = look.staff {
        let wood = col(104, 74, 54);
        let m = Mat4::from_translation(vec3(0.0, 0.0, 0.07)) * Mat4::from_rotation_x(0.06);
        let arm = &mut arms[0];
        arm.limb(vec3(0.0, -1.36, 0.0), vec3(0.0, 0.5, 0.0), 0.022, 0.03, scalec(wood, 0.7), wood, 0.0, 6, m);
        for k in 0..3 {
            let a = k as f32 / 3.0 * 2.0 * PI;
            let o = vec3(a.cos(), 0.0, a.sin());
            arm.limb(vec3(0.0, 0.46, 0.0), vec3(0.0, 0.58, 0.0) + o * 0.1, 0.018, 0.012, wood, wood, 0.0, 4, m);
            arm.limb(vec3(0.0, 0.58, 0.0) + o * 0.1, vec3(0.0, 0.74, 0.0) + o * 0.05, 0.012, 0.004, wood, scalec(orb, 0.8), 0.3, 4, m);
        }
        arm.ellipsoid(vec3(0.0, 0.63, 0.0), Vec3::splat(0.075), orb, WHITE, 1.0, 8, m);
    }

    CharModel { body, skirt, arms, legs, scale: race.scale, has_staff: look.staff.is_some() }
}

pub fn draw(model: &CharModel, pos: Vec3, yaw: f32, pose: &Pose, flash: f32, batch: &mut DynBatch) {
    let bob = (pose.walk * 2.0).sin().abs() * 0.035 * pose.amt + (pose.t * 1.6).sin() * 0.006;
    let mut root = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw);
    if pose.dead > 0.0 {
        root = root * Mat4::from_translation(vec3(0.0, 0.16 * pose.dead, 0.0)) * Mat4::from_rotation_x(-pose.dead * PI * 0.5);
    }
    if pose.swim > 0.0 {
        root = root * Mat4::from_translation(vec3(0.0, 0.25 * pose.swim, 0.0)) * Mat4::from_rotation_x(pose.swim * 0.9);
    }
    root = root * Mat4::from_scale(Vec3::splat(model.scale)) * Mat4::from_translation(vec3(0.0, bob, 0.0));
    let swing = pose.walk.sin() * 0.7 * pose.amt + pose.swim * (pose.t * 5.0).sin() * 0.5;
    let idle = (pose.t * 1.3).sin() * 0.03;
    batch.emit_flash(&model.body, root * Mat4::from_rotation_x(0.05 * pose.amt), flash);
    let sk = Mat4::from_translation(vec3(0.0, 1.0, 0.0)) * Mat4::from_rotation_x(swing * 0.1) * Mat4::from_translation(vec3(0.0, -1.0, 0.0));
    batch.emit_flash(&model.skirt, root * sk, flash);
    // arms[0] is the character's right (-X), which carries the staff
    let staff_k = if model.has_staff { 0.25 } else { 0.8 };
    let ra = swing * staff_k - if model.has_staff { 0.18 } else { 0.0 } - pose.cast * 0.5 + idle;
    let la = -swing * 0.8 - pose.cast * (1.45 + (pose.t * 9.0).sin() * 0.08) - idle;
    batch.emit_flash(&model.arms[0], root * Mat4::from_translation(vec3(-SHOULDER.x, SHOULDER.y, 0.0)) * Mat4::from_rotation_z(-0.1 - pose.cast * 0.15) * Mat4::from_rotation_x(ra), flash);
    batch.emit_flash(&model.arms[1], root * Mat4::from_translation(SHOULDER) * Mat4::from_rotation_z(0.1) * Mat4::from_rotation_x(la), flash);
    batch.emit_flash(&model.legs[0], root * Mat4::from_translation(vec3(-HIP.x, HIP.y, 0.0)) * Mat4::from_rotation_x(-swing), flash);
    batch.emit_flash(&model.legs[1], root * Mat4::from_translation(HIP) * Mat4::from_rotation_x(swing), flash);
}

/// Where the casting hand is, for spell effects.
pub fn cast_hand(pos: Vec3, yaw: f32, scale: f32) -> Vec3 {
    pos + (Mat4::from_rotation_y(yaw) * Mat4::from_scale(Vec3::splat(scale))).transform_vector3(vec3(0.25, 1.4, 0.6))
}
