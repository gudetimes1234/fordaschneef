//! Everything drawn in 2D: nameplates, HUD, inventory, skill web, spellbook, quest log, map, dialogs.
use crate::character::RACES;
use crate::creatures::EKINDS;
use crate::game::*;
use crate::items::*;
use crate::quests::*;
use crate::render::project;
use crate::skilltree::NodeKind;
use crate::spells::*;
use crate::stats::*;
use crate::util::*;
use crate::world::{HALF, HOLLOW};
use macroquad::prelude::*;

pub const GOLD: Color = Color::new(1.0, 0.84, 0.47, 1.0);
pub const DIM: Color = Color::new(0.62, 0.68, 0.72, 1.0);
const PANEL: Color = Color::new(0.04, 0.07, 0.11, 0.93);
const EDGE: Color = Color::new(0.30, 0.55, 0.60, 0.95);

pub type Tip = Vec<(String, Color)>;

pub fn text(s: &str, x: f32, y: f32, size: f32, c: Color) {
    draw_text(s, x + 1.0, y + 1.0, size, Color::new(0.0, 0.0, 0.0, 0.85 * c.a));
    draw_text(s, x, y, size, c);
}

pub fn text_c(s: &str, cx: f32, y: f32, size: f32, c: Color) {
    let d = measure_text(s, None, size as u16, 1.0);
    text(s, cx - d.width * 0.5, y, size, c);
}

pub fn wrap(s: &str, max_w: f32, size: f32) -> Vec<String> {
    let mut out = vec![];
    let mut line = String::new();
    for word in s.split_whitespace() {
        let trial = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if measure_text(&trial, None, size as u16, 1.0).width > max_w && !line.is_empty() {
            out.push(std::mem::replace(&mut line, word.to_string()));
        } else {
            line = trial;
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

pub fn bar(x: f32, y: f32, w: f32, h: f32, frac: f32, c: Color, label: &str) {
    draw_rectangle(x, y, w, h, Color::new(0.0, 0.0, 0.0, 0.7));
    draw_rectangle(x + 1.0, y + 1.0, (w - 2.0) * frac.clamp(0.0, 1.0), h - 2.0, c);
    draw_rectangle(x + 1.0, y + 1.0, (w - 2.0) * frac.clamp(0.0, 1.0), (h - 2.0) * 0.4, Color::new(1.0, 1.0, 1.0, 0.12));
    if !label.is_empty() {
        text_c(label, x + w * 0.5, y + h * 0.5 + 4.5, (h * 0.85).clamp(12.0, 16.0), WHITE);
    }
}

/// Per-frame immediate-mode UI state.
pub struct U {
    pub m: Vec2,
    pub click: bool,
    pub over: bool,
    pub tip: Tip,
}

impl U {
    pub fn new() -> U {
        U { m: mouse_position().into(), click: is_mouse_button_pressed(MouseButton::Left), over: false, tip: vec![] }
    }
    pub fn hover(&self, r: Rect) -> bool {
        r.contains(self.m)
    }
    pub fn panel(&mut self, r: Rect, title: &str) {
        if self.hover(r) {
            self.over = true;
        }
        draw_rectangle(r.x, r.y, r.w, r.h, PANEL);
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, EDGE);
        if !title.is_empty() {
            draw_rectangle(r.x + 1.0, r.y + 1.0, r.w - 2.0, 28.0, Color::new(0.10, 0.20, 0.25, 0.95));
            text(title, r.x + 12.0, r.y + 21.0, 20.0, GOLD);
        }
    }
    pub fn button(&mut self, r: Rect, label: &str, enabled: bool) -> bool {
        let hot = self.hover(r);
        if hot {
            self.over = true;
        }
        let bg = if !enabled { Color::new(0.10, 0.11, 0.13, 0.9) } else if hot { Color::new(0.20, 0.42, 0.46, 1.0) } else { Color::new(0.11, 0.24, 0.29, 0.95) };
        draw_rectangle(r.x, r.y, r.w, r.h, bg);
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, if enabled { EDGE } else { Color::new(0.3, 0.3, 0.3, 0.8) });
        let size = (r.h * 0.62).clamp(13.0, 20.0);
        text_c(label, r.x + r.w * 0.5, r.y + r.h * 0.5 + size * 0.3, size, if enabled { WHITE } else { DIM });
        hot && enabled && self.click
    }
    /// Item icon; returns true when clicked and queues the tooltip on hover.
    pub fn icon(&mut self, r: Rect, it: &Item, note: &str) -> bool {
        let hot = self.hover(r);
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.02, 0.03, 0.05, 0.95));
        draw_rectangle(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0, scalec(it.tint, 0.7));
        draw_rectangle(r.x + 3.0, r.y + 3.0, r.w - 6.0, (r.h - 6.0) * 0.45, Color::new(1.0, 1.0, 1.0, 0.13));
        draw_rectangle_lines(r.x, r.y, r.w, r.h, if hot { 3.0 } else { 2.0 }, it.rarity.color());
        text_c(it.glyph(), r.x + r.w * 0.5, r.y + r.h * 0.5 + 5.0, (r.h * 0.42).max(13.0), WHITE);
        if it.count > 1 {
            text(&it.count.to_string(), r.x + r.w - 17.0, r.y + r.h - 4.0, 15.0, WHITE);
        }
        if it.enchant > 0 {
            text(&format!("+{}", it.enchant), r.x + 3.0, r.y + 13.0, 14.0, GOLD);
        }
        if hot {
            self.over = true;
            self.tip = item_tip(it, note);
        }
        hot && self.click
    }
    pub fn draw_tip(&self) {
        if self.tip.is_empty() {
            return;
        }
        let w = self.tip.iter().map(|(s, _)| measure_text(s, None, 16, 1.0).width).fold(120.0, f32::max) + 20.0;
        let h = self.tip.len() as f32 * 19.0 + 14.0;
        let x = (self.m.x + 18.0).min(screen_width() - w - 4.0);
        let y = (self.m.y + 18.0).min(screen_height() - h - 4.0);
        draw_rectangle(x, y, w, h, Color::new(0.02, 0.03, 0.06, 0.97));
        draw_rectangle_lines(x, y, w, h, 1.5, self.tip[0].1);
        for (i, (s, c)) in self.tip.iter().enumerate() {
            text(s, x + 10.0, y + 20.0 + i as f32 * 19.0, 16.0, *c);
        }
    }
}

pub fn item_tip(it: &Item, note: &str) -> Tip {
    let mut t: Tip = vec![(it.display_name(), it.rarity.color())];
    match it.kind {
        Kind::Gear(s) => {
            t.push((format!("{} {}  -  item level {}", it.rarity.name(), s.name(), it.ilvl), DIM));
            let k = it.enchant_mult();
            for m in &it.base {
                t.push((md(m.stat, m.val * k).text(), WHITE));
            }
            for m in &it.affixes {
                t.push((md(m.stat, m.val * k).text(), col(120, 180, 255)));
            }
            for s in &it.sockets {
                match s {
                    Some((n, m)) => t.push((format!("<{}> {}", n, m.text()), col(255, 170, 220))),
                    None => t.push(("< empty socket >".into(), DIM)),
                }
            }
        }
        Kind::Gem => {
            t.push(("Gem: socket it into gear at Quilla's table".into(), DIM));
            t.push((it.base[0].text(), col(255, 170, 220)));
        }
        Kind::Potion(0) => t.push(("Restores 40% of your health. [Q]".into(), WHITE)),
        Kind::Potion(_) => t.push(("Restores 40% of your mana. [R]".into(), WHITE)),
        Kind::Quest(_) => t.push(("Quest item".into(), GOLD)),
    }
    if it.value > 0 {
        t.push((format!("Sells for {} gold", it.sell_value() * it.count), col(230, 200, 120)));
    }
    if !note.is_empty() {
        t.push((note.to_string(), col(140, 255, 160)));
    }
    t
}

