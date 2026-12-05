//! Spell casting, projectiles, area effects, pets, enemy AI and loot.
use crate::character::cast_hand;
use crate::creatures::*;
use crate::game::*;
use crate::items::*;
use crate::spells::*;
use crate::stats::Keystone;
use crate::util::*;
use macroquad::prelude::*;

impl Game {
    fn spell_damage(&mut self, si: usize) -> (f32, bool) {
        let s = &SPELLS[si];
        let d = &self.p.d;
        let mut dmg = (s.base + s.coef * d.spell_power) * d.school[s.school] * d.dmg_mult * self.rng.range(0.92, 1.08);
        let crit = self.rng.f() * 100.0 < d.crit;
        if crit {
            dmg *= d.crit_mult;
        }
        (dmg, crit)
    }

    fn pick_target(&mut self, range: f32) -> Option<usize> {
        if let Some(t) = self.p.target {
            if self.enemies[t].alive() {
                return Some(t);
            }
        }
        let me = self.p.pos;
        let best = (0..self.enemies.len()).filter(|&i| self.enemies[i].alive() && self.enemies[i].pos.distance(me) < range + 4.0).min_by(|&a, &b| self.enemies[a].pos.distance(me).total_cmp(&self.enemies[b].pos.distance(me)));
        self.p.target = best;
        best
    }

    fn pay_spell(&mut self, si: usize) -> bool {
        let cost = SPELLS[si].mana * self.p.d.cost_mult;
        if self.p.d.has(Keystone::BloodMagic) {
            if self.p.hp <= cost + 1.0 {
                self.warn("Not enough health");
                return false;
            }
            self.p.hp -= cost;
        } else {
            if self.p.mana < cost {
                self.warn("Not enough mana");
                return false;
            }
            self.p.mana -= cost;
        }
        true
    }

    pub fn try_cast(&mut self, si: usize) {
        let s = &SPELLS[si];
        if !self.p.alive() || self.p.cast.is_some() {
            return;
        }
        if self.p.level < s.unlock {
            self.warn("You have not learned that spell yet");
            return;
        }
        if self.p.cds[si] > 0.0 {
            self.warn("That spell is not ready yet");
            return;
        }
        if self.p.gcd > 0.0 {
            return;
        }
        let mut target = None;
        if s.needs_target() {
            target = self.pick_target(s.range);
            let Some(t) = target else {
                self.warn("No target (Tab or click an enemy)");
                return;
            };
            if self.enemies[t].pos.distance(self.p.pos) > s.range + EKINDS[self.enemies[t].kind].radius {
                self.warn("Out of range");
                return;
            }
        }
        let cost = s.mana * self.p.d.cost_mult;
        let pool = if self.p.d.has(Keystone::BloodMagic) { self.p.hp - 1.0 } else { self.p.mana };
        if pool < cost {
            self.warn(if self.p.d.has(Keystone::BloodMagic) { "Not enough health" } else { "Not enough mana" });
            return;
        }
        let total = s.cast / (1.0 + self.p.d.haste / 100.0);
        if total <= 0.0 {
            if self.pay_spell(si) {
                self.fire(si, target);
                self.p.cds[si] = s.cd;
                self.p.gcd = 0.6;
            }
        } else {
            if self.p.moving {
                self.warn("Stand still to cast");
                return;
            }
            if s.kind == SK::Channel && !self.pay_spell(si) {
                return;
            }
            self.p.cast = Some(Cast { spell: si, t: 0.0, total, target, fired: 0 });
        }
    }

