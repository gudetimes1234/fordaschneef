//! The 3D pass: sky, world, characters, water, then sorted additive glows and particles.
use crate::character;
use crate::creatures::{self, EKINDS};
use crate::game::*;
use crate::meshgen::DynBatch;
use crate::render::{Env, Gfx};
use crate::spells::school_col;
use crate::util::*;
use crate::world::World;
use macroquad::prelude::*;
use std::f32::consts::TAU;

pub struct Bill {
    pub pos: Vec3,
    pub size: f32,
    pub col: Color,
}

pub struct View {
    pub pos: Vec3,
    pub fwd: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub matrix: Mat4,
    pub night: f32,
}

fn v3(c: (f32, f32, f32), d: (f32, f32, f32), t: f32) -> Vec3 {
    vec3(c.0 + (d.0 - c.0) * t, c.1 + (d.1 - c.1) * t, c.2 + (d.2 - c.2) * t)
}

/// Clears, draws the sky and the static world, and leaves the opaque material bound for animated things.
pub fn begin_scene(world: &World, gfx: &Gfx, pos: Vec3, target: Vec3, t: f32, l0: (Vec3, f32, Vec3), l1: (Vec3, f32, Vec3)) -> View {
    let night = 0.5 - 0.5 * (t / 300.0 * TAU).cos();
    let f = v3((0.13, 0.30, 0.36), (0.045, 0.10, 0.19), night);
    let top = v3((0.05, 0.13, 0.27), (0.01, 0.025, 0.09), night);
    let fog = Color::new(f.x, f.y, f.z, 1.0);
    clear_background(fog);
    let (w, h) = (screen_width(), screen_height());
    let tc = Color::new(top.x, top.y, top.z, 1.0);
    let sky = Mesh {
        vertices: vec![Vertex::new(0.0, 0.0, 0.0, 0.0, 0.0, tc), Vertex::new(w, 0.0, 0.0, 0.0, 0.0, tc), Vertex::new(w, h * 0.62, 0.0, 0.0, 0.0, fog), Vertex::new(0.0, h * 0.62, 0.0, 0.0, 0.0, fog)],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    };
    draw_mesh(&sky);
    let fwd = (target - pos).normalize();
    let right = fwd.cross(Vec3::Y).normalize();
    let up = right.cross(fwd);
    let cam = Camera3D { position: pos, target, up: Vec3::Y, fovy: 62f32.to_radians(), z_near: 0.15, z_far: 900.0, ..Default::default() };
    let matrix = cam.matrix();
    set_camera(&cam);
    gfx.apply(&Env {
        cam_pos: pos,
        fog,
        fog_density: 0.0085 + 0.002 * night,
        sun_dir: vec3(0.3, 0.8, 0.4),
        sun: v3((0.30, 0.42, 0.52), (0.11, 0.16, 0.28), night),
        sky_amb: v3((0.36, 0.48, 0.58), (0.17, 0.24, 0.38), night),
        gnd_amb: v3((0.15, 0.19, 0.25), (0.08, 0.10, 0.16), night),
        time: t,
        l0,
        l1,
    });
    gl_use_material(&gfx.opaque);
    world.draw_opaque(pos, fwd);
    View { pos, fwd, right, up, matrix, night }
}

