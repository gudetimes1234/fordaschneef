//! Scripted screenshot tour (SPOREFEN_SHOTS=<dir>): drives the game through set scenes and writes PNGs.
use crate::game::*;
use crate::items::*;
use crate::quests::*;
use crate::ui::Act;
use crate::world::HOLLOW;
use crate::Screen;
use macroquad::prelude::*;

pub struct Script {
    dir: String,
    frame: u32,
    save: Option<&'static str>,
    done: bool,
}

impl Script {
    pub fn new(dir: String) -> Script {
        Script { dir, frame: 0, save: None, done: false }
    }

    /// Runs before the frame. Returns true to leave character creation.
    pub fn before(&mut self, screen: &mut Screen) -> bool {
        self.frame += 1;
        let f = self.frame;
        match screen {
            Screen::Create(c, _, _) => {
                match f {
                    6 => self.save = Some("c0_fenfolk"),
                    7 => {
                        c.app.race = 1;
                        c.app.hair = 2;
                        c.cut = 1;
                        c.dye = 5;
                        c.school = 1;
                        c.rebuild();
                    }
                    12 => self.save = Some("c1_sporeling"),
                    13 => {
                        c.app.race = 2;
                        c.app.hair_style = 4;
                        c.app.hair = 6;
                        c.cut = 3;
                        c.dye = 1;
                        c.school = 2;
                        c.robes = true;
                        c.rebuild();
                    }
                    18 => self.save = Some("c2_mirekin_robes"),
                    19 => {
                        c.app.race = 0;
                        c.cut = 2;
                        c.robes = false;
                        c.school = 0;
                        c.rebuild();
                    }
                    24 => self.save = Some("c3_loincloth"),
                    25 => return true,
                    _ => {}
                }
                false
            }
            Screen::Play(g) => {
                let f = f - 26;
                let stand = |g: &mut Game, x: f32, z: f32, yaw: f32| {
                    g.p.pos = vec3(x, g.world.height(x, z).max(-1.0), z);
                    g.p.yaw = yaw;
                    g.cam.yaw = yaw;
                    g.p.hp = g.p.d.hp_max;
                };
                match f {
                    8 => self.save = Some("g0_wake_on_perch"),
                    9 => {
                        stand(g, 8.0, 20.0, -2.76);
                        g.cam.pitch = 0.16;
                        g.cam.dist = 7.0;
                    }
                    20 => self.save = Some("g1_town"),
                    21 => g.talk(0),
                    24 => self.save = Some("g2_quest_dialog"),
                    25 => {
                        g.apply(Act::Accept(0));
                        stand(g, -8.0, 19.0, -2.5);
                        g.talk(1);
                        g.apply(Act::Complete(0));
                    }
                    30 => self.save = Some("g2b_underwear_choice"),
                    31 => {
                        g.apply(Act::Choose(1));
                        for s in [Slot::Underwear, Slot::Chest, Slot::Head] {
                            if let Some(i) = g.p.bag.iter().position(|i| i.slot() == Some(s)) {
                                g.equip_from_bag(i);
                            }
                        }
                        for s in [Slot::Weapon, Slot::Feet, Slot::Ring, Slot::Offhand] {
                            let it = make_gear(&mut g.rng, 6, s, Rarity::Rare, None, None);
                            g.p.equip[s as usize] = Some(it);
                        }
                        let mut robe = make_gear(&mut g.rng, 7, Slot::Chest, Rarity::Epic, None, None);
                        robe.enchant = 4;
                        robe.sockets = vec![Some(("Polished Ruby".into(), make_gem(0, 2).base[0])), None];
                        g.give(robe, false);
                        for k in 0..5 {
                            let it = gen_gear(&mut g.rng, 5 + k, 80.0);
                            g.give(it, false);
                        }
                        g.give(make_gem(3, 2), false);
                        g.p.gold = 480;
                        g.p.dust = 65;
                        for _ in 0..9 {
                            g.gain_xp(crate::stats::xp_for(g.p.level));
                        }
                        g.p.skill_points += 8;
                        g.recalc();
                        g.ui.inv = true;
                    }
                    36 => self.save = Some("g3_inventory"),
                    37 => {
                        g.ui.dialog = Some(Dialog::Enchant);
                        g.ui.selected = g.p.bag.iter().position(|i| i.enchant > 0).map(ItemRef::Bag);
                    }
                    41 => self.save = Some("g4_enchanting"),
                    42 => {
                        g.ui.dialog = None;
                        g.ui.inv = false;
                        g.ui.tree = true;
                        // walk a path out into the web
                        for _ in 0..16 {
                            let next = (0..g.tree.nodes.len()).filter(|&i| g.tree.can_take(i)).max_by(|&a, &b| g.tree.nodes[a].pos.length().total_cmp(&g.tree.nodes[b].pos.length()));
                            if let Some(n) = next {
                                g.tree.take(n);
                                g.p.skill_points = g.p.skill_points.saturating_sub(1);
                            }
                        }
                        g.p.skill_points = 3;
                        g.recalc();
                    }
                    47 => self.save = Some("g5_skill_web"),
                    48 => {
                        g.ui.tree = false;
                        g.ui.book = true;
                    }
                    52 => self.save = Some("g6_spellbook"),
                    53 => {
                        g.ui.book = false;
                        g.ui.map = true;
                        g.ui.log = true;
                    }
                    57 => self.save = Some("g7_map"),
                    58 => {
                        g.ui.map = false;
                        g.ui.log = false;
                        // find a lurker and pick a fight
                        let i = (0..g.enemies.len()).find(|&i| g.enemies[i].kind == 0 && g.enemies[i].level <= 3).unwrap_or(0);
                        let e = g.enemies[i].pos;
                        stand(g, e.x + 9.0, e.z + 2.0, -1.4);
                        g.p.target = Some(i);
                        g.cam.yaw = -1.1;
                        g.cam.pitch = 0.2;
                        g.cam.dist = 8.0;
                    }
                    66 | 106 => g.try_cast(8),
                    81 => g.try_cast(1),
                    84 => g.try_cast(2),
                    102 => self.save = Some("g8_combat"),
                    131 => self.save = Some("g9_combat2"),
                    132 => {
                        let i = (0..g.enemies.len()).find(|&i| g.enemies[i].kind == 2).unwrap_or(0);
                        let e = g.enemies[i].pos;
                        stand(g, e.x + 12.0, e.z + 3.0, -1.4);
                        g.p.target = Some(i);
                        g.cam.pitch = 0.05;
                        g.cam.dist = 10.0;
                    }
                    146 => self.save = Some("g10_strider"),
                    147 => {
                        let i = (0..g.enemies.len()).find(|&i| g.enemies[i].kind == 1).unwrap_or(0);
                        let e = g.enemies[i].pos;
                        stand(g, e.x + 7.0, e.z + 2.0, -1.4);
                        g.p.target = Some(i);
                        g.cam.dist = 6.0;
                    }
                    156 => self.save = Some("g11_bat"),
                    157 => {
                        stand(g, HOLLOW.x + 2.0, HOLLOW.y + 24.0, 3.1);
                        g.p.target = (0..g.enemies.len()).find(|&i| g.enemies[i].kind == 3);
                        g.cam.pitch = 0.1;
                        g.cam.dist = 12.0;
                    }
                    166 => g.try_cast(7),
                    221 => self.save = Some("g12_boss"),
                    222 => {
                        stand(g, -8.0, 22.0, 2.0);
                        g.cam.yaw = 2.5;
                        g.unequip(Slot::Chest as usize);
                        g.cam.dist = 4.5;
                        g.cam.pitch = 0.15;
                        g.p.target = None;
                    }
                    230 => self.save = Some("g13_no_robe"),
                    231 => {
                        g.cam.first = true;
                        stand(g, 0.0, 40.0, 3.14);
                        g.cam.pitch = -0.12;
                    }
                    238 => self.save = Some("g14_first_person"),
                    239 => {
                        g.cam.first = false;
                        playtest(g);
                        self.done = true;
                    }
                    _ => {}
                }
                false
            }
        }
    }

