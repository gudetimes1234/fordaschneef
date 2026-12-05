//! Input, movement, camera and the per-frame upkeep of the player.
use crate::game::*;
use crate::spells::SPELLS;
use crate::util::*;
use crate::world::*;
use macroquad::prelude::*;

const HOTKEYS: [KeyCode; 8] = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7, KeyCode::Key8];

impl Game {
    pub fn any_window(&self) -> bool {
        self.ui.inv || self.ui.tree || self.ui.log || self.ui.book || self.ui.map || self.ui.help || self.ui.dialog.is_some()
    }

    /// Keys that open and close things.
    pub fn handle_keys(&mut self) {
        if is_key_pressed(KeyCode::Escape) {
            if self.any_window() {
                self.ui.inv = false;
                self.ui.tree = false;
                self.ui.log = false;
                self.ui.book = false;
                self.ui.map = false;
                self.ui.help = false;
                self.ui.dialog = None;
                self.ui.selected = None;
            } else {
                self.p.target = None;
            }
        }
        if is_key_pressed(KeyCode::C) || is_key_pressed(KeyCode::I) || is_key_pressed(KeyCode::B) {
            self.ui.inv = !self.ui.inv;
        }
        if is_key_pressed(KeyCode::N) {
            self.ui.tree = !self.ui.tree;
        }
        if is_key_pressed(KeyCode::L) {
            self.ui.log = !self.ui.log;
        }
        if is_key_pressed(KeyCode::P) {
            self.ui.book = !self.ui.book;
        }
        if is_key_pressed(KeyCode::M) {
            self.ui.map = !self.ui.map;
        }
        if is_key_pressed(KeyCode::H) {
            self.ui.help = !self.ui.help;
        }
        if is_key_pressed(KeyCode::F10) {
            self.ui.hide = !self.ui.hide;
        }
        if is_key_pressed(KeyCode::V) {
            self.cam.first = !self.cam.first;
        }
        if !self.p.alive() {
            return;
        }
        if is_key_pressed(KeyCode::Tab) {
            self.next_target();
        }
        if is_key_pressed(KeyCode::Q) {
            self.drink(0);
        }
        if is_key_pressed(KeyCode::R) {
            self.drink(1);
        }
        if is_key_pressed(KeyCode::E) {
            let me = self.p.pos;
            let near = (0..self.npcs.len()).filter(|&i| self.npcs[i].pos.distance(me) < 4.5).min_by(|&a, &b| self.npcs[a].pos.distance(me).total_cmp(&self.npcs[b].pos.distance(me)));
            if let Some(i) = near {
                self.talk(i);
            }
        }
        // number keys cast, unless the spellbook is open (there they bind)
        if !self.ui.book {
            for (slot, key) in HOTKEYS.iter().enumerate() {
                if is_key_pressed(*key) {
                    if let Some(s) = self.p.hotbar[slot] {
                        self.try_cast(s);
                    }
                }
            }
        }
    }

    pub fn next_target(&mut self) {
        let me = self.p.pos;
        let mut order: Vec<usize> = (0..self.enemies.len()).filter(|&i| self.enemies[i].alive() && self.enemies[i].pos.distance(me) < 45.0).collect();
        order.sort_by(|&a, &b| self.enemies[a].pos.distance(me).total_cmp(&self.enemies[b].pos.distance(me)));
        if order.is_empty() {
            self.p.target = None;
            return;
        }
        let cur = self.p.target.and_then(|t| order.iter().position(|&o| o == t));
        self.p.target = Some(order[cur.map_or(0, |c| (c + 1) % order.len().min(6))]);
    }