/// Flushes animated geometry, draws water, then every glow back to front. Leaves the 2D camera active.
pub fn end_scene(world: &World, gfx: &Gfx, batch: &mut DynBatch, v: &View, t: f32, mut bills: Vec<Bill>) {
    batch.flush();
    gl_use_material(&gfx.alpha);
    draw_mesh(&world.water);
    let a = 0.15 + 0.08 * v.night;
    for g in &world.glows {
        let d = g.pos - v.pos;
        if d.dot(v.fwd) > -g.size && d.length() < 280.0 {
            bills.push(Bill { pos: g.pos, size: g.size, col: cola(g.col, a) });
        }
    }
    // drifting spores, wrapped into a box round the camera
    for i in 0..240 {
        let h = |s: u32| hash2(i, 7, s);
        let drift = vec3((t * 0.21 + h(4) * 9.0).sin() * 1.5 + t * 0.25, (t * 0.33 + h(5) * 7.0).sin() * 0.8, (t * 0.17 + h(6) * 5.0).cos() * 1.5);
        let base = vec3(h(1) * 56.0, h(2) * 13.0, h(3) * 56.0) + drift;
        let rel = vec3((base.x - v.pos.x).rem_euclid(56.0) - 28.0, base.y.rem_euclid(13.0) + 0.3, (base.z - v.pos.z).rem_euclid(56.0) - 28.0);
        let p = vec3(v.pos.x + rel.x, rel.y, v.pos.z + rel.z);
        if (p - v.pos).dot(v.fwd) < 0.5 {
            continue;
        }
        let tw = 0.45 + 0.4 * (t * (1.0 + h(8)) + h(9) * 6.0).sin();
        let c = if i % 5 == 0 { col(255, 220, 150) } else { col(160, 250, 240) };
        bills.push(Bill { pos: p, size: 0.07 + h(10) * 0.09, col: cola(c, tw) });
    }
    bills.sort_by(|x, y| (y.pos - v.pos).length_squared().total_cmp(&(x.pos - v.pos).length_squared()));
    gl_use_material(&gfx.add);
    for b in &bills {
        batch.billboard(b.pos, b.size, b.col, v.right, v.up);
    }
    batch.flush();
    gl_use_default_material();
    set_default_camera();
}