pub fn spell_tip(g: &Game, si: usize) -> Tip {
    let s = &SPELLS[si];
    let d = &g.p.d;
    let mut t: Tip = vec![(s.name.to_string(), school_col(s.school)), (format!("{} magic  -  learned at level {}", SCHOOLS[s.school], s.unlock), DIM)];
    let cast = if s.cast > 0.0 { format!("{:.1}s cast", s.cast / (1.0 + d.haste / 100.0)) } else { "Instant".to_string() };
    let cd = if s.cd > 0.0 { format!("  -  {:.0}s cooldown", s.cd / (1.0 + d.cdr / 100.0)) } else { String::new() };
    t.push((format!("{:.0} {}  -  {}{}", s.mana * d.cost_mult, if d.has(Keystone::BloodMagic) { "health" } else { "mana" }, cast, cd), WHITE));
    for l in wrap(s.desc, 330.0, 16.0) {
        t.push((l, col(230, 220, 180)));
    }
    let amount = (s.base + s.coef * d.spell_power) * d.school[s.school] * d.dmg_mult;
    let line = match s.kind {
        SK::Dot => format!("{:.0} damage per second", amount),
        SK::Channel => format!("{:.0} damage per missile", amount),
        SK::Shield => format!("Absorbs {:.0} damage", s.base + s.coef * d.spell_power),
        SK::Hot => format!("Heals {:.0}", s.base + s.coef * d.spell_power),
        SK::Blink => String::new(),
        SK::Summon => format!("Shroomling hits for {:.0}", amount),
        SK::Maelstrom => format!("{:.0} damage every half second", amount),
        SK::Starfall => format!("{:.0} damage per star", amount),
        _ => format!("{:.0} damage", amount),
    };
    if !line.is_empty() {
        t.push((line, col(140, 255, 160)));
    }
    if g.p.level < s.unlock {
        t.push((format!("Requires level {}", s.unlock), col(255, 100, 90)));
    }
    t
}

pub enum Act {
    Equip(usize),
    Unequip(usize),
    Use(usize),
    Sell(usize),
    Buy(usize, usize),
    AttrUp(usize),
    TakeNode(usize),
    ResetTree,
    Bind(usize, usize),
    Cast(usize),
    Accept(usize),
    Complete(usize),
    Choose(usize),
    OpenShop(usize),
    OpenEnchant,
    Back(usize),
    Close,
    Select(ItemRef),
    Enchant,
    AddSocket,
    InsertGem(usize),
    Reforge(usize),
    Salvage,
    Target(usize),
    TalkTo(usize),
    Toggle(u8),
    Drink(u8),
}

fn level_col(diff: i32) -> Color {
    if diff >= 3 {
        col(255, 80, 70)
    } else if diff >= 1 {
        col(255, 170, 70)
    } else if diff >= -2 {
        col(255, 235, 110)
    } else {
        col(150, 220, 150)
    }
}

impl Game {
    pub fn draw_ui(&mut self) -> bool {
        if self.ui.hide {
            return false;
        }
        let mut u = U::new();
        let mut acts: Vec<Act> = vec![];
        self.ui_world(&mut acts, &u);
        self.ui_hud(&mut u, &mut acts);
        if self.ui.map {
            self.ui_map(&mut u);
        }
        if self.ui.log {
            self.ui_log(&mut u);
        }
        if self.ui.inv {
            self.ui_inv(&mut u, &mut acts);
        }
        self.ui_dialog(&mut u, &mut acts);
        if self.ui.book {
            self.ui_book(&mut u, &mut acts);
        }
        if self.ui.tree {
            self.ui_tree(&mut u, &mut acts);
        }
        if self.ui.help {
            self.ui_help(&mut u);
        }
        u.draw_tip();
        let over = u.over;
        for a in acts {
            match a {
                // world clicks only count when the mouse was not on a panel
                Act::Target(_) | Act::TalkTo(_) if over => {}
                a => self.apply(a),
            }
        }
        over
    }

    fn ui_world(&self, acts: &mut Vec<Act>, u: &U) {
        let m = self.cam.view;
        let me = self.p.pos;
        let mut pick: Option<(f32, Act)> = None;
        for (i, e) in self.enemies.iter().enumerate() {
            if !e.alive() || e.pos.distance(me) > 60.0 {
                continue;
            }
            let k = &EKINDS[e.kind];
            if let Some(c) = project(&m, e.center()) {
                let d = c.distance(u.m);
                let reach = (900.0 / e.pos.distance(self.cam.pos).max(2.0) * k.radius.max(0.7)).clamp(22.0, 160.0);
                if u.click && d < reach && pick.as_ref().map_or(true, |p| d < p.0) {
                    pick = Some((d, Act::Target(i)));
                }
            }
            let targeted = self.p.target == Some(i);
            if e.pos.distance(me) > 42.0 && !targeted {
                continue;
            }
            let top = e.pos + Vec3::Y * (k.height * e.scale.min(1.15) + 0.45);
            if let Some(s) = project(&m, top) {
                let c = level_col(e.level as i32 - self.p.level as i32);
                text_c(&format!("{} [{}]", e.name(), e.level), s.x, s.y, if targeted { 19.0 } else { 16.0 }, c);
                if e.hp < e.hp_max || targeted {
                    bar(s.x - 40.0, s.y + 5.0, 80.0, 8.0, e.hp / e.hp_max, col(220, 60, 60), "");
                }
            }
        }
        for (i, n) in self.npcs.iter().enumerate() {
            let dist = n.pos.distance(me);
            if dist > 45.0 {
                continue;
            }
            if let Some(c) = project(&m, n.pos + Vec3::Y * n.scale) {
                let d = c.distance(u.m);
                if u.click && d < 55.0 && dist < 5.0 && pick.as_ref().map_or(true, |p| d < p.0) {
                    pick = Some((d, Act::TalkTo(i)));
                }
            }
            let Some(s) = project(&m, n.pos + Vec3::Y * (1.95 * n.scale + 0.45)) else { continue };
            match n.role {
                Role::Quest(id) => {
                    text_c(&n.name, s.x, s.y, 18.0, col(130, 255, 150));
                    text_c(&format!("<{}>", n.title), s.x, s.y + 15.0, 14.0, DIM);
                    let (turn_in, offer) = self.quests.for_npc(id);
                    let bob = (self.t * 3.0).sin() * 3.0;
                    if turn_in.is_some() {
                        text_c("?", s.x, s.y - 22.0 + bob, 50.0, GOLD);
                    } else if offer.is_some() {
                        text_c("!", s.x, s.y - 22.0 + bob, 50.0, GOLD);
                    }
                }
                Role::Wanderer => {
                    if dist < 30.0 {
                        text_c(&n.name, s.x, s.y, 16.0, col(150, 190, 255));
                        text_c(&format!("Level {} Mage", n.level), s.x, s.y + 14.0, 13.0, DIM);
                    }
                }
            }
        }
        for t in &self.texts {
            if let Some(s) = project(&m, t.pos) {
                let a = (1.0 - t.t / 1.3).clamp(0.0, 1.0);
                text_c(&t.text, s.x, s.y, t.size * (1.0 + (0.25 - t.t).max(0.0) * 1.6), cola(t.col, a));
            }
        }
        if let Some((_, a)) = pick {
            acts.push(a);
        }
    }