    /// Runs after the frame is drawn. Returns true when the tour is over.
    pub fn after(&mut self) -> bool {
        if let Some(name) = self.save.take() {
            get_screen_data().export_png(&format!("{}/{}.png", self.dir, name));
        }
        self.done
    }
}

fn check(ok: bool, what: &str) {
    eprintln!("TOUR {} {what}", if ok { "ok  " } else { "FAIL" });
}

/// Plays the rest of the quest chain through the same actions the UI uses, and reports each step.
fn playtest(g: &mut Game) {
    let kill = |g: &mut Game, kind: usize, n: usize| {
        let ids: Vec<usize> = (0..g.enemies.len()).filter(|&i| g.enemies[i].kind == kind && g.enemies[i].alive()).take(n).collect();
        for i in ids {
            g.damage_enemy(i, 1.0e6, false, WHITE);
        }
    };
    let offer = |g: &mut Game, npc: usize, q: usize| {
        g.talk(npc);
        let ok = g.quests.for_npc(npc).1 == Some(q);
        check(ok, &format!("{} offers '{}'", g.npcs[npc].name, QUESTS[q].name));
        g.apply(Act::Accept(q));
    };
    let hand_in = |g: &mut Game, npc: usize, q: usize| {
        g.talk(npc);
        let ready = g.quests.for_npc(npc).0 == Some(q);
        g.apply(Act::Complete(q));
        check(ready && g.quests.state[q] == QState::Done, &format!("'{}' handed in", QUESTS[q].name));
    };
    check(g.quests.state[0] == QState::Done, "'Get Dressed' done through the underwear dialog");
    check(g.p.equip[Slot::Underwear as usize].as_ref().is_some_and(|u| u.cut == 1), "chosen boxers are worn");

    offer(g, NPC_ELDER, 1);
    kill(g, 0, 5);
    check(!g.quests.ready(1), "5 lurkers is not enough");
    kill(g, 0, 1);
    hand_in(g, NPC_ELDER, 1);

    offer(g, NPC_ENCHANTER, 2);
    kill(g, 1, 16);
    check(g.quest_item_count(0) >= 5, &format!("bats dropped {} glowcap spores", g.quest_item_count(0)));
    hand_in(g, NPC_ENCHANTER, 2);
    check(g.quest_item_count(0) == 0, "spores taken on hand-in");

    offer(g, NPC_ENCHANTER, 3);
    g.apply(Act::OpenEnchant);
    g.apply(Act::Select(ItemRef::Equip(Slot::Weapon as usize)));
    g.p.gold = 50_000;
    g.p.dust = 5_000;
    let before = g.p.d.spell_power;
    for _ in 0..40 {
        if g.quests.ready(3) {
            break;
        }
        g.apply(Act::Enchant);
    }
    let w = g.p.equip[Slot::Weapon as usize].clone().unwrap();
    check(w.enchant >= 1 && g.p.d.spell_power > before, &format!("staff enchanted to +{}, spell power {:.0} -> {:.0}", w.enchant, before, g.p.d.spell_power));
    let had = w.sockets.len();
    g.apply(Act::AddSocket);
    let gem = g.p.bag.iter().position(|i| i.kind == Kind::Gem);
    check(gem.is_some(), "a gem is in the bag");
    if let Some(gi) = gem {
        g.apply(Act::InsertGem(gi));
    }
    let w = g.p.equip[Slot::Weapon as usize].clone().unwrap();
    check(w.sockets.len() == had + 1 && w.sockets.iter().any(|s| s.is_some()), "socket cut and gem inserted");
    let old = w.affixes.first().map(|m| (m.stat as usize, m.val));
    g.apply(Act::Reforge(0));
    let new = g.p.equip[Slot::Weapon as usize].as_ref().unwrap().affixes.first().map(|m| (m.stat as usize, m.val));
    check(old != new, "reforge changed the first affix");
    if let Some(bi) = g.p.bag.iter().position(|i| i.slot().is_some()) {
        let dust = g.p.dust;
        let n = g.p.bag.len();
        g.apply(Act::Select(ItemRef::Bag(bi)));
        g.apply(Act::Salvage);
        check(g.p.dust > dust && g.p.bag.len() == n - 1, "salvage turned gear into dust");
    }
    hand_in(g, NPC_ENCHANTER, 3);

    offer(g, NPC_VENDOR, 4);
    kill(g, 2, 4);
    hand_in(g, NPC_VENDOR, 4);

    offer(g, NPC_ELDER, 5);
    kill(g, 3, 1);
    // a full bag must hold the hand-in back, not eat the reward
    while g.p.bag.len() < BAG_SIZE {
        let it = gen_gear(&mut g.rng, 5, 0.0);
        g.give(it, false);
    }
    g.talk(NPC_ELDER);
    g.apply(Act::Complete(5));
    check(g.quests.state[5] == QState::Active, "full bag holds the last hand-in back");
    while g.p.bag.len() > 20 {
        let i = g.p.bag.iter().rposition(|i| i.slot().is_some()).unwrap();
        g.p.bag.remove(i);
    }
    hand_in(g, NPC_ELDER, 5);
    check(g.quests.state.iter().all(|s| *s == QState::Done), "all six quests done");
    check(g.p.bag.iter().any(|i| i.name == "Mirejaw's Rootstaff"), "legendary staff rewarded");

    let (gold, n) = (g.p.gold, g.p.bag.len());
    g.apply(Act::OpenShop(NPC_VENDOR));
    g.apply(Act::Buy(NPC_VENDOR, 0));
    check(g.p.gold < gold, "bought from Brakka");
    let gold = g.p.gold;
    if let Some(bi) = g.p.bag.iter().position(|i| i.slot().is_some()) {
        g.apply(Act::Sell(bi));
        check(g.p.gold > gold, "sold gear to Brakka");
    }
    let _ = n;
    g.apply(Act::Close);

    g.p.skill_points = 5;
    let spent = g.tree.spent();
    for _ in 0..5 {
        if let Some(i) = (0..g.tree.nodes.len()).find(|&i| g.tree.can_take(i)) {
            g.apply(Act::TakeNode(i));
        }
    }
    check(g.tree.spent() == spent + 5 && g.p.skill_points == 0, "five skill nodes allocated");
    g.apply(Act::ResetTree);
    check(g.tree.spent() == 0 && g.p.skill_points as usize == spent + 5, "respec refunds every point");

    g.p.attr_points = 2;
    let int = g.p.attrs[2];
    g.apply(Act::AttrUp(2));
    check(g.p.attrs[2] == int + 1 && g.p.attr_points == 1, "attribute point spent");

    g.p.ward = 0.0;
    g.damage_player(1.0e6, 10);
    check(!g.p.alive(), "player can die");
    for _ in 0..20 {
        g.update_player(0.5, false);
    }
    check(g.p.alive() && g.p.pos.distance(vec3(crate::world::FONT.x, g.p.pos.y, crate::world::FONT.y)) < 8.0, "player respawns at the Sporefont");
    // walk down the ramp from the perch
    let foot = vec2(-8.0, -5.0);
    let dir = (crate::world::PERCH - foot).normalize();
    let mut at = crate::world::PERCH - dir * 3.6;
    let mut y = crate::world::PERCH_Y;
    let (mut worst, mut steps) = (0.0f32, 0);
    while (at - foot).dot(dir) > -2.0 {
        at -= dir * 0.12;
        let ny = g.world.ground_at(at.x, at.y, y);
        worst = worst.max((ny - y).abs());
        y = ny;
        steps += 1;
    }
    check(worst < 0.5 && (y - g.world.height(at.x, at.y)).abs() < 0.3, &format!("ramp walks down from the perch in {steps} steps, biggest drop {worst:.2} m"));
    check(g.p.level >= 10, &format!("finished at level {} with {} kills", g.p.level, g.p.kills));
}