    pub fn update_player(&mut self, dt: f32, mouse_free: bool) {
        // ---- camera input
        let m: Vec2 = mouse_position().into();
        let delta = m - self.cam.last_mouse;
        self.cam.last_mouse = m;
        if mouse_free && (is_mouse_button_down(MouseButton::Right) || (is_mouse_button_down(MouseButton::Left) && is_key_down(KeyCode::LeftAlt))) {
            self.cam.yaw -= delta.x * 0.006;
            self.cam.pitch = (self.cam.pitch + delta.y * 0.005).clamp(-0.45, 1.35);
        }
        if is_key_down(KeyCode::Left) {
            self.cam.yaw += dt * 2.2;
        }
        if is_key_down(KeyCode::Right) {
            self.cam.yaw -= dt * 2.2;
        }
        if mouse_free && !self.ui.tree && !self.ui.map {
            let wheel = mouse_wheel().1;
            if wheel != 0.0 {
                self.cam.dist = (self.cam.dist * if wheel > 0.0 { 0.88 } else { 1.14 }).clamp(2.5, 26.0);
            }
        }

        let p = &mut self.p;
        p.pose.t += dt;
        p.flash = (p.flash - dt * 4.0).max(0.0);
        p.potion_cd = (p.potion_cd - dt).max(0.0);
        p.gcd = (p.gcd - dt).max(0.0);
        let cdr = 1.0 + p.d.cdr / 100.0;
        for c in &mut p.cds {
            *c = (*c - dt * cdr).max(0.0);
        }
        p.combat_t += dt;

        if !p.alive() {
            p.dead_t += dt;
            p.pose.dead = (p.dead_t / 0.7).min(1.0);
            p.pose.amt = 0.0;
            if p.dead_t > 6.0 {
                p.dead_t = 0.0;
                p.pose.dead = 0.0;
                p.pos = vec3(2.0, self.world.height(2.0, 20.0), 20.0);
                p.hp = p.d.hp_max;
                p.mana = p.d.mana_max;
                let lost = p.gold / 10;
                p.gold -= lost;
                p.target = None;
                self.say(Chat::System, format!("You wake by the Sporefont. The marsh kept {lost} gold."));
            }
            return;
        }

        // ---- movement
        let (sy, cy) = self.cam.yaw.sin_cos();
        let fwd = vec2(sy, cy);
        let right = vec2(-cy, sy);
        let mut wish = Vec2::ZERO;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) || (is_mouse_button_down(MouseButton::Left) && is_mouse_button_down(MouseButton::Right) && mouse_free) {
            wish += fwd;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            wish -= fwd;
        }
        if is_key_down(KeyCode::D) {
            wish += right;
        }
        if is_key_down(KeyCode::A) {
            wish -= right;
        }
        let terrain = self.world.height(p.pos.x, p.pos.z);
        let wading = p.pos.y < -0.45;
        let swimming = terrain < -1.2 && p.pos.y < -1.0;
        p.pose.swim += ((if swimming { 1.0 } else { 0.0 }) - p.pose.swim) * (dt * 6.0).min(1.0);
        p.moving = wish.length_squared() > 0.0;
        if p.moving {
            let dir = wish.normalize();
            let speed = p.d.move_speed * if swimming { 0.55 } else if wading { 0.75 } else { 1.0 };
            p.pos.x += dir.x * speed * dt;
            p.pos.z += dir.y * speed * dt;
            if !self.cam.first {
                p.yaw = turn_toward(p.yaw, dir.x.atan2(dir.y), dt * 12.0);
            }
            p.pose.walk += dt * speed * 1.55;
            p.pose.amt = (p.pose.amt + dt * 6.0).min(1.0);
        } else {
            p.pose.amt = (p.pose.amt - dt * 6.0).max(0.0);
        }
        if self.cam.first {
            p.yaw = self.cam.yaw;
        }
        if is_key_pressed(KeyCode::Space) && p.grounded && !swimming {
            p.vy = 7.2;
            p.grounded = false;
        }
        self.world.collide(&mut p.pos, 0.4);
        p.vy -= 21.0 * dt;
        p.pos.y += p.vy * dt;
        let g = self.world.ground_at(p.pos.x, p.pos.z, p.pos.y.max(if p.grounded { p.pos.y } else { p.pos.y - p.vy * dt }));
        if p.pos.y <= g || (p.grounded && g - p.pos.y < 0.9 && p.pos.y - g < 0.5) {
            p.pos.y = g;
            p.vy = 0.0;
            p.grounded = true;
        } else {
            p.grounded = false;
        }

        // ---- regen and timed effects
        let rest = if p.combat_t > 6.0 { 4.0 } else { 1.0 };
        p.hp = (p.hp + p.d.hp_regen * rest * dt).min(p.d.hp_max);
        p.mana = (p.mana + p.d.mana_regen * if p.combat_t > 6.0 { 2.0 } else { 1.0 } * dt).min(p.d.mana_max);
        if p.mist_t > 0.0 {
            p.mist_t -= dt;
            p.hp = (p.hp + p.mist_rate * dt).min(p.d.hp_max);
        }
        if p.ward_t > 0.0 {
            p.ward_t -= dt;
            if p.ward_t <= 0.0 {
                p.ward = 0.0;
            }
        }
        if let Some(t) = p.target {
            if !self.enemies[t].alive() || self.enemies[t].pos.distance(p.pos) > 70.0 {
                p.target = None;
            }
        }
        let casting = p.cast.is_some();
        p.pose.cast += ((if casting { 1.0 } else { 0.0 }) - p.pose.cast) * (dt * 10.0).min(1.0);

        // ---- zone banner
        let z = zone_at(self.p.pos.x, self.p.pos.z);
        if z != self.ui.zone {
            self.ui.zone = z;
            self.ui.banner = (z.name().to_string(), 3.0);
        }
        self.update_cast(dt);
    }

    pub fn update_camera(&mut self, dt: f32) {
        let s = self.p.scale();
        self.cam.shake = (self.cam.shake - dt * 2.5).max(0.0);
        let jitter = vec3((self.t * 71.0).sin(), (self.t * 93.0).sin(), (self.t * 57.0).cos()) * self.cam.shake * 0.25;
        let (sy, cy) = self.cam.yaw.sin_cos();
        let (sp, cp) = self.cam.pitch.sin_cos();
        let look = vec3(sy * cp, -sp, cy * cp);
        let (pos, target) = if self.cam.first {
            let eye = self.p.pos + Vec3::Y * (1.62 * s + self.p.pose.swim * -0.6);
            (eye, eye + look)
        } else {
            let focus = self.p.pos + Vec3::Y * (1.45 * s);
            let mut pos = focus - look * self.world.cam_clear(focus, look, self.cam.dist);
            let floor = self.world.height(pos.x, pos.z).max(0.0) + 0.35;
            if pos.y < floor {
                pos.y = floor;
            }
            (pos, focus)
        };
        let pos = pos + jitter;
        self.cam.pos = pos;
        self.cam.fwd = (target - pos).normalize();
        self.cam.right = self.cam.fwd.cross(Vec3::Y).normalize();
        self.cam.up = self.cam.right.cross(self.cam.fwd);
    }

    /// Bind a spell to a hotbar slot (spellbook).
    pub fn bind(&mut self, slot: usize, spell: usize) {
        if self.p.level < SPELLS[spell].unlock {
            self.warn("You have not learned that spell yet");
            return;
        }
        for h in &mut self.p.hotbar {
            if *h == Some(spell) {
                *h = None;
            }
        }
        self.p.hotbar[slot] = Some(spell);
    }
}