    fn ui_hud(&self, u: &mut U, acts: &mut Vec<Act>) {
        let (sw, sh) = (screen_width(), screen_height());
        let p = &self.p;
        if !p.alive() {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.1, 0.0, 0.0, 0.45));
            text_c("The mycelium carries you home...", sw * 0.5, sh * 0.5, 26.0, WHITE);
        }
        // ---- player frame
        let r = Rect::new(16.0, 16.0, 290.0, 84.0);
        u.panel(r, "");
        text(&p.name, 28.0, 38.0, 22.0, WHITE);
        text(&format!("Level {} {} {} Mage", p.level, RACES[p.app.race].name, SCHOOLS[p.school]), 28.0, 54.0, 14.0, school_col(p.school));
        bar(28.0, 60.0, 266.0, 17.0, p.hp / p.d.hp_max, col(60, 180, 80), &format!("{:.0} / {:.0}{}", p.hp, p.d.hp_max, if p.ward > 0.0 { format!("  (+{:.0} ward)", p.ward) } else { String::new() }));
        bar(28.0, 79.0, 266.0, 14.0, p.mana / p.d.mana_max, col(60, 110, 220), &format!("{:.0} / {:.0}", p.mana, p.d.mana_max));

        // ---- target frame
        if let Some(t) = p.target {
            let e = &self.enemies[t];
            let r = Rect::new(322.0, 16.0, 250.0, 62.0);
            u.panel(r, "");
            text(e.name(), 334.0, 38.0, 20.0, level_col(e.level as i32 - p.level as i32));
            text(&format!("Level {}", e.level), 500.0, 38.0, 15.0, DIM);
            bar(334.0, 46.0, 226.0, 16.0, e.hp / e.hp_max, col(220, 60, 60), &format!("{:.0} / {:.0}", e.hp.max(0.0), e.hp_max));
            let mut tags = vec![];
            if !e.dots.is_empty() {
                tags.push(format!("Rot x{}", e.dots.len()));
            }
            if e.stun_t > 0.0 {
                tags.push("Frozen".into());
            } else if e.slow_t > 0.0 {
                tags.push("Slowed".into());
            }
            text(&tags.join("  "), 334.0, 75.0, 13.0, col(150, 230, 200));
        }

        // ---- minimap
        let ms = 190.0;
        let (mx, my) = (sw - ms - 16.0, 16.0);
        let px = |w: f32| (w + HALF) / (2.0 * HALF) * 256.0;
        let half = 34.0;
        draw_rectangle(mx - 3.0, my - 3.0, ms + 6.0, ms + 6.0, PANEL);
        draw_texture_ex(&self.world.map_tex, mx, my, WHITE, DrawTextureParams { dest_size: Some(vec2(ms, ms)), source: Some(Rect::new(px(p.pos.x) - half, px(p.pos.z) - half, half * 2.0, half * 2.0)), ..Default::default() });
        let range = half / 256.0 * 2.0 * HALF;
        let to_map = |w: Vec3| -> Option<Vec2> {
            let d = vec2(w.x - p.pos.x, w.z - p.pos.z) / range * (ms * 0.5);
            (d.x.abs() < ms * 0.5 - 3.0 && d.y.abs() < ms * 0.5 - 3.0).then(|| vec2(mx + ms * 0.5 + d.x, my + ms * 0.5 + d.y))
        };
        for e in &self.enemies {
            if e.alive() {
                if let Some(s) = to_map(e.pos) {
                    draw_circle(s.x, s.y, if e.kind == 3 { 5.0 } else { 2.5 }, col(255, 70, 60));
                }
            }
        }
        for n in &self.npcs {
            if let Some(s) = to_map(n.pos) {
                match n.role {
                    Role::Quest(id) => {
                        let (ti, of) = self.quests.for_npc(id);
                        draw_circle(s.x, s.y, 4.0, if ti.is_some() || of.is_some() { GOLD } else { col(120, 255, 140) });
                    }
                    Role::Wanderer => draw_circle(s.x, s.y, 2.0, col(130, 170, 255)),
                }
            }
        }
        let (c, yaw) = (vec2(mx + ms * 0.5, my + ms * 0.5), p.yaw);
        let f = vec2(yaw.sin(), yaw.cos());
        let s = vec2(f.y, -f.x);
        draw_triangle(c + f * 9.0, c - f * 5.0 + s * 6.0, c - f * 5.0 - s * 6.0, WHITE);
        draw_rectangle_lines(mx - 3.0, my - 3.0, ms + 6.0, ms + 6.0, 2.0, EDGE);
        text_c(self.ui.zone.name(), mx + ms * 0.5, my + ms + 20.0, 17.0, GOLD);

        // ---- quest tracker
        let mut y = my + ms + 46.0;
        for (i, q) in QUESTS.iter().enumerate() {
            if self.quests.state[i] != QState::Active {
                continue;
            }
            text(q.name, sw - 290.0, y, 17.0, GOLD);
            let line = if self.quests.ready(i) { format!("Return to {}", self.npcs[q.turn_in].name) } else if q.obj.need() > 1 { format!("{}: {}/{}", q.obj_text, self.quests.progress[i], q.obj.need()) } else { q.obj_text.to_string() };
            text(&line, sw - 280.0, y + 17.0, 15.0, if self.quests.ready(i) { col(140, 255, 160) } else { WHITE });
            y += 42.0;
        }

        // ---- chat
        let mut lines: Vec<(String, Color, f32)> = vec![];
        for c in self.chat.iter().rev().take(10) {
            if c.t > 32.0 {
                continue;
            }
            let colr = match c.kind {
                Chat::System => col(255, 230, 120),
                Chat::Loot => col(120, 230, 140),
                Chat::Say => WHITE,
                Chat::General => col(255, 190, 170),
                Chat::Combat => col(255, 150, 120),
            };
            for l in wrap(&c.text, 520.0, 16.0).into_iter().rev() {
                lines.push((l, colr, ((32.0 - c.t) / 4.0).min(1.0)));
            }
        }
        for (i, (l, c, a)) in lines.iter().take(11).enumerate() {
            text(l, 18.0, sh - 34.0 - i as f32 * 18.0, 16.0, cola(*c, *a));
        }

        // ---- hotbar
        let (bw, gap) = (56.0, 6.0);
        let x0 = (sw - (bw + gap) * 8.0) * 0.5;
        let y0 = sh - 84.0;
        for slot in 0..8 {
            let r = Rect::new(x0 + slot as f32 * (bw + gap), y0, bw, bw);
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.03, 0.05, 0.08, 0.92));
            if let Some(si) = p.hotbar[slot] {
                let s = &SPELLS[si];
                let c = school_col(s.school);
                let short = p.mana < s.mana * p.d.cost_mult && !p.d.has(Keystone::BloodMagic);
                draw_rectangle(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0, scalec(c, if short { 0.18 } else { 0.42 }));
                text_c(s.abbr, r.x + bw * 0.5, r.y + bw * 0.5 + 6.0, 18.0, if short { DIM } else { WHITE });
                let cd = p.cds[si].max(if s.cast == 0.0 { p.gcd } else { 0.0 });
                if cd > 0.0 {
                    let frac = if p.cds[si] > 0.0 && s.cd > 0.0 { (p.cds[si] / s.cd).min(1.0) } else { cd / 0.6 };
                    draw_rectangle(r.x + 3.0, r.y + 3.0 + (r.h - 6.0) * (1.0 - frac), r.w - 6.0, (r.h - 6.0) * frac, Color::new(0.0, 0.0, 0.0, 0.72));
                    if p.cds[si] >= 1.0 {
                        text_c(&format!("{:.0}", p.cds[si]), r.x + bw * 0.5, r.y + bw - 6.0, 15.0, GOLD);
                    }
                }
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, c);
                if u.hover(r) {
                    u.over = true;
                    u.tip = spell_tip(self, si);
                    if u.click {
                        acts.push(Act::Cast(si));
                    }
                }
            } else {
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, Color::new(0.3, 0.4, 0.45, 0.7));
            }
            text(&(slot + 1).to_string(), r.x + 5.0, r.y + 15.0, 14.0, GOLD);
        }
        for (k, key) in [(0u8, "Q"), (1, "R")] {
            let r = Rect::new(x0 + 8.0 * (bw + gap) + 10.0 + k as f32 * 46.0, y0 + 16.0, 40.0, 40.0);
            let n: u32 = p.bag.iter().filter(|i| i.kind == Kind::Potion(k)).map(|i| i.count).sum();
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.03, 0.05, 0.08, 0.92));
            draw_rectangle(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0, if k == 0 { col(150, 40, 50) } else { col(40, 70, 160) });
            if p.potion_cd > 0.0 {
                draw_rectangle(r.x + 3.0, r.y + 3.0, r.w - 6.0, (r.h - 6.0) * (p.potion_cd / 12.0), Color::new(0.0, 0.0, 0.0, 0.7));
            }
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, EDGE);
            text(key, r.x + 4.0, r.y + 14.0, 14.0, GOLD);
            text_c(&n.to_string(), r.x + 20.0, r.y + 33.0, 17.0, WHITE);
            if u.hover(r) {
                u.over = true;
                u.tip = vec![(if k == 0 { "Glowcap Tonic".into() } else { "Dewdrop Draught".into() }, WHITE), (format!("Restores 40% {}. Brakka sells more.", if k == 0 { "health" } else { "mana" }), DIM)];
                if u.click {
                    acts.push(Act::Drink(k));
                }
            }
        }
        // ---- cast bar
        if let Some(c) = &p.cast {
            let w = 330.0;
            bar((sw - w) * 0.5, y0 - 34.0, w, 20.0, c.t / c.total, school_col(SPELLS[c.spell].school), SPELLS[c.spell].name);
        }
        // ---- xp bar
        let need = xp_for(p.level) as f32;
        bar(0.0, sh - 14.0, sw, 14.0, if p.level >= MAX_LEVEL { 1.0 } else { p.xp as f32 / need }, col(140, 90, 220), &if p.level >= MAX_LEVEL { "Max level".to_string() } else { format!("Level {}   {} / {} xp", p.level, p.xp, need as u32) });

        // ---- menu buttons
        let labels = [("C Bag", 0u8, p.attr_points > 0), ("N Skills", 1, p.skill_points > 0), ("P Spells", 2, false), ("L Quests", 3, false), ("M Map", 4, false), ("H Help", 5, false)];
        for (i, (l, id, ping)) in labels.iter().enumerate() {
            let r = Rect::new(sw - 16.0 - (6 - i) as f32 * 92.0, sh - 54.0, 88.0, 28.0);
            if u.button(r, l, true) {
                acts.push(Act::Toggle(*id));
            }
            if *ping {
                let a = 0.6 + 0.4 * (self.t * 5.0).sin();
                draw_circle(r.x + r.w - 6.0, r.y + 6.0, 6.0, cola(GOLD, a));
                text_c("+", r.x + r.w - 6.0, r.y + 11.0, 16.0, BLACK);
            }
        }

        // ---- prompts
        if self.ui.dialog.is_none() && p.alive() {
            if let Some(n) = self.npcs.iter().filter(|n| n.pos.distance(p.pos) < 4.5).min_by(|a, b| a.pos.distance(p.pos).total_cmp(&b.pos.distance(p.pos))) {
                text_c(&format!("[E] Talk to {}", n.name), sw * 0.5, y0 - 50.0, 22.0, WHITE);
            }
        }
        if self.ui.banner.1 > 0.0 {
            let a = self.ui.banner.1.min(1.0);
            text_c(&self.ui.banner.0, sw * 0.5, sh * 0.23, 46.0, cola(GOLD, a));
        }
        if self.ui.msg.1 > 0.0 {
            text_c(&self.ui.msg.0, sw * 0.5, sh * 0.66, 24.0, cola(col(255, 110, 90), self.ui.msg.1.min(1.0)));
        }
    }

    fn ui_inv(&self, u: &mut U, acts: &mut Vec<Act>) {
        let p = &self.p;
        let r = Rect::new(40.0, 112.0, 826.0, 520.0);
        u.panel(r, "Character and Bag");
        let shop = matches!(self.ui.dialog, Some(Dialog::Shop(_)));
        let ench = matches!(self.ui.dialog, Some(Dialog::Enchant));

        // equipment
        text("Worn", 56.0, 164.0, 18.0, GOLD);
        for (i, slot) in SLOTS.iter().enumerate() {
            let y = 174.0 + i as f32 * 36.0;
            let row = Rect::new(54.0, y, 262.0, 34.0);
            let sel = self.ui.selected == Some(ItemRef::Equip(i));
            if u.hover(row) || sel {
                draw_rectangle(row.x, row.y, row.w, row.h, Color::new(0.2, 0.4, 0.45, if sel { 0.6 } else { 0.3 }));
            }
            match &p.equip[i] {
                Some(it) => {
                    let note = if ench { "Click to put on the enchanting table" } else { "Click to take off" };
                    let hit = u.icon(Rect::new(56.0, y + 2.0, 30.0, 30.0), it, note);
                    let mut name = it.display_name();
                    if name.len() > 27 {
                        name.truncate(26);
                        name.push('~');
                    }
                    text(&name, 94.0, y + 22.0, 15.0, it.rarity.color());
                    if u.hover(row) {
                        u.tip = item_tip(it, note);
                    }
                    if hit || (u.hover(row) && u.click) {
                        acts.push(if ench { Act::Select(ItemRef::Equip(i)) } else { Act::Unequip(i) });
                    }
                }
                None => {
                    draw_rectangle_lines(56.0, y + 2.0, 30.0, 30.0, 1.0, Color::new(0.3, 0.4, 0.45, 0.7));
                    text(&format!("{}: nothing", slot.name()), 94.0, y + 22.0, 15.0, DIM);
                }
            }
        }

        // attributes
        let ax = 336.0;
        text(&format!("Attributes{}", if p.attr_points > 0 { format!("  +{}", p.attr_points) } else { String::new() }), ax, 164.0, 18.0, GOLD);
        for (i, a) in ATTRS.iter().enumerate() {
            let y = 176.0 + i as f32 * 27.0;
            let row = Rect::new(ax - 4.0, y, 176.0, 25.0);
            let total = p.d.raw[i];
            text(a.name(), ax, y + 18.0, 16.0, WHITE);
            text(&format!("{:.0}", total), ax + 96.0, y + 18.0, 16.0, if total > p.attrs[i] as f32 { col(140, 255, 160) } else { WHITE });
            if u.hover(row) {
                u.tip = vec![(a.name().to_string(), GOLD), (ATTR_HELP[i].to_string(), WHITE), (format!("{} base, {:.0} from gear and skills", p.attrs[i], total - p.attrs[i] as f32), DIM)];
            }
            if p.attr_points > 0 && u.button(Rect::new(ax + 136.0, y + 2.0, 24.0, 21.0), "+", true) {
                acts.push(Act::AttrUp(i));
            }
        }
        let d = &p.d;
        let lines = [
            format!("Health {:.0}   Mana {:.0}", d.hp_max, d.mana_max),
            format!("Spell power {:.0}", d.spell_power),
            format!("Crit {:.1}%  x{:.2}", d.crit, d.crit_mult),
            format!("Cast speed +{:.0}%", d.haste),
            format!("Armour {:.0} (-{:.0}% dmg)", d.armor, d.mitigation(p.level) * 100.0),
            format!("Regen {:.1} hp  {:.1} mana /s", d.hp_regen, d.mana_regen),
            format!("Run speed {:.1} m/s", d.move_speed),
            format!("Magic find +{:.0}%", d.magic_find),
            format!("Spore x{:.2}  Arcane x{:.2}", d.school[0] * d.dmg_mult, d.school[1] * d.dmg_mult),
            format!("Tide x{:.2}  Cooldowns +{:.0}%", d.school[2] * d.dmg_mult, d.cdr),
        ];
        for (i, l) in lines.iter().enumerate() {
            text(l, ax, 364.0 + i as f32 * 19.0, 15.0, col(200, 220, 230));
        }
        let ks: Vec<&str> = [Keystone::BloodMagic, Keystone::ArcaneEcho, Keystone::Pandemic, Keystone::DeepFreeze, Keystone::ManaShield, Keystone::GlassCannon].iter().filter(|k| d.has(**k)).map(|k| k.name()).collect();
        if !ks.is_empty() {
            for (i, l) in wrap(&format!("Keystones: {}", ks.join(", ")), 180.0, 14.0).iter().enumerate() {
                text(l, ax, 560.0 + i as f32 * 16.0, 14.0, GOLD);
            }
        }

        // bag
        let bx = 536.0;
        text(&format!("Bag  {}/{}", p.bag.len(), BAG_SIZE), bx, 164.0, 18.0, GOLD);
        for i in 0..BAG_SIZE {
            let cell = Rect::new(bx + (i % 6) as f32 * 52.0, 174.0 + (i / 6) as f32 * 52.0, 48.0, 48.0);
            if let Some(it) = p.bag.get(i) {
                let note = if shop {
                    if matches!(it.kind, Kind::Quest(_)) { "" } else { "Click to sell" }
                } else if ench {
                    match it.kind {
                        Kind::Gem => "Click to socket into the item on the table",
                        Kind::Gear(_) => "Click to put on the enchanting table",
                        _ => "",
                    }
                } else {
                    match it.kind {
                        Kind::Gear(_) => "Click to wear",
                        Kind::Potion(_) => "Click to drink",
                        Kind::Gem => "Take gems to Quilla the enchanter",
                        Kind::Quest(_) => "",
                    }
                };
                if self.ui.selected == Some(ItemRef::Bag(i)) {
                    draw_rectangle(cell.x - 3.0, cell.y - 3.0, 54.0, 54.0, GOLD);
                }
                if u.icon(cell, it, note) {
                    acts.push(if shop {
                        Act::Sell(i)
                    } else if ench {
                        if it.kind == Kind::Gem { Act::InsertGem(i) } else { Act::Select(ItemRef::Bag(i)) }
                    } else if it.slot().is_some() {
                        Act::Equip(i)
                    } else {
                        Act::Use(i)
                    });
                }
            } else {
                draw_rectangle_lines(cell.x, cell.y, cell.w, cell.h, 1.0, Color::new(0.25, 0.35, 0.4, 0.6));
            }
        }
        text(&format!("{} gold", p.gold), bx, 462.0, 19.0, GOLD);
        text(&format!("{} arcane dust", p.dust), bx + 130.0, 462.0, 19.0, col(190, 150, 255));
        let hint = if shop { "Shop open: click bag items to sell them." } else if ench { "Enchanting: click gear to select it, gems to socket them." } else { "Click gear to wear it. Take off your robe and see what happens." };
        for (i, l) in wrap(hint, 300.0, 15.0).iter().enumerate() {
            text(l, bx, 490.0 + i as f32 * 17.0, 15.0, DIM);
        }
    }

    fn ui_tree(&mut self, u: &mut U, acts: &mut Vec<Act>) {
        let (sw, sh) = (screen_width(), screen_height());
        let r = Rect::new(50.0, 44.0, sw - 100.0, sh - 110.0);
        u.panel(r, &format!("The Mycelium  -  {} skill point{} to spend, {} spent", self.p.skill_points, if self.p.skill_points == 1 { "" } else { "s" }, self.tree.spent()));
        if u.hover(r) {
            let wheel = mouse_wheel().1;
            if wheel != 0.0 {
                self.ui.tree_zoom = (self.ui.tree_zoom * if wheel > 0.0 { 1.12 } else { 0.89 }).clamp(0.45, 2.4);
            }
            if is_mouse_button_down(MouseButton::Left) && !u.click {
                self.ui.tree_pan += u.m - self.ui.prev_mouse;
            }
        }
        self.ui.prev_mouse = u.m;
        let scale = (r.h.min(r.w) / 19.5) * self.ui.tree_zoom;
        let c = vec2(r.x + r.w * 0.5, r.y + r.h * 0.5 + 12.0) + self.ui.tree_pan;
        let at = |p: Vec2| c + p * scale;
        let inside = |p: Vec2| p.x > r.x + 6.0 && p.x < r.x + r.w - 6.0 && p.y > r.y + 34.0 && p.y < r.y + r.h - 6.0;
        // sector washes and names
        for s in 0..3 {
            let a = -std::f32::consts::TAU / 4.0 + (s as f32 + 0.5) * std::f32::consts::TAU / 3.0;
            let p = at(vec2(a.cos(), a.sin()) * 9.6);
            if inside(p) {
                text_c(&SCHOOLS[s].to_uppercase(), p.x, p.y, 26.0 * self.ui.tree_zoom.max(0.7), cola(school_col(s), 0.8));
            }
        }
        let t = &self.tree;
        for (i, n) in t.nodes.iter().enumerate() {
            for &l in &n.links {
                if l < i {
                    continue;
                }
                let (a, b) = (at(n.pos), at(t.nodes[l].pos));
                if !inside(a) || !inside(b) {
                    continue;
                }
                let (ta, tb) = (t.taken[i], t.taken[l]);
                let (col_, w) = if ta && tb { (GOLD, 4.0) } else if ta || tb { (Color::new(0.5, 0.7, 0.7, 0.9), 2.5) } else { (Color::new(0.25, 0.32, 0.38, 0.8), 1.5) };
                draw_line(a.x, a.y, b.x, b.y, w, col_);
            }
        }
        let mut hovered = None;
        for (i, n) in t.nodes.iter().enumerate() {
            let p = at(n.pos);
            if !inside(p) {
                continue;
            }
            let rad = match n.kind {
                NodeKind::Start => 0.3,
                NodeKind::Small => 0.2,
                NodeKind::Notable => 0.31,
                NodeKind::Keystone(_) => 0.42,
            } * scale;
            let sc = school_col(n.sector);
            let can = t.can_take(i);
            let hot = p.distance(u.m) < rad + 3.0;
            if t.taken[i] {
                draw_circle(p.x, p.y, rad + 3.0, GOLD);
                draw_circle(p.x, p.y, rad, sc);
            } else {
                draw_circle(p.x, p.y, rad + 2.0, if can { cola(WHITE, 0.6 + 0.4 * (self.t * 4.0).sin()) } else { Color::new(0.3, 0.36, 0.42, 1.0) });
                draw_circle(p.x, p.y, rad, scalec(sc, if can { 0.45 } else { 0.2 }));
            }
            if let NodeKind::Keystone(_) = n.kind {
                draw_poly_lines(p.x, p.y, 6, rad + 6.0, self.t * 20.0, 2.0, GOLD);
            }
            if hot {
                hovered = Some(i);
                draw_circle_lines(p.x, p.y, rad + 5.0, 2.0, WHITE);
            }
        }
        if let Some(i) = hovered {
            let n = &t.nodes[i];
            let mut tip: Tip = vec![(n.name.clone(), school_col(n.sector))];
            match n.kind {
                NodeKind::Start => tip.push(("Where every mage begins.".into(), DIM)),
                NodeKind::Keystone(k) => {
                    tip.push(("Keystone".into(), GOLD));
                    for l in wrap(k.desc(), 300.0, 16.0) {
                        tip.push((l, WHITE));
                    }
                }
                _ => {
                    if n.kind == NodeKind::Notable {
                        tip.push(("Notable".into(), GOLD));
                    }
                    for m in &n.mods {
                        tip.push((m.text(), WHITE));
                    }
                }
            }
            tip.push(if t.taken[i] {
                ("Allocated".into(), col(140, 255, 160))
            } else if !t.can_take(i) {
                ("Not connected to your web yet".into(), col(255, 110, 90))
            } else if self.p.skill_points == 0 {
                ("No skill points. Level up or finish quests.".into(), col(255, 110, 90))
            } else {
                ("Click to allocate".into(), col(140, 255, 160))
            });
            u.tip = tip;
            if u.click {
                acts.push(Act::TakeNode(i));
            }
        }
        let spent = self.tree.spent() as u32;
        if u.button(Rect::new(r.x + r.w - 250.0, r.y + r.h - 40.0, 236.0, 30.0), &format!("Respec all ({} gold)", spent * 15), spent > 0 && self.p.gold >= spent * 15) {
            acts.push(Act::ResetTree);
        }
        text("Drag to pan, wheel to zoom. Each ring outward is stronger. Six keystones change the rules.", r.x + 14.0, r.y + r.h - 18.0, 15.0, DIM);
    }

    fn ui_log(&self, u: &mut U) {
        let sw = screen_width();
        let r = Rect::new(sw - 480.0, 300.0, 460.0, 480.0);
        u.panel(r, "Quest Log");
        let mut y = r.y + 52.0;
        for (i, q) in QUESTS.iter().enumerate() {
            let st = self.quests.state[i];
            if st == QState::Locked {
                continue;
            }
            let (tag, c) = match st {
                QState::Active if self.quests.ready(i) => ("Ready", col(140, 255, 160)),
                QState::Active => ("Active", GOLD),
                QState::Available => ("Offered", col(150, 190, 255)),
                _ => ("Done", DIM),
            };
            text(&format!("[{tag}] {}", q.name), r.x + 14.0, y, 18.0, c);
            y += 19.0;
            match st {
                QState::Active => {
                    for l in wrap(q.text, r.w - 40.0, 14.0) {
                        text(&l, r.x + 24.0, y, 14.0, col(200, 210, 215));
                        y += 15.0;
                    }
                    let line = if self.quests.ready(i) { format!("Return to {}", self.npcs[q.turn_in].name) } else { format!("{}: {}/{}", q.obj_text, self.quests.progress[i], q.obj.need()) };
                    text(&line, r.x + 24.0, y + 3.0, 16.0, WHITE);
                    y += 20.0;
                    text(&format!("Reward: {}, {} xp", q.reward_text, q.xp), r.x + 24.0, y + 1.0, 14.0, col(230, 200, 120));
                    y += 18.0;
                }
                QState::Available => {
                    text(&format!("Speak to {}", self.npcs[q.giver].name), r.x + 24.0, y, 14.0, DIM);
                    y += 16.0;
                }
                _ => {}
            }
            y += 8.0;
        }
    }

    fn ui_book(&self, u: &mut U, acts: &mut Vec<Act>) {
        let (sw, sh) = (screen_width(), screen_height());
        let r = Rect::new((sw - 760.0) * 0.5, (sh - 500.0) * 0.4, 760.0, 500.0);
        u.panel(r, "Spellbook");
        const KEYS: [KeyCode; 8] = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7, KeyCode::Key8];
        for school in 0..3 {
            let x = r.x + 16.0 + school as f32 * 246.0;
            text_c(&format!("{}{}", SCHOOLS[school], if school == self.p.school { "  (your school, +15%)" } else { "" }), x + 116.0, r.y + 54.0, 18.0, school_col(school));
            for (row, si) in (0..12).filter(|&i| SPELLS[i].school == school).enumerate() {
                let s = &SPELLS[si];
                let b = Rect::new(x, r.y + 66.0 + row as f32 * 96.0, 232.0, 88.0);
                let known = self.p.level >= s.unlock;
                let hot = u.hover(b);
                draw_rectangle(b.x, b.y, b.w, b.h, scalec(school_col(school), if !known { 0.07 } else if hot { 0.32 } else { 0.2 }));
                draw_rectangle_lines(b.x, b.y, b.w, b.h, 1.5, if known { school_col(school) } else { Color::new(0.3, 0.3, 0.35, 1.0) });
                text(s.name, b.x + 10.0, b.y + 24.0, 19.0, if known { WHITE } else { DIM });
                text(&if known { format!("{:.0} mana", s.mana * self.p.d.cost_mult) } else { format!("Learned at level {}", s.unlock) }, b.x + 10.0, b.y + 44.0, 14.0, DIM);
                for (i, l) in wrap(s.desc, 212.0, 13.0).iter().take(2).enumerate() {
                    text(l, b.x + 10.0, b.y + 62.0 + i as f32 * 14.0, 13.0, col(200, 210, 200));
                }
                if let Some(slot) = self.p.hotbar.iter().position(|h| *h == Some(si)) {
                    draw_rectangle(b.x + b.w - 30.0, b.y + 6.0, 24.0, 22.0, GOLD);
                    text_c(&(slot + 1).to_string(), b.x + b.w - 18.0, b.y + 23.0, 18.0, BLACK);
                }
                if hot {
                    u.tip = spell_tip(self, si);
                    for (slot, k) in KEYS.iter().enumerate() {
                        if is_key_pressed(*k) {
                            acts.push(Act::Bind(slot, si));
                        }
                    }
                }
            }
        }
        text_c("Hover a spell and press 1-8 to put it on your bar.", r.x + r.w * 0.5, r.y + r.h - 14.0, 16.0, GOLD);
    }

    fn ui_map(&self, u: &mut U) {
        let (sw, sh) = (screen_width(), screen_height());
        let s = (sw.min(sh) - 220.0).min(680.0);
        let r = Rect::new((sw - s) * 0.5 - 12.0, (sh - s) * 0.45 - 40.0, s + 24.0, s + 52.0);
        u.panel(r, "The Sporefen");
        let (x, y) = (r.x + 12.0, r.y + 40.0);
        draw_texture_ex(&self.world.map_tex, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(s, s)), ..Default::default() });
        let at = |wx: f32, wz: f32| vec2(x + (wx + HALF) / (2.0 * HALF) * s, y + (wz + HALF) / (2.0 * HALF) * s);
        for (name, wx, wz) in [("Glimmercap", 0.0, -14.0), ("The Drowned Bog", -110.0, 60.0), ("Emberglow Grove", 120.0, 20.0), ("Mirejaw's Hollow", HOLLOW.x, HOLLOW.y - 20.0)] {
            let p = at(wx, wz);
            text_c(name, p.x, p.y, 18.0, GOLD);
        }
        let boss = at(HOLLOW.x, HOLLOW.y);
        draw_circle(boss.x, boss.y, 6.0, col(255, 70, 60));
        for n in &self.npcs {
            if let Role::Quest(id) = n.role {
                let p = at(n.pos.x, n.pos.z);
                let (ti, of) = self.quests.for_npc(id);
                draw_circle(p.x, p.y, 4.0, if ti.is_some() || of.is_some() { GOLD } else { col(120, 255, 140) });
            }
        }
        let p = at(self.p.pos.x, self.p.pos.z);
        let f = vec2(self.p.yaw.sin(), self.p.yaw.cos());
        let sd = vec2(f.y, -f.x);
        draw_triangle(p + f * 11.0, p - f * 6.0 + sd * 7.0, p - f * 6.0 - sd * 7.0, WHITE);
        text("You are the white arrow. Lurkers west and south, bats on the fringes, striders east, the giant north.", x, y + s + 0.0 - 6.0, 14.0, WHITE);
    }

    fn ui_help(&self, u: &mut U) {
        let (sw, sh) = (screen_width(), screen_height());
        let r = Rect::new((sw - 560.0) * 0.5, (sh - 470.0) * 0.4, 560.0, 470.0);
        u.panel(r, "Keys");
        let rows = [
            ("W A S D", "move (relative to the camera)"),
            ("Right mouse drag / arrow keys", "turn the camera"),
            ("Mouse wheel", "zoom"),
            ("V", "first person / third person"),
            ("Space", "jump"),
            ("Tab or click", "target an enemy"),
            ("1 - 8", "cast spells (stand still for cast times)"),
            ("Q / R", "drink a health / mana potion"),
            ("E or click", "talk to someone nearby"),
            ("C", "character sheet and bag"),
            ("N", "the Mycelium (skill web)"),
            ("P", "spellbook (hover a spell, press 1-8 to bind)"),
            ("L", "quest log"),
            ("M", "map"),
            ("F10", "hide the interface"),
            ("Esc", "close windows / clear target"),
        ];
        for (i, (k, d)) in rows.iter().enumerate() {
            let y = r.y + 56.0 + i as f32 * 25.0;
            text(k, r.x + 18.0, y, 17.0, GOLD);
            text(d, r.x + 270.0, y, 17.0, WHITE);
        }
    }

    fn ui_dialog(&self, u: &mut U, acts: &mut Vec<Act>) {
        let (sw, sh) = (screen_width(), screen_height());
        match &self.ui.dialog {
            None => {}
            Some(Dialog::Talk(ni)) => {
                let n = &self.npcs[*ni];
                let Role::Quest(id) = n.role else { return };
                let r = Rect::new((sw - 700.0) * 0.5, sh - 420.0, 700.0, 262.0);
                u.panel(r, &format!("{}  <{}>", n.name, n.title));
                let (turn_in, offer) = self.quests.for_npc(id);
                let waiting = (0..QUESTS.len()).find(|&i| QUESTS[i].giver == id && self.quests.state[i] == QState::Active && !self.quests.ready(i));
                let (body, extra): (String, String) = if let Some(q) = turn_in {
                    (QUESTS[q].done_text.to_string(), format!("Reward: {}, {} xp, {} gold, +1 skill point", QUESTS[q].reward_text, QUESTS[q].xp, QUESTS[q].gold))
                } else if let Some(q) = offer {
                    (QUESTS[q].text.to_string(), format!("Quest: {}  -  Reward: {}", QUESTS[q].name, QUESTS[q].reward_text))
                } else if let Some(q) = waiting {
                    (format!("How goes it? ({}: {}/{})", QUESTS[q].obj_text, self.quests.progress[q], QUESTS[q].obj.need()), String::new())
                } else {
                    (
                        match id {
                            NPC_ELDER => "The Elder Cap has stood ten thousand years. It will stand ten thousand more, if we look after the marsh.",
                            NPC_TAILOR => "Finest threads in the fen. Mossweave, bogsilk, long johns for the cold nights. Have a look.",
                            NPC_VENDOR => "Tonics, staves, trinkets. If it glows, I sell it.",
                            _ => "Bring me gear, dust and gold. I can enchant it, cut sockets into it, reforge it, or grind it back to dust.",
                        }
                        .to_string(),
                        String::new(),
                    )
                };
                let mut y = r.y + 54.0;
                for l in wrap(&body, r.w - 40.0, 18.0) {
                    text(&l, r.x + 20.0, y, 18.0, WHITE);
                    y += 21.0;
                }
                if !extra.is_empty() {
                    for l in wrap(&extra, r.w - 40.0, 16.0) {
                        text(&l, r.x + 20.0, y + 8.0, 16.0, GOLD);
                        y += 18.0;
                    }
                }
                let mut bx = r.x + 20.0;
                let by = r.y + r.h - 46.0;
                let mut btn = |u: &mut U, label: &str, w: f32| -> bool {
                    let hit = u.button(Rect::new(bx, by, w, 32.0), label, true);
                    bx += w + 10.0;
                    hit
                };
                if let Some(q) = turn_in {
                    if btn(u, "Complete quest", 170.0) {
                        acts.push(Act::Complete(q));
                    }
                } else if let Some(q) = offer {
                    if btn(u, "Accept quest", 150.0) {
                        acts.push(Act::Accept(q));
                    }
                }
                match id {
                    NPC_TAILOR | NPC_VENDOR => {
                        if btn(u, "Browse wares", 150.0) {
                            acts.push(Act::OpenShop(*ni));
                        }
                    }
                    NPC_ENCHANTER => {
                        if btn(u, "Upgrade gear", 150.0) {
                            acts.push(Act::OpenEnchant);
                        }
                        if btn(u, "Buy gems", 110.0) {
                            acts.push(Act::OpenShop(*ni));
                        }
                    }
                    _ => {}
                }
                if btn(u, "Goodbye", 110.0) {
                    acts.push(Act::Close);
                }
            }
            Some(Dialog::Shop(ni)) => {
                let n = &self.npcs[*ni];
                let r = Rect::new(884.0f32.min(sw - 440.0), 112.0, 430.0, 520.0);
                u.panel(r, &format!("{}'s wares", n.name));
                for (i, it) in n.stock.iter().enumerate() {
                    let y = r.y + 40.0 + i as f32 * 33.0;
                    if y > r.y + r.h - 80.0 {
                        break;
                    }
                    let row = Rect::new(r.x + 8.0, y, r.w - 16.0, 31.0);
                    let afford = self.p.gold >= it.value;
                    if u.hover(row) {
                        draw_rectangle(row.x, row.y, row.w, row.h, Color::new(0.2, 0.4, 0.45, 0.35));
                    }
                    let hit = u.icon(Rect::new(row.x + 2.0, y + 1.0, 29.0, 29.0), it, "Click to buy");
                    let mut name = it.display_name();
                    if name.len() > 30 {
                        name.truncate(29);
                        name.push('~');
                    }
                    text(&name, row.x + 40.0, y + 21.0, 15.0, it.rarity.color());
                    text(&format!("{}g", it.value), row.x + row.w - 52.0, y + 21.0, 16.0, if afford { GOLD } else { col(255, 100, 90) });
                    if u.hover(row) {
                        u.tip = item_tip(it, "Click to buy");
                        if hit || u.click {
                            acts.push(Act::Buy(*ni, i));
                        }
                    }
                }
                text(&format!("You have {} gold. Click items in your bag to sell.", self.p.gold), r.x + 12.0, r.y + r.h - 54.0, 15.0, DIM);
                if u.button(Rect::new(r.x + 12.0, r.y + r.h - 42.0, 110.0, 30.0), "Back", true) {
                    acts.push(Act::Back(*ni));
                }
            }
            Some(Dialog::Enchant) => {
                let r = Rect::new(884.0f32.min(sw - 440.0), 112.0, 430.0, 520.0);
                u.panel(r, "Quilla's enchanting table");
                let x = r.x + 16.0;
                let Some(it) = self.ui.selected.and_then(|s| self.item(s)).filter(|i| i.slot().is_some()) else {
                    for (i, l) in wrap("Click a piece of gear, worn or in your bag, to lay it on the table.", r.w - 40.0, 17.0).iter().enumerate() {
                        text(l, x, r.y + 60.0 + i as f32 * 20.0, 17.0, WHITE);
                    }
                    let tips = ["Enchant: +8% to every stat per level, up to +10. Risky past +3.", "Socket: cut a hole, then click a gem in your bag.", "Reforge: reroll one blue stat.", "Salvage: destroy gear for arcane dust."];
                    for (i, l) in tips.iter().enumerate() {
                        text(l, x, r.y + 130.0 + i as f32 * 22.0, 14.0, DIM);
                    }
                    if u.button(Rect::new(x, r.y + r.h - 42.0, 110.0, 30.0), "Back", true) {
                        acts.push(Act::Back(NPC_ENCHANTER));
                    }
                    return;
                };
                u.icon(Rect::new(x, r.y + 40.0, 44.0, 44.0), it, "");
                text(&it.display_name(), x + 54.0, r.y + 60.0, 17.0, it.rarity.color());
                text(&format!("{} {}", it.rarity.name(), it.slot().unwrap().name()), x + 54.0, r.y + 78.0, 14.0, DIM);
                let can = |g: u32, d: u32| self.p.gold >= g && self.p.dust >= d;
                let mut y = r.y + 104.0;
                // enchant
                text("Enchant", x, y, 17.0, GOLD);
                if it.enchant >= MAX_ENCHANT {
                    text("Fully enchanted.", x, y + 20.0, 15.0, WHITE);
                } else {
                    let (g, d) = enchant_cost(it);
                    let ch = enchant_chance(it.enchant);
                    text(&format!("+{} -> +{}   {:.0}% chance{}", it.enchant, it.enchant + 1, ch * 100.0, if it.enchant >= 7 { ", drops a level on failure" } else { "" }), x, y + 20.0, 15.0, if ch < 0.5 { col(255, 150, 110) } else { WHITE });
                    if u.button(Rect::new(x, y + 28.0, 250.0, 28.0), &format!("Enchant ({g} gold, {d} dust)"), can(g, d)) {
                        acts.push(Act::Enchant);
                    }
                }
                y += 76.0;
                // sockets
                text(&format!("Sockets {}/{}", it.sockets.len(), it.rarity.max_sockets()), x, y, 17.0, GOLD);
                for (i, s) in it.sockets.iter().enumerate() {
                    let l = match s {
                        Some((n, m)) => format!("<{}> {}", n, m.text()),
                        None => "< empty: click a gem in your bag >".to_string(),
                    };
                    text(&l, x, y + 20.0 + i as f32 * 17.0, 15.0, if s.is_some() { col(255, 170, 220) } else { DIM });
                }
                y += 24.0 + it.sockets.len() as f32 * 17.0;
                if can_add_socket(it) {
                    let (g, d) = socket_cost(it);
                    if u.button(Rect::new(x, y, 250.0, 28.0), &format!("Cut a socket ({g} gold, {d} dust)"), can(g, d)) {
                        acts.push(Act::AddSocket);
                    }
                    y += 34.0;
                }
                y += 14.0;
                // reforge
                text("Reforge", x, y, 17.0, GOLD);
                let (g, d) = reforge_cost(it);
                if it.affixes.is_empty() {
                    text("Common gear has nothing to reforge.", x, y + 20.0, 15.0, DIM);
                    y += 26.0;
                } else {
                    text(&format!("Reroll one stat: {g} gold, {d} dust"), x, y + 18.0, 14.0, DIM);
                    for (i, m) in it.affixes.iter().enumerate() {
                        let yy = y + 26.0 + i as f32 * 28.0;
                        text(&md(m.stat, m.val * it.enchant_mult()).text(), x + 84.0, yy + 18.0, 15.0, col(120, 180, 255));
                        if u.button(Rect::new(x, yy, 74.0, 24.0), "Reroll", can(g, d)) {
                            acts.push(Act::Reforge(i));
                        }
                    }
                    y += 30.0 + it.affixes.len() as f32 * 28.0;
                }
                y += 14.0;
                if matches!(self.ui.selected, Some(ItemRef::Bag(_))) {
                    if u.button(Rect::new(x, y, 250.0, 28.0), &format!("Salvage for {} dust", salvage_yield(it)), true) {
                        acts.push(Act::Salvage);
                    }
                } else {
                    text("Take it off to salvage it.", x, y + 16.0, 14.0, DIM);
                }
                text(&format!("{} gold, {} dust", self.p.gold, self.p.dust), x + 130.0, r.y + r.h - 22.0, 16.0, GOLD);
                if u.button(Rect::new(x, r.y + r.h - 42.0, 110.0, 30.0), "Back", true) {
                    acts.push(Act::Back(NPC_ENCHANTER));
                }
            }
            Some(Dialog::Reward(_, items)) => {
                let r = Rect::new((sw - 720.0) * 0.5, sh - 440.0, 720.0, 290.0);
                u.panel(r, "Pim holds up four pairs. Choose your underwear.");
                for (i, it) in items.iter().enumerate() {
                    let b = Rect::new(r.x + 16.0 + i as f32 * 174.0, r.y + 44.0, 166.0, 228.0);
                    let hot = u.hover(b);
                    draw_rectangle(b.x, b.y, b.w, b.h, Color::new(0.1, 0.2, 0.25, if hot { 0.9 } else { 0.5 }));
                    draw_rectangle_lines(b.x, b.y, b.w, b.h, 2.0, if hot { GOLD } else { EDGE });
                    u.icon(Rect::new(b.x + 51.0, b.y + 12.0, 64.0, 64.0), it, "Click to choose");
                    text_c(CUTS[it.cut as usize], b.x + 83.0, b.y + 100.0, 20.0, WHITE);
                    for (k, m) in it.mods().iter().enumerate() {
                        text_c(&m.text(), b.x + 83.0, b.y + 124.0 + k as f32 * 18.0, 15.0, col(140, 255, 160));
                    }
                    let blurb = ["Light and free. For dodging.", "Roomy. For long days.", "Bold. For the mighty.", "Buttoned to the neck. For calm."][it.cut as usize % 4];
                    for (k, l) in wrap(blurb, 150.0, 14.0).iter().enumerate() {
                        text_c(l, b.x + 83.0, b.y + 180.0 + k as f32 * 15.0, 14.0, DIM);
                    }
                    if hot && u.click {
                        acts.push(Act::Choose(i));
                    }
                }
            }
        }
    }

    fn pay(&mut self, gold: u32, dust: u32) -> bool {
        if self.p.gold < gold || self.p.dust < dust {
            self.warn("You cannot afford that");
            return false;
        }
        self.p.gold -= gold;
        self.p.dust -= dust;
        true
    }

    pub fn apply(&mut self, a: Act) {
        match a {
            Act::Equip(i) => self.equip_from_bag(i),
            Act::Unequip(s) => self.unequip(s),
            Act::Use(i) => match self.p.bag.get(i).map(|it| it.kind) {
                Some(Kind::Potion(k)) => self.drink(k),
                Some(Kind::Gem) => self.warn("Take gems to Quilla the enchanter"),
                _ => {}
            },
            Act::Drink(k) => self.drink(k),
            Act::Sell(i) => {
                if let Some(it) = self.p.bag.get(i) {
                    if matches!(it.kind, Kind::Quest(_)) {
                        self.warn("You cannot sell that");
                        return;
                    }
                    let v = it.sell_value() * it.count;
                    let name = it.display_name();
                    self.p.bag.remove(i);
                    self.p.gold += v;
                    self.ui.selected = None;
                    self.say(Chat::Loot, format!("Sold [{name}] for {v} gold."));
                }
            }
            Act::Buy(n, i) => {
                let Some(it) = self.npcs[n].stock.get(i).cloned() else { return };
                if self.p.gold < it.value {
                    self.warn("Not enough gold");
                    return;
                }
                let gear = it.slot().is_some();
                let price = it.value;
                if self.give(it, true) {
                    self.p.gold -= price;
                    if gear {
                        self.npcs[n].stock.remove(i);
                    }
                }
            }
            Act::AttrUp(i) => {
                if self.p.attr_points > 0 {
                    self.p.attr_points -= 1;
                    self.p.attrs[i] += 1;
                    self.recalc();
                }
            }
            Act::TakeNode(i) => {
                if self.p.skill_points > 0 && self.tree.take(i) {
                    self.p.skill_points -= 1;
                    self.recalc();
                    if let NodeKind::Keystone(k) = self.tree.nodes[i].kind {
                        self.say(Chat::System, format!("Keystone allocated: {}. {}", k.name(), k.desc()));
                    }
                }
            }
            Act::ResetTree => {
                let spent = self.tree.spent() as u32;
                if self.pay(spent * 15, 0) {
                    self.tree.reset();
                    self.p.skill_points += spent;
                    self.recalc();
                    self.say(Chat::System, format!("The mycelium lets go. {spent} skill points refunded."));
                }
            }
            Act::Bind(slot, spell) => self.bind(slot, spell),
            Act::Cast(si) => self.try_cast(si),
            Act::Accept(q) => self.accept_quest(q),
            Act::Complete(q) => {
                if q == 0 {
                    let dye = self.p.equip[Slot::Underwear as usize].as_ref().map(|i| i.tint);
                    let items = (0..4u8).map(|cut| make_gear(&mut self.rng, 2, Slot::Underwear, Rarity::Uncommon, Some(cut), dye)).collect();
                    self.ui.dialog = Some(Dialog::Reward(0, items));
                } else {
                    self.complete_quest(q, None);
                }
            }
            Act::Choose(i) => {
                if let Some(Dialog::Reward(q, mut items)) = self.ui.dialog.take() {
                    let it = items.swap_remove(i.min(items.len() - 1));
                    self.complete_quest(q, Some(it));
                    self.say(Chat::Say, "Pim says: A fine choice. Put it on from your bag (C), then the robe over the top.".into());
                    self.ui.inv = true;
                }
            }
            Act::OpenShop(n) => {
                self.ui.dialog = Some(Dialog::Shop(n));
                self.ui.inv = true;
            }
            Act::OpenEnchant => {
                self.ui.dialog = Some(Dialog::Enchant);
                self.ui.inv = true;
                self.ui.selected = None;
            }
            Act::Back(n) => {
                self.ui.dialog = Some(Dialog::Talk(n));
                self.ui.selected = None;
            }
            Act::Close => {
                self.ui.dialog = None;
                self.ui.selected = None;
            }
            Act::Select(r) => {
                if self.item(r).is_some_and(|i| i.slot().is_some()) {
                    self.ui.selected = Some(r);
                }
            }
            Act::Enchant => {
                let Some(sel) = self.ui.selected else { return };
                let Some(it) = self.item(sel) else { return };
                if it.enchant >= MAX_ENCHANT {
                    return;
                }
                let (g, d) = enchant_cost(it);
                if !self.pay(g, d) {
                    return;
                }
                let roll = self.rng.f();
                let res = try_enchant(self.item_mut(sel).unwrap(), roll);
                let name = self.item(sel).unwrap().display_name();
                let pos = self.npcs[NPC_ENCHANTER].pos + vec3(1.8, 1.4, 0.0);
                match res {
                    EnchantResult::Success => {
                        self.say(Chat::Loot, format!("The enchantment takes: [{name}]"));
                        self.burst(pos, col(200, 140, 255), 40, 3.0, 0.14, 1.0);
                        if self.quests.on_enchant() {
                            self.say(Chat::System, "Tempered by the Marsh: return to Quilla".into());
                        }
                    }
                    EnchantResult::Fail => {
                        self.say(Chat::Combat, format!("The enchantment fizzles. [{name}] is unchanged."));
                        self.burst(pos, col(120, 120, 130), 20, 2.0, 0.12, 0.7);
                    }
                    EnchantResult::Downgrade => {
                        self.say(Chat::Combat, format!("The enchantment backfires! Now [{name}]."));
                        self.burst(pos, col(255, 90, 70), 30, 3.0, 0.14, 0.8);
                    }
                }
                self.recalc();
            }
            Act::AddSocket => {
                let Some(sel) = self.ui.selected else { return };
                let Some(it) = self.item(sel) else { return };
                if !can_add_socket(it) {
                    return;
                }
                let (g, d) = socket_cost(it);
                if self.pay(g, d) {
                    self.item_mut(sel).unwrap().sockets.push(None);
                    self.say(Chat::Loot, "Quilla cuts a clean socket into the item.".into());
                }
            }
            Act::InsertGem(gi) => {
                let Some(mut sel) = self.ui.selected else {
                    self.warn("Select a piece of gear first");
                    return;
                };
                let free = self.item(sel).and_then(|it| it.sockets.iter().position(|s| s.is_none()));
                let Some(free) = free else {
                    self.warn("No empty socket. Cut one first.");
                    return;
                };
                let before = self.p.bag.len();
                let Some(gem) = self.take_from_bag(gi, 1) else { return };
                // removing a stack shifts the bag
                if let ItemRef::Bag(j) = sel {
                    if self.p.bag.len() < before && gi < j {
                        sel = ItemRef::Bag(j - 1);
                        self.ui.selected = Some(sel);
                    }
                }
                let entry = (gem.name.clone(), gem.base[0]);
                if let Some(it) = self.item_mut(sel) {
                    it.sockets[free] = Some(entry);
                }
                self.say(Chat::Loot, format!("[{}] clicks into the socket.", gem.name));
                self.recalc();
            }
            Act::Reforge(k) => {
                let Some(sel) = self.ui.selected else { return };
                let Some(it) = self.item(sel) else { return };
                let (g, d) = reforge_cost(it);
                if self.pay(g, d) {
                    let mut rng = self.rng.clone();
                    reforge(self.item_mut(sel).unwrap(), k, &mut rng);
                    self.rng = rng;
                    self.recalc();
                }
            }
            Act::Salvage => {
                if let Some(ItemRef::Bag(i)) = self.ui.selected {
                    if let Some(it) = self.p.bag.get(i) {
                        let n = salvage_yield(it);
                        let name = it.display_name();
                        self.p.bag.remove(i);
                        self.p.dust += n;
                        self.ui.selected = None;
                        self.say(Chat::Loot, format!("[{name}] crumbles into {n} arcane dust."));
                    }
                }
            }
            Act::Target(i) => self.p.target = Some(i),
            Act::TalkTo(i) => self.talk(i),
            Act::Toggle(id) => match id {
                0 => self.ui.inv = !self.ui.inv,
                1 => self.ui.tree = !self.ui.tree,
                2 => self.ui.book = !self.ui.book,
                3 => self.ui.log = !self.ui.log,
                4 => self.ui.map = !self.ui.map,
                _ => self.ui.help = !self.ui.help,
            },
        }
    }
}