impl Game {
    pub fn draw_world(&mut self) {
        let hand = character::cast_hand(self.p.pos, self.p.yaw, self.p.scale());
        let sc = school_col(self.p.school);
        let cast = self.p.pose.cast;
        let l0 = (hand, 4.0 + cast * 7.0, vec3(sc.r, sc.g, sc.b) * (0.35 + cast * 1.3));
        let l1 = match self.shots.first() {
            Some(s) => (s.pos, 9.0, vec3(s.col.r, s.col.g, s.col.b) * 1.4),
            None => (Vec3::ZERO, 0.0, Vec3::ZERO),
        };
        let v = begin_scene(&self.world, &self.gfx, self.cam.pos, self.cam.pos + self.cam.fwd, self.t, l0, l1);
        self.cam.view = v.matrix;
        let visible = |p: Vec3, r: f32, far: f32| {
            let d = p - v.pos;
            d.length() < far && d.dot(v.fwd) > -r
        };
        for n in &self.npcs {
            if visible(n.pos, 3.0, 130.0) {
                character::draw(&n.model, n.pos, n.yaw, &n.pose, 0.0, &mut self.batch);
            }
        }
        if !self.cam.first {
            character::draw(&self.p.model, self.p.pos, self.p.yaw, &self.p.pose, self.p.flash, &mut self.batch);
        }
        for e in &self.enemies {
            if e.gone || !visible(e.pos, 9.0, 150.0) {
                continue;
            }
            let mut pos = e.pos;
            if e.dead_t > 6.0 {
                pos.y -= (e.dead_t - 6.0) * 0.6;
                if e.dead_t > 12.0 {
                    continue;
                }
            }
            creatures::draw(&self.models[e.kind], e.kind, pos, e.yaw, e.scale, &e.anim, &mut self.batch);
        }
        for p in &self.pets {
            creatures::draw(&self.models[creatures::SHROOMLING], creatures::SHROOMLING, p.pos, p.yaw, 1.0, &p.anim, &mut self.batch);
        }

        let mut bills: Vec<Bill> = Vec::with_capacity(600);
        for p in &self.parts {
            bills.push(Bill { pos: p.pos, size: p.size * (0.5 + 0.5 * p.life / p.max), col: cola(p.col, (p.life / p.max).min(1.0) * 0.9) });
        }
        for s in &self.shots {
            if s.delay <= 0.0 {
                bills.push(Bill { pos: s.pos, size: 0.32, col: cola(mixc(s.col, WHITE, 0.6), 1.0) });
                bills.push(Bill { pos: s.pos, size: 1.1, col: cola(s.col, 0.45) });
            }
        }
        let t = self.t;
        let ground = |w: &World, x: f32, z: f32| w.height(x, z).max(0.0) + 0.15;
        for z in &self.zones {
            let n = 36;
            let (r, c, fill) = match z.kind {
                ZoneKind::Slam => (z.radius, col(255, 60, 40), 1.0 - z.delay / z.delay_total),
                ZoneKind::Puff => (z.radius * (1.0 - z.delay / z.delay_total * 0.6), z.col, 0.0),
                _ => (z.radius, z.col, 0.0),
            };
            for k in 0..n {
                let a = k as f32 / n as f32 * TAU + if z.kind == ZoneKind::Mael { t * 2.5 } else { 0.0 };
                let (x, zz) = (z.pos.x + a.cos() * r, z.pos.z + a.sin() * r);
                bills.push(Bill { pos: vec3(x, ground(&self.world, x, zz), zz), size: 0.32, col: cola(c, 0.8) });
                if z.kind == ZoneKind::Mael {
                    let rr = r * (0.25 + 0.75 * ((k * 7) % n) as f32 / n as f32);
                    let a2 = a * 1.0 + t * 3.5;
                    let (x, zz) = (z.pos.x + a2.cos() * rr, z.pos.z + a2.sin() * rr);
                    bills.push(Bill { pos: vec3(x, ground(&self.world, x, zz) + 0.3, zz), size: 0.4, col: cola(c, 0.5) });
                }
                if fill > 0.0 && k % 2 == 0 {
                    let (x, zz) = (z.pos.x + a.cos() * r * fill, z.pos.z + a.sin() * r * fill);
                    bills.push(Bill { pos: vec3(x, ground(&self.world, x, zz), zz), size: 0.5, col: cola(c, 0.6) });
                }
            }
            if z.kind == ZoneKind::Puff {
                let s = 0.5 + (1.0 - z.delay / z.delay_total) * 2.2;
                bills.push(Bill { pos: z.pos + Vec3::Y * s * 0.6, size: s, col: cola(z.col, 0.7) });
            }
        }
        if let Some(ti) = self.p.target {
            let e = &self.enemies[ti];
            let r = EKINDS[e.kind].radius * e.scale + 0.45;
            for k in 0..20 {
                let a = k as f32 / 20.0 * TAU + t * 0.8;
                let (x, zz) = (e.pos.x + a.cos() * r, e.pos.z + a.sin() * r);
                bills.push(Bill { pos: vec3(x, ground(&self.world, x, zz), zz), size: 0.16, col: cola(col(255, 80, 60), 0.9) });
            }
        }
        for e in &self.enemies {
            if !e.alive() {
                continue;
            }
            if !e.dots.is_empty() {
                bills.push(Bill { pos: e.center() + vec3((t * 3.0).sin() * 0.3, 0.3, (t * 2.3).cos() * 0.3), size: 0.5, col: cola(school_col(0), 0.5) });
            }
            if e.slow_t > 0.0 || e.stun_t > 0.0 {
                bills.push(Bill { pos: e.center(), size: if e.stun_t > 0.0 { 1.3 } else { 0.8 }, col: cola(col(150, 220, 255), 0.4) });
            }
        }
        let chest = self.p.pos + Vec3::Y * 1.1 * self.p.scale();
        if self.p.ward > 0.0 && !self.cam.first {
            bills.push(Bill { pos: chest, size: 1.7, col: cola(school_col(1), 0.22 + 0.06 * (t * 4.0).sin()) });
        }
        if self.p.mist_t > 0.0 && !self.cam.first {
            bills.push(Bill { pos: chest + vec3((t * 2.0).sin() * 0.4, 0.2, (t * 2.0).cos() * 0.4), size: 0.9, col: cola(col(150, 255, 220), 0.3) });
        }
        if !self.cam.first && self.p.model.has_staff {
            bills.push(Bill { pos: hand + vec3(0.0, 0.45, 0.0) - vec3(self.p.yaw.cos(), 0.0, -self.p.yaw.sin()) * 0.5 * self.p.scale(), size: 0.45, col: cola(sc, 0.35) });
        }
        end_scene(&self.world, &self.gfx, &mut self.batch, &v, self.t, bills);
    }
}