    pub fn update_cast(&mut self, dt: f32) {
        let Some(c) = &mut self.p.cast else { return };
        c.t += dt;
        let (si, t, total, target, fired) = (c.spell, c.t, c.total, c.target, c.fired);
        let s = &SPELLS[si];
        if self.p.moving {
            self.p.cast = None;
            self.warn("Interrupted");
            return;
        }
        if let Some(tg) = target {
            if !self.enemies[tg].alive() {
                self.p.cast = None;
                return;
            }
            let to = self.enemies[tg].pos - self.p.pos;
            self.p.yaw = turn_toward(self.p.yaw, to.x.atan2(to.z), dt * 10.0);
        }
        // sparkle at the casting hand
        if self.rng.chance(0.6) {
            let hand = cast_hand(self.p.pos, self.p.yaw, self.p.scale());
            let v = vec3(self.rng.range(-0.5, 0.5), self.rng.range(0.2, 1.2), self.rng.range(-0.5, 0.5));
            self.parts.push(Particle { pos: hand, vel: v, life: 0.5, max: 0.5, size: 0.09, col: school_col(s.school), grav: -0.5 });
        }
        if s.kind == SK::Channel {
            if t >= (fired + 1) as f32 * total / 5.0 {
                self.fire(si, target);
                if let Some(c) = &mut self.p.cast {
                    c.fired += 1;
                }
            }
            if t >= total {
                self.p.cast = None;
            }
        } else if t >= total {
            self.p.cast = None;
            if self.pay_spell(si) {
                self.fire(si, target);
                self.p.cds[si] = s.cd;
            }
        }
    }

    fn launch(&mut self, si: usize, target: usize, delay: f32) {
        let (dmg, crit) = self.spell_damage(si);
        let hand = cast_hand(self.p.pos, self.p.yaw, self.p.scale());
        let speed = if SPELLS[si].kind == SK::Lance { 34.0 } else { 22.0 };
        self.shots.push(Projectile { pos: hand, target, speed, spell: si, dmg, crit, col: school_col(SPELLS[si].school), delay, from_pet: false });
    }

