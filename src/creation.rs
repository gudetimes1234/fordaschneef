//! Character creation: race, looks, school and, yes, underwear.
use crate::character::{self, Appearance, CharModel, Look, Pose, HAIR_COLS, HAIR_STYLES, RACES};
use crate::draw::{begin_scene, end_scene};
use crate::items::{CUTS, CUT_STAT, DYES};
use crate::meshgen::DynBatch;
use crate::render::Gfx;
use crate::spells::{school_col, SCHOOLS, SCHOOL_DESC};
use crate::ui::*;
use crate::ui::GOLD;
use crate::util::*;
use crate::world::{World, PERCH, PERCH_Y};
use macroquad::prelude::*;

pub struct Creation {
    pub name: String,
    pub app: Appearance,
    pub school: usize,
    pub cut: u8,
    pub dye: usize,
    pub robes: bool,
    pub spin: f32,
    model: CharModel,
    t: f32,
    last_m: Vec2,
}

pub fn start_pos() -> Vec3 {
    vec3(PERCH.x + 4.1, PERCH_Y, PERCH.y + 0.9)
}

impl Creation {
    pub fn new() -> Creation {
        let app = Appearance { race: 0, skin: 0, hair_style: 2, hair: 5 };
        let mut c = Creation { name: "Schneef".into(), app: app.clone(), school: 0, cut: 0, dye: 1, robes: false, spin: 0.0, model: character::build(&app, &Look::default()), t: 0.0, last_m: Vec2::ZERO };
        c.rebuild();
        c
    }

    pub fn rebuild(&mut self) {
        let sc = school_col(self.school);
        let look = Look {
            undies: Some((self.cut, DYES[self.dye])),
            robe: self.robes.then_some(sc),
            hat: self.robes.then_some(scalec(sc, 0.7)),
            staff: self.robes.then_some(sc),
            boots: self.robes.then_some(col(80, 60, 50)),
            ..Default::default()
        };
        self.model = character::build(&self.app, &look);
    }

