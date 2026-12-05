//! Game state and the rules that touch more than one system: inventory, levelling, chat, NPCs.
use crate::character::{self, Appearance, CharModel, Look, Pose, RACES};
use crate::creatures::{self, CAnim, EKINDS};
use crate::items::*;
use crate::meshgen::{DynBatch, MB};
use crate::quests::*;
use crate::render::Gfx;
use crate::skilltree::SkillTree;
use crate::spells::*;
use crate::stats::*;
use crate::util::*;
use crate::world::*;
use macroquad::prelude::*;

pub const BAG_SIZE: usize = 30;

pub struct Cast {
    pub spell: usize,
    pub t: f32,
    pub total: f32,
    pub target: Option<usize>,
    pub fired: u32,
}

pub struct Player {
    pub name: String,
    pub app: Appearance,
    pub school: usize,
    pub pos: Vec3,
    pub vy: f32,
    pub yaw: f32,
    pub grounded: bool,
    pub level: u32,
    pub xp: u32,
    pub attrs: [i32; 6],
    pub attr_points: u32,
    pub skill_points: u32,
    pub hp: f32,
    pub mana: f32,
    pub d: Derived,
    pub equip: [Option<Item>; 10],
    pub bag: Vec<Item>,
    pub gold: u32,
    pub dust: u32,
    pub hotbar: [Option<usize>; 8],
    pub cds: [f32; 12],
    pub gcd: f32,
    pub cast: Option<Cast>,
    pub target: Option<usize>,
    pub ward: f32,
    pub ward_t: f32,
    pub mist_t: f32,
    pub mist_rate: f32,
    pub model: CharModel,
    pub pose: Pose,
    pub dead_t: f32,
    pub combat_t: f32,
    pub potion_cd: f32,
    pub flash: f32,
    pub moving: bool,
    pub kills: u32,
}

impl Player {
    pub fn alive(&self) -> bool {
        self.dead_t <= 0.0
    }
    pub fn scale(&self) -> f32 {
        RACES[self.app.race].scale
    }
}