    fn fire(&mut self, si: usize, target: Option<usize>) {
        let s = &SPELLS[si];
        let c = school_col(s.school);
        let me = self.p.pos;
        let area = self.p.d.area;
        match s.kind {
            SK::Bolt | SK::Lance | SK::Channel => {
                let Some(t) = target else { return };
                self.launch(si, t, 0.0);
                if self.p.d.has(Keystone::ArcaneEcho) && self.rng.chance(0.3) {
                    self.launch(si, t, 0.18);
                }
            }
            SK::Dot => {
                let Some(t) = target else { return };
                let (dmg, _) = self.spell_damage(si);
                self.enemies[t].dots.push(Dot { dps: dmg, t: 10.0, tick: 1.0 });
                self.aggro(t);
                let p = self.enemies[t].center();
                self.burst(p, c, 14, 2.0, 0.12, 0.8);
            }
            SK::GroundAoe => {
                let Some(t) = target else { return };
                let (dmg, _) = self.spell_damage(si);
                let pos = self.enemies[t].pos;
                self.zones.push(Zone { pos, radius: 6.0 * area, delay: 0.9, delay_total: 0.9, t: 0.0, tick: 0.0, kind: ZoneKind::Puff, dmg, hits: 1, col: c });
            }
            SK::Starfall => {
                let Some(t) = target else { return };
                let (dmg, _) = self.spell_damage(si);
                let pos = self.enemies[t].pos;
                self.zones.push(Zone { pos, radius: 8.0 * area, delay: 0.5, delay_total: 0.5, t: 2.2, tick: 0.0, kind: ZoneKind::Star, dmg, hits: 3, col: c });
            }
            SK::Summon => {
                self.pets.clear();
                let pos = me + vec3(self.p.yaw.cos(), 0.0, -self.p.yaw.sin()) * 1.5;
                self.pets.push(Pet { pos, yaw: self.p.yaw, life: 30.0, atk: 0.5, anim: CAnim::default() });
                self.burst(pos + Vec3::Y * 0.4, c, 30, 3.0, 0.14, 0.9);
                self.say(Chat::Combat, "A shroomling pops out of the mud, ready to fight.".into());
            }
            SK::Blink => {
                let dir = vec3(self.p.yaw.sin(), 0.0, self.p.yaw.cos());
                self.burst(me + Vec3::Y, c, 26, 3.0, 0.14, 0.6);
                let mut pos = me;
                for _ in 0..12 {
                    pos += dir;
                    self.world.collide(&mut pos, 0.4);
                }
                pos.y = self.world.ground_at(pos.x, pos.z, pos.y + 1.0);
                self.p.pos = pos;
                self.p.vy = 0.0;
                self.burst(pos + Vec3::Y, c, 26, 3.0, 0.14, 0.6);
            }
            SK::Shield => {
                self.p.ward = s.base + s.coef * self.p.d.spell_power;
                self.p.ward_t = 15.0;
                self.burst(me + Vec3::Y, c, 30, 2.5, 0.12, 0.8);
            }
            SK::Wave => {
                let dir = vec2(self.p.yaw.sin(), self.p.yaw.cos());
                let reach = s.range * area;
                for k in 0..40 {
                    let a = self.p.yaw + self.rng.range(-0.55, 0.55);
                    let v = vec3(a.sin(), self.rng.range(0.05, 0.35), a.cos()) * self.rng.range(8.0, 15.0);
                    let _ = k;
                    self.parts.push(Particle { pos: me + Vec3::Y * 0.5, vel: v, life: 0.7, max: 0.7, size: 0.3, col: c, grav: 2.0 });
                }
                for i in 0..self.enemies.len() {
                    if !self.enemies[i].alive() {
                        continue;
                    }
                    let to = xz(self.enemies[i].pos - me);
                    let d = to.length();
                    if d < reach + EKINDS[self.enemies[i].kind].radius && (d < 1.5 || to.normalize().dot(dir) > 0.5) {
                        let (dmg, crit) = self.spell_damage(si);
                        if self.enemies[i].kind != GIANT {
                            let push = to.normalize_or_zero() * 6.0;
                            self.enemies[i].pos.x += push.x;
                            self.enemies[i].pos.z += push.y;
                        }
                        self.chill(i, 3.0);
                        self.damage_enemy(i, dmg, crit, c);
                    }
                }
            }
            SK::Hot => {
                self.p.mist_t = 8.0;
                self.p.mist_rate = (s.base + s.coef * self.p.d.spell_power) / 8.0;
                self.burst(me + Vec3::Y, col(150, 255, 220), 30, 1.5, 0.16, 1.2);
            }
            SK::Maelstrom => {
                let (dmg, _) = self.spell_damage(si);
                self.zones.push(Zone { pos: me, radius: s.range * area, delay: 0.0, delay_total: 0.0, t: 5.0, tick: 0.0, kind: ZoneKind::Mael, dmg, hits: 10, col: c });
            }
        }
    }

    fn chill(&mut self, i: usize, secs: f32) {
        if self.p.d.has(Keystone::DeepFreeze) && self.enemies[i].kind != GIANT {
            self.enemies[i].stun_t = self.enemies[i].stun_t.max(1.5);
        } else {
            self.enemies[i].slow_t = self.enemies[i].slow_t.max(secs);
        }
    }

    fn aggro(&mut self, i: usize) {
        if self.enemies[i].alive() && self.enemies[i].state != EState::Chase {
            self.enemies[i].state = EState::Chase;
        }
    }

    pub fn damage_enemy(&mut self, i: usize, dmg: f32, crit: bool, c: Color) {
        if !self.enemies[i].alive() {
            return;
        }
        let e = &mut self.enemies[i];
        e.hp -= dmg;
        e.anim.flash = 0.6;
        let at = e.center() + Vec3::Y * 0.6;
        let dead = e.hp <= 0.0;
        self.float(at, if crit { format!("{:.0}!", dmg) } else { format!("{:.0}", dmg) }, if crit { col(255, 230, 90) } else { mixc(c, WHITE, 0.55) }, if crit { 30.0 } else { 21.0 });
        self.p.combat_t = 0.0;
        if self.p.d.leech > 0.0 {
            self.p.hp = (self.p.hp + dmg * self.p.d.leech / 100.0).min(self.p.d.hp_max);
        }
        self.aggro(i);
        if dead {
            self.kill_enemy(i);
        }
    }