    /// Draws one frame. Returns true when the player presses the start button.
    pub fn frame(&mut self, world: &World, gfx: &Gfx, batch: &mut DynBatch, dt: f32) -> bool {
        self.t += dt;
        let (sw, sh) = (screen_width(), screen_height());
        let pw = 450.0f32.min(sw * 0.48);
        let px = sw - pw - 24.0;
        let mut u = U::new();
        if is_mouse_button_down(MouseButton::Left) && u.m.x < px {
            self.spin += (u.m.x - self.last_m.x) * 0.012;
        } else {
            self.spin += dt * 0.25;
        }
        self.last_m = u.m;

        // ---- scene: you, on your perch above the town
        let cp = start_pos();
        let cam = cp + vec3(-2.75, 1.25, 2.0);
        let fwd = (cp + Vec3::Y * 0.95 - cam).normalize();
        let right = fwd.cross(Vec3::Y).normalize();
        let shift = 1.1 * (pw / sw) / 0.3;
        let target = cp + Vec3::Y * 0.95 * self.model.scale.max(0.85) + right * shift;
        let sc = school_col(self.school);
        let v = begin_scene(world, gfx, cam + right * shift, target, self.t + 40.0, (cp + vec3(-0.8, 1.6, 0.9), 6.0, vec3(0.9, 0.85, 0.75)), (cp + Vec3::Y * 2.5, 5.0, vec3(sc.r, sc.g, sc.b) * 0.5));
        let yaw = (cam.x - cp.x).atan2(cam.z - cp.z) + self.spin;
        let pose = Pose { t: self.t, cast: if self.robes { 0.5 + 0.5 * (self.t * 0.8).sin().max(0.0) } else { 0.0 }, ..Default::default() };
        character::draw(&self.model, cp, yaw, &pose, 0.0, batch);
        end_scene(world, gfx, batch, &v, self.t + 40.0, vec![]);

        // ---- panel
        let r = Rect::new(px, 24.0, pw, (sh - 48.0).min(820.0));
        u.panel(r, "Create your mage");
        let x = r.x + 18.0;
        let w = r.w - 36.0;
        let mut y = r.y + 54.0;
        let mut changed = false;

        text("Name", x, y, 17.0, GOLD);
        draw_rectangle(x + 70.0, y - 18.0, w - 70.0, 26.0, Color::new(0.0, 0.0, 0.0, 0.6));
        draw_rectangle_lines(x + 70.0, y - 18.0, w - 70.0, 26.0, 1.5, GOLD);
        let caret = if (self.t * 2.0) as i32 % 2 == 0 { "_" } else { "" };
        text(&format!("{}{}", self.name, caret), x + 78.0, y + 1.0, 19.0, WHITE);
        while let Some(ch) = get_char_pressed() {
            if (ch.is_alphanumeric() || ch == ' ' || ch == '\'' || ch == '-') && self.name.len() < 16 {
                self.name.push(ch);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            self.name.pop();
        }
        y += 38.0;

        text("Race", x, y, 17.0, GOLD);
        y += 8.0;
        for (i, rc) in RACES.iter().enumerate() {
            let b = Rect::new(x + i as f32 * (w / 3.0), y, w / 3.0 - 6.0, 30.0);
            if self.app.race == i {
                draw_rectangle(b.x - 2.0, b.y - 2.0, b.w + 4.0, b.h + 4.0, GOLD);
            }
            if u.button(b, rc.name, true) {
                self.app.race = i;
                changed = true;
            }
        }
        y += 50.0;
        for l in wrap(RACES[self.app.race].desc, w, 15.0) {
            text(&l, x, y, 15.0, WHITE);
            y += 17.0;
        }
        y += 16.0;

        let swatches = |u: &mut U, label: &str, y: f32, cols: &[Color], cur: usize| -> Option<usize> {
            text(label, x, y + 19.0, 17.0, GOLD);
            let mut hit = None;
            for (i, c) in cols.iter().enumerate() {
                let b = Rect::new(x + 120.0 + i as f32 * 30.0, y, 26.0, 26.0);
                if cur == i {
                    draw_rectangle(b.x - 3.0, b.y - 3.0, 32.0, 32.0, WHITE);
                }
                draw_rectangle(b.x, b.y, b.w, b.h, *c);
                if u.hover(b) && u.click {
                    hit = Some(i);
                }
            }
            hit
        };
        let skins: Vec<Color> = RACES[self.app.race].skins.iter().map(|s| col(s.0, s.1, s.2)).collect();
        if let Some(i) = swatches(&mut u, "Skin", y, &skins, self.app.skin) {
            self.app.skin = i;
            changed = true;
        }
        y += 38.0;
        let hairs: Vec<Color> = HAIR_COLS.iter().map(|s| col(s.0, s.1, s.2)).collect();
        if let Some(i) = swatches(&mut u, if self.app.race == 1 { "Cap colour" } else { "Hair colour" }, y, &hairs, self.app.hair) {
            self.app.hair = i;
            changed = true;
        }
        y += 38.0;
        if self.app.race != 1 {
            text("Hair", x, y + 20.0, 17.0, GOLD);
            if u.button(Rect::new(x + 120.0, y, 30.0, 28.0), "<", true) {
                self.app.hair_style = (self.app.hair_style + HAIR_STYLES.len() - 1) % HAIR_STYLES.len();
                changed = true;
            }
            text_c(HAIR_STYLES[self.app.hair_style], x + 215.0, y + 20.0, 17.0, WHITE);
            if u.button(Rect::new(x + 280.0, y, 30.0, 28.0), ">", true) {
                self.app.hair_style = (self.app.hair_style + 1) % HAIR_STYLES.len();
                changed = true;
            }
        }
        y += 48.0;

        text("School of magic", x, y, 17.0, GOLD);
        y += 8.0;
        for (i, s) in SCHOOLS.iter().enumerate() {
            let b = Rect::new(x + i as f32 * (w / 3.0), y, w / 3.0 - 6.0, 30.0);
            if self.school == i {
                draw_rectangle(b.x - 2.0, b.y - 2.0, b.w + 4.0, b.h + 4.0, school_col(i));
            }
            if u.button(b, s, true) {
                self.school = i;
                changed = true;
            }
        }
        y += 50.0;
        for l in wrap(SCHOOL_DESC[self.school], w, 15.0) {
            text(&l, x, y, 15.0, WHITE);
            y += 17.0;
        }
        y += 16.0;

        text("Underwear", x, y, 17.0, GOLD);
        y += 8.0;
        for (i, c) in CUTS.iter().enumerate() {
            let b = Rect::new(x + i as f32 * (w / 4.0), y, w / 4.0 - 6.0, 30.0);
            if self.cut as usize == i {
                draw_rectangle(b.x - 2.0, b.y - 2.0, b.w + 4.0, b.h + 4.0, GOLD);
            }
            if u.button(b, c, true) {
                self.cut = i as u8;
                changed = true;
            }
        }
        y += 50.0;
        text(&format!("{}: +Luck and +{}. It is a real gear slot.", CUTS[self.cut as usize], CUT_STAT[self.cut as usize].name()), x, y, 15.0, WHITE);
        y += 12.0;
        if let Some(i) = swatches(&mut u, "Dye", y, &DYES, self.dye) {
            self.dye = i;
            changed = true;
        }
        y += 46.0;
        if u.button(Rect::new(x, y, 210.0, 28.0), if self.robes { "Preview: in robes" } else { "Preview: as you wake" }, true) {
            self.robes = !self.robes;
            changed = true;
        }
        y += 44.0;
        let mut a = [5i32; 6];
        for (v, b) in a.iter_mut().zip(RACES[self.app.race].bonus) {
            *v += b;
        }
        a[[4, 2, 3][self.school]] += 2;
        text(&format!("Might {}  Agility {}  Intellect {}", a[0], a[1], a[2]), x, y, 15.0, DIM);
        text(&format!("Spirit {}  Vitality {}  Luck {}", a[3], a[4], a[5]), x, y + 17.0, 15.0, DIM);

        let go = u.button(Rect::new(x, r.y + r.h - 62.0, w, 46.0), "Enter the Sporefen", !self.name.trim().is_empty()) || (is_key_pressed(KeyCode::Enter) && !self.name.trim().is_empty());
        if changed {
            self.rebuild();
        }
        text("Drag left of the panel to turn your mage.", 24.0, sh - 24.0, 17.0, DIM);
        text("SPOREFEN", 24.0, 60.0, 54.0, GOLD);
        text("a mage's life in the marsh", 28.0, 84.0, 20.0, WHITE);
        go
    }
}