pub struct Dot {
    pub dps: f32,
    pub t: f32,
    pub tick: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum EState {
    Idle,
    Chase,
    Return,
}

pub struct Enemy {
    pub kind: usize,
    pub level: u32,
    pub pos: Vec3,
    pub home: Vec2,
    pub yaw: f32,
    pub hp: f32,
    pub hp_max: f32,
    pub state: EState,
    pub atk_t: f32,
    pub wander_t: f32,
    pub dest: Vec2,
    pub dots: Vec<Dot>,
    pub slow_t: f32,
    pub stun_t: f32,
    /// 0 while alive, counts up once dead.
    pub dead_t: f32,
    pub respawns: bool,
    pub gone: bool,
    pub anim: CAnim,
    pub slam_t: f32,
    pub adds_spawned: bool,
    pub scale: f32,
}

impl Enemy {
    pub fn new(kind: usize, level: u32, at: Vec2, respawns: bool) -> Enemy {
        let k = &EKINDS[kind];
        let hp = k.hp + k.hp_lvl * level as f32;
        Enemy {
            kind,
            level,
            pos: vec3(at.x, 0.0, at.y),
            home: at,
            yaw: at.x * 1.7,
            hp,
            hp_max: hp,
            state: EState::Idle,
            atk_t: 1.0,
            wander_t: (at.x.abs() + at.y.abs()) % 5.0,
            dest: at,
            dots: vec![],
            slow_t: 0.0,
            stun_t: 0.0,
            dead_t: 0.0,
            respawns,
            gone: false,
            anim: CAnim::default(),
            slam_t: 6.0,
            adds_spawned: false,
            scale: 0.9 + level as f32 * 0.025,
        }
    }
    pub fn alive(&self) -> bool {
        self.dead_t <= 0.0 && !self.gone
    }
    pub fn name(&self) -> &'static str {
        if self.kind == creatures::LURKER && self.level >= 8 { "Rotfen Lurker" } else { EKINDS[self.kind].name }
    }
    pub fn dmg(&self) -> f32 {
        EKINDS[self.kind].dmg + EKINDS[self.kind].dmg_lvl * self.level as f32
    }
    /// Point spells aim at.
    pub fn center(&self) -> Vec3 {
        let k = &EKINDS[self.kind];
        self.pos + Vec3::Y * (k.fly + if self.kind == creatures::STRIDER { 4.2 } else { k.height * 0.5 - k.fly * 0.5 }) * self.scale.min(1.2)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Role {
    Quest(usize),
    Wanderer,
}

pub struct Npc {
    pub name: String,
    pub title: &'static str,
    pub pos: Vec3,
    pub yaw: f32,
    pub model: CharModel,
    pub role: Role,
    pub pose: Pose,
    pub dest: Vec2,
    pub wait: f32,
    pub level: u32,
    pub stock: Vec<Item>,
    pub scale: f32,
}

pub struct Projectile {
    pub pos: Vec3,
    pub target: usize,
    pub speed: f32,
    pub spell: usize,
    pub dmg: f32,
    pub crit: bool,
    pub col: Color,
    pub delay: f32,
    pub from_pet: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ZoneKind {
    Puff,
    Star,
    Mael,
    Slam,
}

pub struct Zone {
    pub pos: Vec3,
    pub radius: f32,
    pub delay: f32,
    pub delay_total: f32,
    pub t: f32,
    pub tick: f32,
    pub kind: ZoneKind,
    pub dmg: f32,
    pub hits: u32,
    pub col: Color,
}

pub struct Pet {
    pub pos: Vec3,
    pub yaw: f32,
    pub life: f32,
    pub atk: f32,
    pub anim: CAnim,
}

pub struct Particle {
    pub pos: Vec3,
    pub vel: Vec3,
    pub life: f32,
    pub max: f32,
    pub size: f32,
    pub col: Color,
    pub grav: f32,
}

pub struct FloatText {
    pub pos: Vec3,
    pub text: String,
    pub col: Color,
    pub t: f32,
    pub size: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Chat {
    System,
    Loot,
    Say,
    General,
    Combat,
}

pub struct ChatLine {
    pub kind: Chat,
    pub text: String,
    pub t: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ItemRef {
    Bag(usize),
    Equip(usize),
}

pub enum Dialog {
    Talk(usize),
    Shop(usize),
    Enchant,
    Reward(usize, Vec<Item>),
}

pub struct UiState {
    pub inv: bool,
    pub tree: bool,
    pub log: bool,
    pub book: bool,
    pub map: bool,
    pub help: bool,
    pub dialog: Option<Dialog>,
    pub tree_pan: Vec2,
    pub tree_zoom: f32,
    pub selected: Option<ItemRef>,
    pub banner: (String, f32),
    pub msg: (String, f32),
    pub zone: Zone_,
    pub hide: bool,
    pub prev_mouse: Vec2,
}

pub type Zone_ = crate::world::Zone;

pub struct Cam {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub first: bool,
    pub pos: Vec3,
    pub fwd: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub view: Mat4,
    pub last_mouse: Vec2,
    pub shake: f32,
}

pub struct Game {
    pub world: World,
    pub gfx: Gfx,
    pub batch: DynBatch,
    pub p: Player,
    pub tree: SkillTree,
    pub quests: Quests,
    pub enemies: Vec<Enemy>,
    pub models: Vec<Vec<MB>>,
    pub npcs: Vec<Npc>,
    pub shots: Vec<Projectile>,
    pub zones: Vec<Zone>,
    pub pets: Vec<Pet>,
    pub parts: Vec<Particle>,
    pub texts: Vec<FloatText>,
    pub chat: Vec<ChatLine>,
    pub rng: Rng,
    pub t: f32,
    pub cam: Cam,
    pub ui: UiState,
    pub chatter_t: f32,
    pub over_ui: bool,
}

const WANDERER_NAMES: [&str; 8] = ["Mossbeard", "xXSporeLordXx", "Quillfeather", "Bogwitch_Ana", "Thunk", "Lilypad", "Capn_Gill", "Nettlewick"];
const CHATTER: [&str; 14] = [
    "LFG Old Mirejaw, need 2 more, have tonics",
    "WTS [Sage's Glowcap Staff of the Owl] 40g, pst",
    "anyone know where the striders are? east?",
    "Quilla just blew up my +7 hat. I am fine. I am not fine.",
    "selling glowcap spores 2g each, cheaper than getting bitten",
    "is Blood Magic worth it or is it a trap",
    "Pim has long johns in stock again!!",
    "ding 9!",
    "the pier lamps are so pretty at night",
    "WTB flawless amethyst",
    "do NOT stand in the red circle. trust me.",
    "brb swimming to the hollow",
    "why are sporelings so short and so strong",
    "gz!",
];

impl Game {
    pub fn new(world: World, gfx: Gfx, name: String, app: Appearance, school: usize, cut: u8, dye: usize) -> Game {
        let mut rng = Rng::new(get_time().to_bits() ^ 0xBEEF);
        let mut attrs = [5i32; 6];
        for (a, b) in attrs.iter_mut().zip(RACES[app.race].bonus) {
            *a += b;
        }
        attrs[[Stat::Vitality as usize, Stat::Intellect as usize, Stat::Spirit as usize][school]] += 2;
        let undies = make_gear(&mut rng, 1, Slot::Underwear, Rarity::Common, Some(cut), Some(DYES[dye % DYES.len()]));
        let mut equip: [Option<Item>; 10] = Default::default();
        equip[Slot::Underwear as usize] = Some(undies);
        let first = [0usize, 4, 8][school];
        let mut hotbar = [None; 8];
        hotbar[0] = Some(first);
        let mut slot = 1;
        for s in [0usize, 4, 8] {
            if s != first {
                hotbar[slot] = Some(s);
                slot += 1;
            }
        }
        let model = character::build(&app, &Look::default());
        let start = crate::creation::start_pos();
        let p = Player {
            name,
            app,
            school,
            pos: start,
            vy: 0.0,
            yaw: 1.02,
            grounded: true,
            level: 1,
            xp: 0,
            attrs,
            attr_points: 0,
            skill_points: 1,
            hp: 1.0,
            mana: 1.0,
            d: Derived::default(),
            equip,
            bag: vec![potion(0, 3), potion(1, 2)],
            gold: 12,
            dust: 0,
            hotbar,
            cds: [0.0; 12],
            gcd: 0.0,
            cast: None,
            target: None,
            ward: 0.0,
            ward_t: 0.0,
            mist_t: 0.0,
            mist_rate: 0.0,
            model,
            pose: Pose::default(),
            dead_t: 0.0,
            combat_t: 99.0,
            potion_cd: 0.0,
            flash: 0.0,
            moving: false,
            kills: 0,
        };
        let enemies: Vec<Enemy> = world.spawns.iter().map(|s| Enemy::new(s.kind, s.level, s.pos, true)).collect();
        let models = (0..5).map(creatures::build).collect();
        let mut g = Game {
            world,
            gfx,
            batch: DynBatch::new(),
            p,
            tree: SkillTree::generate(),
            quests: Quests::new(),
            enemies,
            models,
            npcs: vec![],
            shots: vec![],
            zones: vec![],
            pets: vec![],
            parts: vec![],
            texts: vec![],
            chat: vec![],
            rng,
            t: 0.0,
            cam: Cam { yaw: 0.45, pitch: 0.2, dist: 8.5, first: false, pos: Vec3::ZERO, fwd: Vec3::Z, right: Vec3::X, up: Vec3::Y, view: Mat4::IDENTITY, last_mouse: Vec2::ZERO, shake: 0.0 },
            ui: UiState {
                inv: false,
                tree: false,
                log: false,
                book: false,
                map: false,
                help: false,
                dialog: None,
                tree_pan: Vec2::ZERO,
                tree_zoom: 1.0,
                selected: None,
                banner: (String::new(), 0.0),
                msg: (String::new(), 0.0),
                zone: crate::world::Zone::Town,
                hide: false,
                prev_mouse: Vec2::ZERO,
            },
            chatter_t: 6.0,
            over_ui: false,
        };
        g.spawn_npcs();
        g.recalc();
        g.p.hp = g.p.d.hp_max;
        g.p.mana = g.p.d.mana_max;
        g.say(Chat::System, "Welcome to Glimmercap. You wake on your perch in your smallclothes.".into());
        g.say(Chat::System, "Walk down the ramp and find Elder Thrumm by the Sporefont. Press H for keys.".into());
        g
    }

    fn spawn_npcs(&mut self) {
        let ground = |w: &World, p: Vec2| vec3(p.x, w.height(p.x, p.y), p.y);
        let face = |p: Vec2| (FONT.x - p.x).atan2(FONT.y - p.y);
        let mk = |name: &str, title: &'static str, at: Vec2, yaw: f32, app: Appearance, look: Look, role: Role, level: u32| {
            let model = character::build(&app, &look);
            let scale = RACES[app.race].scale;
            Npc { name: name.into(), title, pos: Vec3::ZERO, yaw, model, role, pose: Pose::default(), dest: at, wait: 0.0, level, stock: vec![], scale }
        };
        let robe = |c: Color, hat: Option<Color>, staff: Option<Color>| Look {
            robe: Some(c),
            hat,
            staff,
            boots: Some(col(80, 60, 50)),
            gloves: None,
            leggings: Some(col(60, 56, 70)),
            undies: Some((0, col(230, 230, 220))),
        };
        let mut npcs = vec![
            mk("Elder Thrumm", "Keeper of the Elder Cap", SPOT_ELDER, face(SPOT_ELDER), Appearance { race: 1, skin: 3, hair_style: 0, hair: 4 }, robe(col(70, 96, 150), Some(col(60, 70, 120)), Some(col(120, 240, 240))), Role::Quest(NPC_ELDER), 30),
            mk("Pim", "Tailor", SPOT_TAILOR, face(SPOT_TAILOR) , Appearance { race: 0, skin: 1, hair_style: 3, hair: 7 }, robe(col(200, 90, 150), None, None), Role::Quest(NPC_TAILOR), 12),
            mk("Brakka", "Provisioner", SPOT_VENDOR, face(SPOT_VENDOR), Appearance { race: 0, skin: 3, hair_style: 1, hair: 0 }, robe(col(70, 110, 90), None, None), Role::Quest(NPC_VENDOR), 18),
            mk("Quilla Emberwick", "Enchanter", SPOT_ENCHANTER, 1.5, Appearance { race: 2, skin: 2, hair_style: 2, hair: 6 }, robe(col(110, 70, 170), Some(col(120, 80, 190)), Some(col(200, 130, 255))), Role::Quest(NPC_ENCHANTER), 24),
        ];
        for (i, n) in WANDERER_NAMES.iter().enumerate() {
            let app = Appearance { race: i % 3, skin: (i * 2) % 5, hair_style: 1 + i % 4, hair: (i * 3) % 8 };
            let c = DYES[(i * 3 + 1) % DYES.len()];
            let look = robe(c, (i % 2 == 0).then_some(scalec(c, 0.8)), Some(school_col(i)));
            let a = i as f32 * 0.8;
            let at = vec2(a.cos(), a.sin()) * (10.0 + i as f32 * 2.5);
            npcs.push(mk(n, "", at, a, app, look, Role::Wanderer, 3 + (i as u32 * 5) % 14));
        }
        for n in &mut npcs {
            n.pos = ground(&self.world, n.dest);
        }
        // shop stock
        let mut rng = Rng::new(11);
        for cut in 0..4u8 {
            for k in 0..2 {
                let r = if k == 0 { Rarity::Uncommon } else { Rarity::Rare };
                npcs[NPC_TAILOR].stock.push(make_gear(&mut rng, 3 + k * 4, Slot::Underwear, r, Some(cut), None));
            }
        }
        for s in [Slot::Chest, Slot::Head, Slot::Hands, Slot::Legs, Slot::Feet] {
            npcs[NPC_TAILOR].stock.push(make_gear(&mut rng, 4, s, Rarity::Uncommon, None, None));
        }
        npcs[NPC_VENDOR].stock.push(potion(0, 1));
        npcs[NPC_VENDOR].stock.push(potion(1, 1));
        for s in [Slot::Weapon, Slot::Offhand, Slot::Ring, Slot::Amulet] {
            npcs[NPC_VENDOR].stock.push(make_gear(&mut rng, 5, s, Rarity::Uncommon, None, None));
        }
        npcs[NPC_VENDOR].stock.push(make_gear(&mut rng, 9, Slot::Weapon, Rarity::Rare, None, None));
        for k in 0..6 {
            npcs[NPC_ENCHANTER].stock.push(make_gem(k, 1));
        }
        for k in [0, 3, 4] {
            npcs[NPC_ENCHANTER].stock.push(make_gem(k, 2));
        }
        self.npcs = npcs;
    }

    pub fn mouse_over_ui(&self) -> bool {
        self.over_ui
    }
    pub fn set_mouse_over_ui(&mut self, v: bool) {
        self.over_ui = v;
    }

    pub fn look(&self) -> Look {
        let tint = |s: Slot| self.p.equip[s as usize].as_ref().map(|i| i.tint);
        Look {
            robe: tint(Slot::Chest),
            hat: tint(Slot::Head),
            staff: self.p.equip[Slot::Weapon as usize].as_ref().map(|i| if i.rarity >= Rarity::Rare { i.rarity.color() } else { school_col(self.p.school) }),
            boots: tint(Slot::Feet).map(|c| scalec(c, 0.6)),
            gloves: tint(Slot::Hands),
            leggings: tint(Slot::Legs).map(|c| scalec(c, 0.75)),
            undies: self.p.equip[Slot::Underwear as usize].as_ref().map(|i| (i.cut, i.tint)),
        }
    }

    /// Recompute derived stats and the visible model. Call after any gear, tree, attribute or level change.
    pub fn recalc(&mut self) {
        let mut mods = self.tree.mods();
        for it in self.p.equip.iter().flatten() {
            mods.extend(it.mods());
        }
        self.p.d = derive(self.p.level, self.p.attrs, &mods, self.tree.keystones(), self.p.school);
        self.p.hp = self.p.hp.min(self.p.d.hp_max);
        self.p.mana = self.p.mana.min(self.p.d.mana_max);
        self.p.model = character::build(&self.p.app, &self.look());
    }

    pub fn say(&mut self, kind: Chat, text: String) {
        self.chat.push(ChatLine { kind, text, t: 0.0 });
        if self.chat.len() > 60 {
            self.chat.remove(0);
        }
    }

    pub fn warn(&mut self, text: &str) {
        self.ui.msg = (text.to_string(), 1.6);
    }

    pub fn float(&mut self, pos: Vec3, text: String, col: Color, size: f32) {
        let j = vec3(self.rng.range(-0.4, 0.4), self.rng.range(0.0, 0.4), self.rng.range(-0.4, 0.4));
        self.texts.push(FloatText { pos: pos + j, text, col, t: 0.0, size });
    }

    pub fn burst(&mut self, pos: Vec3, col: Color, n: usize, speed: f32, size: f32, life: f32) {
        for _ in 0..n {
            let v = vec3(self.rng.range(-1.0, 1.0), self.rng.range(-0.6, 1.0), self.rng.range(-1.0, 1.0)).normalize_or_zero() * speed * self.rng.range(0.3, 1.0);
            let l = life * self.rng.range(0.6, 1.0);
            self.parts.push(Particle { pos, vel: v, life: l, max: l, size: size * self.rng.range(0.6, 1.3), col, grav: 1.5 });
        }
    }

    pub fn quest_item_count(&self, id: u8) -> u32 {
        self.p.bag.iter().filter(|i| i.kind == Kind::Quest(id)).map(|i| i.count).sum()
    }

    /// Put an item in the bag. False (and a warning) when the bag is full.
    pub fn give(&mut self, item: Item, announce: bool) -> bool {
        let text = format!("You receive: [{}]{}", item.display_name(), if item.count > 1 { format!(" x{}", item.count) } else { String::new() });
        if let Some(stack) = self.p.bag.iter_mut().find(|b| b.same_stack(&item)) {
            stack.count += item.count;
        } else if self.p.bag.len() < BAG_SIZE {
            self.p.bag.push(item);
        } else {
            self.warn("Your bag is full");
            return false;
        }
        if announce {
            self.say(Chat::Loot, text);
        }
        let n = self.quest_item_count(0);
        self.quests.set_collected(0, n);
        true
    }

    pub fn take_from_bag(&mut self, idx: usize, n: u32) -> Option<Item> {
        if idx >= self.p.bag.len() {
            return None;
        }
        if self.p.bag[idx].count > n {
            self.p.bag[idx].count -= n;
            let mut it = self.p.bag[idx].clone();
            it.count = n;
            Some(it)
        } else {
            Some(self.p.bag.remove(idx))
        }
    }

    pub fn item(&self, r: ItemRef) -> Option<&Item> {
        match r {
            ItemRef::Bag(i) => self.p.bag.get(i),
            ItemRef::Equip(s) => self.p.equip[s].as_ref(),
        }
    }

    pub fn item_mut(&mut self, r: ItemRef) -> Option<&mut Item> {
        match r {
            ItemRef::Bag(i) => self.p.bag.get_mut(i),
            ItemRef::Equip(s) => self.p.equip[s].as_mut(),
        }
    }

    pub fn equip_from_bag(&mut self, idx: usize) {
        let Some(slot) = self.p.bag.get(idx).and_then(|i| i.slot()) else { return };
        let it = self.p.bag.remove(idx);
        if let Some(old) = self.p.equip[slot as usize].replace(it) {
            self.p.bag.insert(idx.min(self.p.bag.len()), old);
        }
        self.ui.selected = None;
        self.recalc();
    }

    pub fn unequip(&mut self, slot: usize) {
        if self.p.bag.len() >= BAG_SIZE {
            self.warn("Your bag is full");
            return;
        }
        if slot == Slot::Underwear as usize && self.p.equip[slot].is_some() {
            self.say(Chat::System, "A cold marsh breeze. Elder Thrumm looks away politely.".into());
        }
        if let Some(it) = self.p.equip[slot].take() {
            self.p.bag.push(it);
        }
        self.ui.selected = None;
        self.recalc();
    }

    /// Drink the first potion of this kind. 0 health, 1 mana.
    pub fn drink(&mut self, kind: u8) {
        if !self.p.alive() {
            return;
        }
        if self.p.potion_cd > 0.0 {
            self.warn("Potions are not ready yet");
            return;
        }
        let Some(idx) = self.p.bag.iter().position(|i| i.kind == Kind::Potion(kind)) else {
            self.warn(if kind == 0 { "No Glowcap Tonic left" } else { "No Dewdrop Draught left" });
            return;
        };
        self.take_from_bag(idx, 1);
        self.p.potion_cd = 12.0;
        let pos = self.p.pos + Vec3::Y * 1.2;
        if kind == 0 {
            let amt = self.p.d.hp_max * 0.4;
            self.p.hp = (self.p.hp + amt).min(self.p.d.hp_max);
            self.float(pos, format!("+{:.0}", amt), col(110, 255, 130), 22.0);
            self.burst(pos, col(255, 90, 100), 14, 2.0, 0.12, 0.7);
        } else {
            let amt = self.p.d.mana_max * 0.4;
            self.p.mana = (self.p.mana + amt).min(self.p.d.mana_max);
            self.float(pos, format!("+{:.0} mana", amt), col(110, 170, 255), 22.0);
            self.burst(pos, col(90, 140, 255), 14, 2.0, 0.12, 0.7);
        }
    }

    pub fn gain_xp(&mut self, n: u32) {
        if self.p.level >= MAX_LEVEL {
            return;
        }
        self.p.xp += n;
        while self.p.level < MAX_LEVEL && self.p.xp >= xp_for(self.p.level) {
            self.p.xp -= xp_for(self.p.level);
            self.p.level += 1;
            self.p.attr_points += 3;
            self.p.skill_points += 1;
            self.recalc();
            self.p.hp = self.p.d.hp_max;
            self.p.mana = self.p.d.mana_max;
            let lvl = self.p.level;
            self.ui.banner = (format!("Level {lvl}"), 3.5);
            self.say(Chat::System, format!("You reached level {lvl}! +3 attribute points (C), +1 skill point (N)."));
            let pos = self.p.pos + Vec3::Y;
            self.burst(pos, col(255, 220, 110), 60, 5.0, 0.16, 1.4);
            for (i, s) in SPELLS.iter().enumerate() {
                if s.unlock == lvl {
                    self.say(Chat::System, format!("New spell: {} ({}). Open the spellbook with P.", s.name, SCHOOLS[s.school]));
                    if !self.p.hotbar.contains(&Some(i)) {
                        if let Some(free) = self.p.hotbar.iter().position(|h| h.is_none()) {
                            self.p.hotbar[free] = Some(i);
                        }
                    }
                }
            }
        }
    }

    pub fn accept_quest(&mut self, q: usize) {
        self.quests.accept(q);
        self.say(Chat::System, format!("Quest accepted: {}", QUESTS[q].name));
        self.ui.banner = (format!("Quest: {}", QUESTS[q].name), 2.5);
        let n = self.quest_item_count(0);
        self.quests.set_collected(0, n);
    }

    /// Hand in a quest. Quest 0 goes through the underwear choice first.
    pub fn complete_quest(&mut self, q: usize, choice: Option<Item>) {
        let d = &QUESTS[q];
        let lvl = self.p.level.max(2);
        let mut rewards: Vec<Item> = vec![];
        match q {
            0 => {
                rewards.extend(choice);
                rewards.push(make_gear(&mut self.rng, 1, Slot::Chest, Rarity::Common, None, Some(school_col(self.p.school))));
                rewards.push(make_gear(&mut self.rng, 1, Slot::Head, Rarity::Common, None, Some(scalec(school_col(self.p.school), 0.7))));
            }
            1 => rewards.push(make_gear(&mut self.rng, lvl + 1, Slot::Weapon, Rarity::Uncommon, None, None)),
            2 => {
                rewards.push(make_gem(3, 1));
                rewards.push(make_gem(self.p.school.min(1) * 4, 1));
            }
            3 => rewards.push(make_gear(&mut self.rng, lvl + 1, Slot::Ring, Rarity::Rare, None, None)),
            4 => {
                rewards.push(make_gear(&mut self.rng, lvl + 1, Slot::Feet, Rarity::Rare, None, None));
                rewards.push(potion(0, 4));
                rewards.push(potion(1, 3));
            }
            _ => {
                let mut staff = make_gear(&mut self.rng, lvl + 3, Slot::Weapon, Rarity::Legendary, None, None);
                staff.name = "Mirejaw's Rootstaff".into();
                rewards.push(staff);
            }
        }
        if self.p.bag.len() + rewards.len() > BAG_SIZE {
            self.warn("Make room in your bag for the reward first");
            return;
        }
        for r in rewards {
            self.give(r, true);
        }
        if q == 2 {
            self.p.dust += 20;
            if let Some(i) = self.p.bag.iter().position(|i| i.kind == Kind::Quest(0)) {
                self.take_from_bag(i, 5);
            }
        }
        self.p.gold += d.gold;
        self.p.skill_points += 1;
        self.quests.complete(q);
        self.say(Chat::System, format!("Quest complete: {} (+{} xp, +{} gold, +1 skill point)", d.name, d.xp, d.gold));
        self.ui.banner = (format!("Quest complete: {}", d.name), 3.0);
        self.gain_xp(d.xp);
        if q == 5 {
            self.say(Chat::General, "[General] Mossbeard: did someone just KILL MIREJAW??".into());
        }
    }

    /// Start a conversation: counts for talk objectives.
    pub fn talk(&mut self, npc: usize) {
        if let Role::Quest(id) = self.npcs[npc].role {
            self.quests.on_talk(id);
            self.ui.dialog = Some(Dialog::Talk(npc));
            let me = self.p.pos;
            let n = &mut self.npcs[npc];
            n.yaw = (me.x - n.pos.x).atan2(me.z - n.pos.z);
        } else {
            let line = *self.rng.pick(&["Nice smallclothes.", "Watch out for the striders east of here.", "Have you seen the size of that giant in the hollow?", "Love the marsh at this hour.", "Need more dust. Always more dust."]);
            let name = self.npcs[npc].name.clone();
            self.say(Chat::Say, format!("{name} says: {line}"));
        }
    }

    pub fn update_npcs(&mut self, dt: f32) {
        for i in 0..self.npcs.len() {
            let n = &mut self.npcs[i];
            n.pose.t += dt;
            if n.role != Role::Wanderer {
                continue;
            }
            let to = n.dest - vec2(n.pos.x, n.pos.z);
            let dist = to.length();
            if dist < 0.6 {
                n.pose.amt = (n.pose.amt - dt * 5.0).max(0.0);
                n.wait -= dt;
                if n.wait <= 0.0 {
                    let a = self.rng.range(0.0, 6.28);
                    let r = self.rng.range(6.0, 44.0);
                    n.dest = vec2(a.cos(), a.sin()) * r;
                    n.wait = self.rng.range(1.0, 7.0);
                }
            } else {
                let dir = to / dist;
                n.yaw = turn_toward(n.yaw, dir.x.atan2(dir.y), dt * 6.0);
                n.pos.x += dir.x * 3.0 * dt;
                n.pos.z += dir.y * 3.0 * dt;
                self.world.collide(&mut n.pos, 0.4);
                n.pos.y = self.world.ground_at(n.pos.x, n.pos.z, n.pos.y);
                n.pose.amt = (n.pose.amt + dt * 5.0).min(1.0);
                n.pose.walk += dt * 9.0;
                n.pose.swim = if self.world.height(n.pos.x, n.pos.z) < -1.2 { 1.0 } else { 0.0 };
            }
        }
        self.chatter_t -= dt;
        if self.chatter_t <= 0.0 {
            self.chatter_t = self.rng.range(9.0, 22.0);
            let who = *self.rng.pick(&WANDERER_NAMES);
            let what = *self.rng.pick(&CHATTER);
            self.say(Chat::General, format!("[General] {who}: {what}"));
        }
    }
}