    fn kill_enemy(&mut self, i: usize) {
        let (kind, level, pos, center) = {
            let e = &mut self.enemies[i];
            e.dead_t = 0.001;
            e.hp = 0.0;
            e.state = EState::Idle;
            (e.kind, e.level, e.pos, e.center())
        };
        self.p.kills += 1;
        self.burst(center, col(200, 255, 200), 24, 4.0, 0.14, 0.9);
        if self.p.target == Some(i) {
            self.p.target = None;
        }
        // Pandemic: rot jumps to neighbours
        if self.p.d.has(Keystone::Pandemic) {
            if let Some(best) = self.enemies[i].dots.iter().map(|d| d.dps).reduce(f32::max) {
                for j in 0..self.enemies.len() {
                    if j != i && self.enemies[j].alive() && self.enemies[j].pos.distance(pos) < 9.0 {
                        self.enemies[j].dots.push(Dot { dps: best, t: 8.0, tick: 1.0 });
                        self.aggro(j);
                        let p = self.enemies[j].center();
                        self.burst(p, school_col(0), 10, 2.0, 0.1, 0.6);
                    }
                }
            }
        }
        self.enemies[i].dots.clear();
        // xp
        let diff = level as i32 - self.p.level as i32;
        let scale = (1.0 + diff as f32 * 0.12).clamp(0.15, 1.6);
        let xp = ((18.0 + 9.0 * level as f32) * scale * if kind == GIANT { 8.0 } else { 1.0 }) as u32;
        self.gain_xp(xp);
        self.float(self.p.pos + Vec3::Y * 2.2, format!("+{xp} xp"), col(200, 160, 255), 18.0);
        // loot
        let mf = self.p.d.magic_find;
        let gold = (self.rng.range(1.0, 4.0) + level as f32 * 1.5) as u32 * if kind == GIANT { 12 } else { 1 };
        self.p.gold += gold;
        let mut loot = format!("{gold} gold");
        if self.rng.chance(0.3) || kind == GIANT {
            let n = 1 + self.rng.int(2) as u32 + if kind == GIANT { 15 } else { 0 };
            self.p.dust += n;
            loot += &format!(", {n} arcane dust");
        }
        self.say(Chat::Loot, format!("{} dies. You loot {loot}.", self.enemies[i].name()));
        if kind == GIANT {
            for _ in 0..2 {
                let slot = *self.rng.pick(&SLOTS);
                let it = make_gear(&mut self.rng, level + 2, slot, Rarity::Epic, None, None);
                self.give(it, true);
            }
            let gk = self.rng.int(6);
            self.give(make_gem(gk, 3), true);
            self.ui.banner = ("Old Mirejaw has fallen".into(), 5.0);
        } else {
            if self.rng.chance(0.24 + mf / 600.0) {
                let il = level + self.rng.int(2) as u32;
                let it = gen_gear(&mut self.rng, il, mf);
                self.give(it, true);
            }
            if self.rng.chance(0.07) {
                let it = gen_gem(&mut self.rng, level);
                self.give(it, true);
            }
            if self.rng.chance(0.14) {
                let k = self.rng.int(2) as u8;
                self.give(potion(k, 1), true);
            }
            if kind == BAT && self.quests.state[2] == crate::quests::QState::Active && self.quest_item_count(0) < 5 && self.rng.chance(0.7) {
                self.give(quest_item(0, 1), true);
            }
        }
        if self.quests.on_kill(kind) {
            for (q, d) in crate::quests::QUESTS.iter().enumerate() {
                if let crate::quests::Obj::Kill(k, n) = d.obj {
                    if k == kind && self.quests.state[q] == crate::quests::QState::Active {
                        let have = self.quests.progress[q];
                        self.say(Chat::System, format!("{}: {have}/{n}", d.obj_text));
                        if have >= n {
                            self.ui.banner = (format!("{}: return to {}", d.name, self.npcs[d.turn_in].name), 3.0);
                        }
                    }
                }
            }
        }
    }

    pub fn damage_player(&mut self, raw: f32, attacker_level: u32) {
        if !self.p.alive() {
            return;
        }
        let mut dmg = raw * (1.0 - self.p.d.mitigation(attacker_level));
        if self.p.ward > 0.0 {
            let soak = dmg.min(self.p.ward);
            self.p.ward -= soak;
            dmg -= soak;
            if soak > 0.0 {
                self.float(self.p.pos + Vec3::Y * 1.9, format!("ward {:.0}", soak), col(200, 150, 255), 17.0);
            }
            if self.p.ward <= 0.0 {
                self.p.ward_t = 0.0;
            }
        }
        if self.p.d.has(Keystone::ManaShield) {
            let m = (dmg * 0.5).min(self.p.mana);
            self.p.mana -= m;
            dmg -= m;
        }
        self.p.combat_t = 0.0;
        if dmg <= 0.0 {
            return;
        }
        self.p.hp -= dmg;
        self.p.flash = 0.5;
        self.float(self.p.pos + Vec3::Y * 1.7, format!("-{:.0}", dmg), col(255, 90, 80), 22.0);
        if self.p.hp <= 0.0 {
            self.p.hp = 0.0;
            self.p.dead_t = 0.001;
            self.p.cast = None;
            self.ui.dialog = None;
            self.ui.banner = ("You have died".into(), 5.0);
            self.say(Chat::System, "You have died. The mycelium carries you home...".into());
            for e in &mut self.enemies {
                if e.state == EState::Chase {
                    e.state = EState::Return;
                }
            }
        }
    }

    pub fn update_enemies(&mut self, dt: f32) {
        let me = self.p.pos;
        let player_alive = self.p.alive();
        let mut hits: Vec<(f32, u32)> = vec![];
        let mut dot_hits: Vec<(usize, f32)> = vec![];
        let mut new_zones: Vec<Zone> = vec![];
        let mut spawn_adds: Option<Vec2> = None;
        for i in 0..self.enemies.len() {
            let e = &mut self.enemies[i];
            if e.gone {
                continue;
            }
            let k = &EKINDS[e.kind];
            e.anim.t += dt;
            e.anim.flash = (e.anim.flash - dt * 3.0).max(0.0);
            e.anim.attack = (e.anim.attack - dt * 2.2).max(0.0);
            if e.dead_t > 0.0 {
                e.dead_t += dt;
                e.anim.dead = (e.dead_t / 0.6).min(1.0);
                e.anim.amt = 0.0;
                let wait = if e.kind == GIANT { 240.0 } else { 50.0 };
                if e.dead_t > 12.0 && !e.respawns {
                    e.gone = true;
                } else if e.dead_t > wait && xz(me).distance(e.home) > 30.0 {
                    let (kind, level, home) = (e.kind, e.level, e.home);
                    *e = Enemy::new(kind, level, home, true);
                }
                continue;
            }
            let far = e.pos.distance(me) > 120.0;
            if far && e.state == EState::Idle {
                continue;
            }
            // rot
            let mut k_dot = 0;
            while k_dot < e.dots.len() {
                let d = &mut e.dots[k_dot];
                d.t -= dt;
                d.tick -= dt;
                if d.tick <= 0.0 {
                    d.tick += 1.0;
                    dot_hits.push((i, d.dps));
                }
                if d.t <= 0.0 {
                    e.dots.remove(k_dot);
                } else {
                    k_dot += 1;
                }
            }
            e.slow_t = (e.slow_t - dt).max(0.0);
            if e.stun_t > 0.0 {
                e.stun_t -= dt;
                e.anim.amt = 0.0;
                continue;
            }
            let speed = k.speed * if e.slow_t > 0.0 { 0.6 } else { 1.0 };
            let to_p = xz(me - e.pos);
            let dist = to_p.length();
            let from_home = xz(e.pos).distance(e.home);
            let mut go: Option<(Vec2, f32)> = None;
            match e.state {
                EState::Idle => {
                    if player_alive && dist < k.aggro && (me.y - e.pos.y).abs() < 6.0 {
                        e.state = EState::Chase;
                    } else {
                        e.wander_t -= dt;
                        if e.wander_t <= 0.0 {
                            e.wander_t = 3.0 + (e.anim.t * 7.3 + i as f32).sin().abs() * 6.0;
                            let a = (e.anim.t * 3.1 + i as f32 * 1.7).sin() * 6.28;
                            e.dest = e.home + vec2(a.cos(), a.sin()) * if e.kind == GIANT { 3.0 } else { 7.0 };
                        }
                        if xz(e.pos).distance(e.dest) > 0.7 {
                            go = Some((e.dest, speed * 0.35));
                        }
                    }
                }
                EState::Chase => {
                    let leash = if e.kind == GIANT { 60.0 } else { 48.0 };
                    if !player_alive || from_home > leash {
                        e.state = EState::Return;
                    } else {
                        let reach = k.range + 0.4;
                        if dist > reach * 0.85 {
                            go = Some((xz(me), speed));
                        } else {
                            e.yaw = turn_toward(e.yaw, to_p.x.atan2(to_p.y), dt * 8.0);
                        }
                        e.atk_t -= dt;
                        if e.atk_t <= 0.0 && dist <= reach {
                            e.atk_t = k.atk_cd;
                            e.anim.attack = 1.0;
                            hits.push((e.dmg(), e.level));
                        }
                        if e.kind == GIANT {
                            e.slam_t -= dt;
                            if e.slam_t <= 0.0 {
                                e.slam_t = 9.0;
                                e.anim.attack = 1.0;
                                new_zones.push(Zone { pos: me, radius: 6.5, delay: 1.9, delay_total: 1.9, t: 0.0, tick: 0.0, kind: ZoneKind::Slam, dmg: e.dmg() * 2.6, hits: e.level, col: col(255, 70, 50) });
                            }
                            if !e.adds_spawned && e.hp < e.hp_max * 0.5 {
                                e.adds_spawned = true;
                                spawn_adds = Some(xz(e.pos));
                            }
                        }
                    }
                }
                EState::Return => {
                    e.hp = (e.hp + e.hp_max * 0.25 * dt).min(e.hp_max);
                    e.dots.clear();
                    if from_home < 1.5 {
                        e.state = EState::Idle;
                        e.adds_spawned = e.adds_spawned && e.hp < e.hp_max * 0.5;
                    } else {
                        go = Some((e.home, speed * 1.6));
                    }
                }
            }
            if let Some((dest, sp)) = go {
                let d = dest - xz(e.pos);
                let len = d.length().max(1e-4);
                let dir = d / len;
                e.yaw = turn_toward(e.yaw, dir.x.atan2(dir.y), dt * 7.0);
                let step = (sp * dt).min(len);
                e.pos.x += dir.x * step;
                e.pos.z += dir.y * step;
                if e.kind != BAT && e.kind != STRIDER {
                    self.world.collide(&mut e.pos, k.radius.min(0.8));
                }
                e.anim.walk += dt * sp * if e.kind == GIANT { 0.9 } else { 2.2 };
                e.anim.amt = (e.anim.amt + dt * 5.0).min(1.0);
            } else {
                e.anim.amt = (e.anim.amt - dt * 5.0).max(0.0);
            }
            let h = self.world.height(e.pos.x, e.pos.z);
            e.pos.y = match e.kind {
                BAT => h.max(0.0),
                STRIDER => h.max(-2.5),
                _ => h.max(-0.7),
            };
        }
        for (i, dps) in dot_hits {
            self.damage_enemy(i, dps, false, school_col(0));
        }
        for (dmg, lvl) in hits {
            self.damage_player(dmg, lvl);
        }
        self.zones.extend(new_zones);
        if let Some(at) = spawn_adds {
            self.say(Chat::Combat, "Old Mirejaw roars: THE ROT RISES!".into());
            self.cam.shake = 1.0;
            for k in 0..3 {
                let a = k as f32 * 2.1;
                let mut add = Enemy::new(LURKER, 9, at + vec2(a.cos(), a.sin()) * 5.0, false);
                add.state = EState::Chase;
                let p = add.pos;
                self.enemies.push(add);
                self.burst(p + Vec3::Y, col(170, 255, 80), 20, 3.0, 0.15, 0.8);
            }
        }
    }

    pub fn update_effects(&mut self, dt: f32) {
        // ---- projectiles
        let mut landed: Vec<usize> = vec![];
        for (n, s) in self.shots.iter_mut().enumerate() {
            if s.delay > 0.0 {
                s.delay -= dt;
                continue;
            }
            let e = &self.enemies[s.target];
            if !e.alive() {
                landed.push(n);
                continue;
            }
            let to = e.center() - s.pos;
            let d = to.length();
            let step = s.speed * dt;
            if d <= step + 0.5 {
                landed.push(n);
            } else {
                s.pos += to / d * step;
            }
        }
        for n in landed.iter().rev() {
            let s = self.shots.remove(*n);
            if !self.enemies[s.target].alive() {
                continue;
            }
            let at = self.enemies[s.target].center();
            self.burst(at, s.col, 12, 3.5, 0.13, 0.5);
            if !s.from_pet {
                match SPELLS[s.spell].kind {
                    SK::Bolt => self.enemies[s.target].dots.push(Dot { dps: s.dmg * 0.06, t: 4.0, tick: 1.0 }),
                    SK::Lance => self.chill(s.target, 4.0),
                    _ => {}
                }
            }
            self.damage_enemy(s.target, s.dmg, s.crit, s.col);
        }
        for s in &self.shots {
            if s.delay <= 0.0 {
                self.parts.push(Particle { pos: s.pos, vel: Vec3::ZERO, life: 0.3, max: 0.3, size: 0.16, col: s.col, grav: 0.0 });
            }
        }

        // ---- zones
        let me = self.p.pos;
        let mut z = 0;
        while z < self.zones.len() {
            let zone = &mut self.zones[z];
            let (pos, radius, kind, dmg, c) = (zone.pos, zone.radius, zone.kind, zone.dmg, zone.col);
            let mut explode = false;
            let mut done = false;
            if zone.delay > 0.0 {
                zone.delay -= dt;
                if zone.delay <= 0.0 && matches!(kind, ZoneKind::Puff | ZoneKind::Slam) {
                    explode = true;
                    done = true;
                }
            } else {
                zone.t -= dt;
                zone.tick -= dt;
                if kind == ZoneKind::Mael {
                    zone.pos = me;
                }
                if zone.tick <= 0.0 && zone.hits > 0 {
                    zone.tick = if kind == ZoneKind::Star { 0.6 } else { 0.5 };
                    zone.hits -= 1;
                    explode = true;
                }
                done = zone.t <= 0.0 || zone.hits == 0 && kind == ZoneKind::Star && zone.tick <= 0.3;
            }
            let level = zone.hits;
            if explode {
                match kind {
                    ZoneKind::Slam => {
                        self.cam.shake = 1.0;
                        self.burst(pos + Vec3::Y * 0.3, col(255, 120, 60), 70, 9.0, 0.3, 0.9);
                        if xz(me).distance(xz(pos)) < radius {
                            self.damage_player(dmg, level);
                        }
                    }
                    _ => {
                        let n = if kind == ZoneKind::Mael { 14 } else { 50 };
                        let at = if kind == ZoneKind::Star { pos + vec3(self.rng.range(-0.4, 0.4) * radius, 0.4, self.rng.range(-0.4, 0.4) * radius) } else { pos + Vec3::Y * 0.5 };
                        self.burst(at, c, n, radius * 1.3, 0.24, 0.7);
                        if kind == ZoneKind::Star {
                            for k in 0..14 {
                                self.parts.push(Particle { pos: at + Vec3::Y * (k as f32 * 1.4), vel: Vec3::ZERO, life: 0.35, max: 0.35, size: 0.5, col: c, grav: 0.0 });
                            }
                        }
                        for i in 0..self.enemies.len() {
                            if !self.enemies[i].alive() {
                                continue;
                            }
                            let d = xz(self.enemies[i].pos).distance(xz(pos));
                            if d < radius + EKINDS[self.enemies[i].kind].radius {
                                if kind == ZoneKind::Mael && self.enemies[i].kind != GIANT && d > 1.8 {
                                    let pull = (xz(pos) - xz(self.enemies[i].pos)).normalize_or_zero() * 1.6;
                                    self.enemies[i].pos.x += pull.x;
                                    self.enemies[i].pos.z += pull.y;
                                }
                                let crit = self.rng.f() * 100.0 < self.p.d.crit;
                                let mut dm = dmg * self.rng.range(0.9, 1.1);
                                if crit {
                                    dm *= self.p.d.crit_mult;
                                }
                                self.damage_enemy(i, dm, crit, c);
                            }
                        }
                    }
                }
            }
            if done {
                self.zones.remove(z);
            } else {
                z += 1;
            }
        }

        // ---- shroomling
        let target = self.p.target.filter(|&t| self.enemies[t].alive()).or_else(|| {
            (0..self.enemies.len()).filter(|&i| self.enemies[i].alive() && self.enemies[i].state == EState::Chase).min_by(|&a, &b| self.enemies[a].pos.distance(me).total_cmp(&self.enemies[b].pos.distance(me)))
        });
        let mut pet_shots: Vec<Projectile> = vec![];
        let pet_dmg = SPELLS[3].base + SPELLS[3].coef * self.p.d.spell_power * self.p.d.school[0];
        for pet in &mut self.pets {
            pet.life -= dt;
            pet.anim.t += dt;
            pet.anim.attack = (pet.anim.attack - dt * 3.0).max(0.0);
            let (dest, stop) = match target {
                Some(t) => (self.enemies[t].pos, 7.0),
                None => (me + vec3(1.5, 0.0, 1.0), 0.8),
            };
            let to = xz(dest - pet.pos);
            let d = to.length();
            if d > stop {
                let dir = to / d;
                pet.pos.x += dir.x * 7.5 * dt;
                pet.pos.z += dir.y * 7.5 * dt;
                pet.yaw = dir.x.atan2(dir.y);
                pet.anim.walk += dt * 14.0;
                pet.anim.amt = 1.0;
            } else {
                pet.anim.amt = 0.0;
                if let Some(t) = target {
                    pet.yaw = to.x.atan2(to.y);
                    pet.atk -= dt;
                    if pet.atk <= 0.0 {
                        pet.atk = 1.2;
                        pet.anim.attack = 1.0;
                        pet_shots.push(Projectile { pos: pet.pos + Vec3::Y * 0.6, target: t, speed: 18.0, spell: 3, dmg: pet_dmg, crit: false, col: col(150, 255, 170), delay: 0.0, from_pet: true });
                    }
                }
            }
            pet.pos.y = self.world.ground_at(pet.pos.x, pet.pos.z, pet.pos.y + 1.0);
        }
        self.shots.extend(pet_shots);
        if self.pets.iter().any(|p| p.life <= 0.0) {
            self.pets.clear();
            self.say(Chat::Combat, "Your shroomling sinks back into the mud.".into());
        }

        // ---- particles and floating numbers
        for p in &mut self.parts {
            p.life -= dt;
            p.vel.y -= p.grav * dt;
            p.pos += p.vel * dt;
        }
        self.parts.retain(|p| p.life > 0.0);
        for t in &mut self.texts {
            t.t += dt;
            t.pos.y += dt * 1.1;
        }
        self.texts.retain(|t| t.t < 1.3);
        for c in &mut self.chat {
            c.t += dt;
        }
        self.ui.banner.1 -= dt;
        self.ui.msg.1 -= dt;
    }
}
