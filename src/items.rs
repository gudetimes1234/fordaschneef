//! Gear, gems, potions, loot rolls and the four upgrade paths (enchant, socket, reforge, salvage).
use crate::stats::*;
use crate::util::*;
use macroquad::prelude::Color;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Slot {
    Head,
    Chest,
    Hands,
    Legs,
    Feet,
    Underwear,
    Weapon,
    Offhand,
    Ring,
    Amulet,
}

pub const SLOTS: [Slot; 10] = [Slot::Head, Slot::Chest, Slot::Hands, Slot::Legs, Slot::Feet, Slot::Underwear, Slot::Weapon, Slot::Offhand, Slot::Ring, Slot::Amulet];

impl Slot {
    pub fn name(self) -> &'static str {
        ["Head", "Robe", "Hands", "Legs", "Feet", "Underwear", "Staff", "Off-hand", "Ring", "Amulet"][self as usize]
    }
    pub fn glyph(self) -> &'static str {
        ["Ht", "Rb", "Gl", "Lg", "Bt", "Un", "St", "Or", "Rg", "Am"][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(usize)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub fn name(self) -> &'static str {
        ["Common", "Uncommon", "Rare", "Epic", "Legendary"][self as usize]
    }
    pub fn color(self) -> Color {
        [col(210, 210, 210), col(90, 220, 110), col(80, 150, 255), col(190, 100, 255), col(255, 150, 40)][self as usize]
    }
    pub fn affixes(self) -> usize {
        self as usize
    }
    pub fn max_sockets(self) -> usize {
        [1, 1, 2, 2, 3][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Gear(Slot),
    Gem,
    /// 0 = health, 1 = mana
    Potion(u8),
    Quest(u8),
}

#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub kind: Kind,
    pub rarity: Rarity,
    pub ilvl: u32,
    pub base: Vec<Mod>,
    pub affixes: Vec<Mod>,
    pub enchant: u8,
    /// Each socket holds a gem (name + its mod) or is empty.
    pub sockets: Vec<Option<(String, Mod)>>,
    pub count: u32,
    pub value: u32,
    pub tint: Color,
    /// Underwear cut: 0 briefs, 1 boxers, 2 loincloth, 3 long johns.
    pub cut: u8,
}

pub const CUTS: [&str; 4] = ["Briefs", "Boxers", "Loincloth", "Long Johns"];
pub const CUT_STAT: [Stat; 4] = [Stat::Agility, Stat::Vitality, Stat::Might, Stat::Spirit];
pub const DYES: [Color; 10] = [
    Color::new(0.93, 0.91, 0.86, 1.0),
    Color::new(0.80, 0.22, 0.26, 1.0),
    Color::new(0.24, 0.42, 0.78, 1.0),
    Color::new(0.20, 0.62, 0.56, 1.0),
    Color::new(0.52, 0.30, 0.72, 1.0),
    Color::new(0.90, 0.68, 0.22, 1.0),
    Color::new(0.92, 0.50, 0.68, 1.0),
    Color::new(0.24, 0.26, 0.32, 1.0),
    Color::new(0.36, 0.60, 0.28, 1.0),
    Color::new(0.86, 0.46, 0.20, 1.0),
];

const BASE_NAMES: [[&str; 3]; 10] = [
    ["Reedweave Hood", "Glowcap Hat", "Archmycologist's Cowl"],
    ["Apprentice Robe", "Fenweave Robe", "Sporecaller Vestments"],
    ["Mosscloth Wraps", "Bogsilk Gloves", "Tidecaller Grips"],
    ["Linen Leggings", "Marshwalker Trousers", "Mycelial Legwraps"],
    ["Mud Sandals", "Wader Boots", "Striderhide Boots"],
    ["Linen", "Mossweave", "Bogsilk"],
    ["Gnarled Stick", "Glowcap Staff", "Staff of the Deep Fen"],
    ["Spore Pouch", "Glimmering Orb", "Tome of Tides"],
    ["Reed Ring", "Pearl Band", "Signet of the Elder Cap"],
    ["Snailshell Charm", "Lantern Pendant", "Heart of the Marsh"],
];

fn prefix(s: Stat) -> &'static str {
    use Stat::*;
    match s {
        Might => "Mighty",
        Agility => "Nimble",
        Intellect => "Sage's",
        Spirit => "Serene",
        Vitality => "Hardy",
        Luck => "Lucky",
        Hp => "Stout",
        Mana => "Brimming",
        SpellPower => "Empowered",
        Crit => "Keen",
        CritDmg => "Savage",
        Haste => "Quickened",
        Armor => "Warded",
        HpRegen => "Mending",
        ManaRegen => "Flowing",
        MoveSpeed => "Fleet",
        SporeDmg => "Sporebound",
        ArcaneDmg => "Starlit",
        TideDmg => "Tidal",
        Cdr => "Timeless",
        Leech => "Thirsting",
        MagicFind => "Gilded",
        Area => "Billowing",
        _ => "Odd",
    }
}

fn suffix(s: Stat) -> &'static str {
    use Stat::*;
    match s {
        Might => "of the Ox",
        Agility => "of the Dragonfly",
        Intellect => "of the Owl",
        Spirit => "of Still Water",
        Vitality => "of the Tortoise",
        Luck => "of Fortune",
        Hp => "of Vigour",
        Mana => "of the Deep",
        SpellPower => "of Power",
        Crit => "of Precision",
        CritDmg => "of Ruin",
        Haste => "of Haste",
        Armor => "of Bark",
        HpRegen => "of Regrowth",
        ManaRegen => "of the Spring",
        MoveSpeed => "of the Strider",
        SporeDmg => "of Rot",
        ArcaneDmg => "of Stars",
        TideDmg => "of the Tide",
        Cdr => "of Moments",
        Leech => "of the Leech",
        MagicFind => "of Plunder",
        Area => "of the Bloom",
        _ => "of Oddity",
    }
}

const AFFIX_POOL: [Stat; 23] = [
    Stat::Might,
    Stat::Agility,
    Stat::Intellect,
    Stat::Spirit,
    Stat::Vitality,
    Stat::Luck,
    Stat::Hp,
    Stat::Mana,
    Stat::SpellPower,
    Stat::Crit,
    Stat::CritDmg,
    Stat::Haste,
    Stat::Armor,
    Stat::HpRegen,
    Stat::ManaRegen,
    Stat::MoveSpeed,
    Stat::SporeDmg,
    Stat::ArcaneDmg,
    Stat::TideDmg,
    Stat::Cdr,
    Stat::Leech,
    Stat::MagicFind,
    Stat::Area,
];

fn round1(v: f32) -> f32 {
    if v >= 10.0 { v.round() } else { (v * 2.0).round() / 2.0 }
}

pub fn affix_val(stat: Stat, ilvl: u32, roll: f32) -> f32 {
    use Stat::*;
    let l = ilvl as f32;
    let v = match stat {
        Might | Agility | Intellect | Spirit | Vitality | Luck => 1.0 + l * 0.45,
        Hp => 8.0 + l * 4.0,
        Mana => 6.0 + l * 3.0,
        SpellPower => 2.0 + l,
        Crit => 1.0 + l * 0.15,
        CritDmg => 4.0 + l * 0.8,
        Haste => 1.0 + l * 0.2,
        Armor => 3.0 + l,
        HpRegen => 0.3 + l * 0.1,
        ManaRegen => 0.3 + l * 0.08,
        MoveSpeed => 2.0 + l * 0.15,
        SporeDmg | ArcaneDmg | TideDmg => 3.0 + l * 0.6,
        Cdr => 1.0 + l * 0.15,
        Leech => 0.5 + l * 0.05,
        MagicFind => 3.0 + l * 0.5,
        Area => 3.0 + l * 0.4,
        _ => 1.0,
    };
    round1((v * (0.7 + 0.6 * roll)).max(0.5))
}

pub fn roll_affix(rng: &mut Rng, ilvl: u32, avoid: &[Mod]) -> Mod {
    for _ in 0..20 {
        let s = *rng.pick(&AFFIX_POOL);
        if !avoid.iter().any(|m| m.stat == s) {
            return md(s, affix_val(s, ilvl, rng.f()));
        }
    }
    md(Stat::Hp, affix_val(Stat::Hp, ilvl, rng.f()))
}

fn base_mods(slot: Slot, ilvl: u32, cut: u8) -> Vec<Mod> {
    let l = ilvl as f32;
    match slot {
        Slot::Head => vec![md(Stat::Intellect, round1(1.0 + l * 0.5)), md(Stat::Armor, round1(2.0 + l))],
        Slot::Chest => vec![md(Stat::Hp, round1(10.0 + l * 6.0)), md(Stat::Armor, round1(4.0 + l * 1.5))],
        Slot::Hands => vec![md(Stat::Haste, round1(1.0 + l * 0.3)), md(Stat::Armor, round1(1.0 + l * 0.6))],
        Slot::Legs => vec![md(Stat::Vitality, round1(1.0 + l * 0.4)), md(Stat::Armor, round1(3.0 + l))],
        Slot::Feet => vec![md(Stat::MoveSpeed, round1(3.0 + l * 0.3)), md(Stat::Armor, round1(1.0 + l * 0.6))],
        Slot::Underwear => vec![md(Stat::Luck, round1(1.0 + l * 0.3)), md(CUT_STAT[cut as usize % 4], round1(1.0 + l * 0.3))],
        Slot::Weapon => vec![md(Stat::SpellPower, round1(4.0 + l * 2.2))],
        Slot::Offhand => vec![md(Stat::Mana, round1(10.0 + l * 5.0)), md(Stat::ManaRegen, round1(0.3 + l * 0.08))],
        Slot::Ring => vec![md(Stat::Crit, round1(1.0 + l * 0.2))],
        Slot::Amulet => vec![md(Stat::Spirit, round1(1.0 + l * 0.5))],
    }
}

pub fn roll_rarity(rng: &mut Rng, magic_find: f32) -> Rarity {
    let r = rng.f() / (1.0 + magic_find / 100.0);
    if r < 0.012 {
        Rarity::Legendary
    } else if r < 0.05 {
        Rarity::Epic
    } else if r < 0.18 {
        Rarity::Rare
    } else if r < 0.5 {
        Rarity::Uncommon
    } else {
        Rarity::Common
    }
}

pub fn make_gear(rng: &mut Rng, ilvl: u32, slot: Slot, rarity: Rarity, cut: Option<u8>, tint: Option<Color>) -> Item {
    let ilvl = ilvl.max(1);
    let cut = cut.unwrap_or(rng.int(4) as u8);
    let mut base = base_mods(slot, ilvl, cut);
    if rarity == Rarity::Legendary {
        for m in &mut base {
            m.val = round1(m.val * 1.3);
        }
    }
    let mut affixes: Vec<Mod> = vec![];
    for _ in 0..rarity.affixes() {
        let m = roll_affix(rng, ilvl, &affixes);
        affixes.push(m);
    }
    let tier = if ilvl < 5 { 0 } else if ilvl < 10 { 1 } else { 2 };
    let mut name = if slot == Slot::Underwear {
        format!("{} {}", BASE_NAMES[slot as usize][tier], CUTS[cut as usize % 4])
    } else {
        BASE_NAMES[slot as usize][tier].to_string()
    };
    if let Some(a) = affixes.first() {
        name = format!("{} {}", prefix(a.stat), name);
    }
    if let Some(a) = affixes.get(1) {
        name = format!("{} {}", name, suffix(a.stat));
    }
    Item {
        name,
        kind: Kind::Gear(slot),
        rarity,
        ilvl,
        base,
        affixes,
        enchant: 0,
        sockets: vec![],
        count: 1,
        value: (5 + ilvl * 3) * [1, 2, 4, 8, 20][rarity as usize],
        tint: tint.unwrap_or(*rng.pick(&DYES)),
        cut,
    }
}

/// Random drop.
pub fn gen_gear(rng: &mut Rng, ilvl: u32, magic_find: f32) -> Item {
    let slot = *rng.pick(&SLOTS);
    let rarity = roll_rarity(rng, magic_find);
    make_gear(rng, ilvl, slot, rarity, None, None)
}

const GEMS: [(&str, Stat, f32, (u8, u8, u8)); 6] = [
    ("Ruby", Stat::Hp, 18.0, (230, 60, 70)),
    ("Sapphire", Stat::Mana, 16.0, (70, 110, 240)),
    ("Emerald", Stat::SporeDmg, 4.0, (70, 220, 110)),
    ("Amethyst", Stat::SpellPower, 4.0, (180, 100, 240)),
    ("Topaz", Stat::Crit, 1.5, (250, 200, 70)),
    ("Moonstone", Stat::ManaRegen, 0.6, (200, 230, 250)),
];

pub fn make_gem(kind: usize, tier: u32) -> Item {
    let (n, stat, v, c) = GEMS[kind % GEMS.len()];
    let tier = tier.clamp(1, 3);
    let name = format!("{} {}", ["Chipped", "Polished", "Flawless"][tier as usize - 1], n);
    Item {
        name,
        kind: Kind::Gem,
        rarity: [Rarity::Uncommon, Rarity::Rare, Rarity::Epic][tier as usize - 1],
        ilvl: tier,
        base: vec![md(stat, round1(v * tier as f32))],
        affixes: vec![],
        enchant: 0,
        sockets: vec![],
        count: 1,
        value: 15 * tier * tier,
        tint: col(c.0, c.1, c.2),
        cut: 0,
    }
}

pub fn gen_gem(rng: &mut Rng, level: u32) -> Item {
    let tier = if level >= 9 && rng.chance(0.3) { 3 } else if level >= 5 && rng.chance(0.4) { 2 } else { 1 };
    make_gem(rng.int(GEMS.len()), tier)
}

pub fn potion(kind: u8, count: u32) -> Item {
    Item {
        name: if kind == 0 { "Glowcap Tonic".into() } else { "Dewdrop Draught".into() },
        kind: Kind::Potion(kind),
        rarity: Rarity::Common,
        ilvl: 1,
        base: vec![],
        affixes: vec![],
        enchant: 0,
        sockets: vec![],
        count,
        value: 6,
        tint: if kind == 0 { col(230, 70, 80) } else { col(70, 130, 240) },
        cut: 0,
    }
}

pub fn quest_item(id: u8, count: u32) -> Item {
    Item {
        name: ["Glowcap Spore"][id as usize].into(),
        kind: Kind::Quest(id),
        rarity: Rarity::Common,
        ilvl: 1,
        base: vec![],
        affixes: vec![],
        enchant: 0,
        sockets: vec![],
        count,
        value: 0,
        tint: col(255, 190, 90),
        cut: 0,
    }
}

impl Item {
    pub fn slot(&self) -> Option<Slot> {
        match self.kind {
            Kind::Gear(s) => Some(s),
            _ => None,
        }
    }
    pub fn stackable(&self) -> bool {
        !matches!(self.kind, Kind::Gear(_))
    }
    pub fn same_stack(&self, o: &Item) -> bool {
        self.stackable() && self.kind == o.kind && self.name == o.name
    }
    pub fn enchant_mult(&self) -> f32 {
        1.0 + 0.08 * self.enchant as f32
    }
    pub fn display_name(&self) -> String {
        if self.enchant > 0 { format!("{} +{}", self.name, self.enchant) } else { self.name.clone() }
    }
    /// Every modifier this item grants while worn.
    pub fn mods(&self) -> Vec<Mod> {
        let k = self.enchant_mult();
        let mut out: Vec<Mod> = self.base.iter().chain(&self.affixes).map(|m| md(m.stat, m.val * k)).collect();
        out.extend(self.sockets.iter().flatten().map(|(_, m)| *m));
        out
    }
    pub fn glyph(&self) -> &'static str {
        match self.kind {
            Kind::Gear(s) => s.glyph(),
            Kind::Gem => "Gm",
            Kind::Potion(0) => "HP",
            Kind::Potion(_) => "MP",
            Kind::Quest(_) => "Q",
        }
    }
    pub fn sell_value(&self) -> u32 {
        (self.value / 4).max(1) + self.enchant as u32 * 4
    }
}

// ---------------------------------------------------------------- upgrades

pub const MAX_ENCHANT: u8 = 10;

/// Chance that going from +n to +n+1 works.
pub fn enchant_chance(n: u8) -> f32 {
    match n {
        0..=2 => 1.0,
        3 => 0.8,
        4 => 0.65,
        5 => 0.5,
        6 => 0.4,
        7 => 0.3,
        8 => 0.2,
        _ => 0.15,
    }
}

/// (gold, dust)
pub fn enchant_cost(it: &Item) -> (u32, u32) {
    let n = it.enchant as u32;
    (10 + it.ilvl * 4 + n * n * 12, 2 + n * 3)
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum EnchantResult {
    Success,
    Fail,
    Downgrade,
}

/// `roll` is 0..1. Failing at +7 or above knocks the item down a level.
pub fn try_enchant(it: &mut Item, roll: f32) -> EnchantResult {
    if roll < enchant_chance(it.enchant) {
        it.enchant += 1;
        EnchantResult::Success
    } else if it.enchant >= 7 {
        it.enchant -= 1;
        EnchantResult::Downgrade
    } else {
        EnchantResult::Fail
    }
}

pub fn socket_cost(it: &Item) -> (u32, u32) {
    let n = it.sockets.len() as u32;
    (40 + n * 80, 6 + n * 10)
}

pub fn can_add_socket(it: &Item) -> bool {
    it.slot().is_some() && it.sockets.len() < it.rarity.max_sockets()
}

pub fn reforge_cost(it: &Item) -> (u32, u32) {
    (15 + it.ilvl * 5, 4)
}

pub fn reforge(it: &mut Item, idx: usize, rng: &mut Rng) {
    if idx < it.affixes.len() {
        let others: Vec<Mod> = it.affixes.clone();
        it.affixes[idx] = roll_affix(rng, it.ilvl, &others);
    }
}

pub fn salvage_yield(it: &Item) -> u32 {
    if it.slot().is_none() {
        return 0;
    }
    [1, 3, 7, 15, 40][it.rarity as usize] + it.ilvl / 3 + it.enchant as u32 * 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rarity_sets_affix_count_and_names() {
        let mut rng = Rng::new(3);
        for r in [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary] {
            let it = make_gear(&mut rng, 8, Slot::Chest, r, None, None);
            assert_eq!(it.affixes.len(), r as usize);
            let mut stats: Vec<usize> = it.affixes.iter().map(|m| m.stat as usize).collect();
            stats.dedup();
            stats.sort();
            stats.dedup();
            assert_eq!(stats.len(), it.affixes.len(), "affixes must not repeat a stat");
        }
        let u = make_gear(&mut rng, 1, Slot::Underwear, Rarity::Common, Some(2), None);
        assert!(u.name.contains("Loincloth"));
        assert_eq!(u.base[1].stat, Stat::Might);
    }

    #[test]
    fn enchanting_scales_mods_and_can_fail() {
        let mut rng = Rng::new(9);
        let mut it = make_gear(&mut rng, 5, Slot::Weapon, Rarity::Common, None, None);
        let before = it.mods()[0].val;
        assert_eq!(try_enchant(&mut it, 0.99), EnchantResult::Success, "+1 never fails");
        assert!((it.mods()[0].val - before * 1.08).abs() < 1e-3);
        it.enchant = 5;
        assert_eq!(try_enchant(&mut it, 0.9), EnchantResult::Fail);
        assert_eq!(it.enchant, 5);
        it.enchant = 8;
        assert_eq!(try_enchant(&mut it, 0.9), EnchantResult::Downgrade);
        assert_eq!(it.enchant, 7);
        for n in 0..MAX_ENCHANT - 1 {
            assert!(enchant_chance(n + 1) <= enchant_chance(n));
        }
    }

    #[test]
    fn sockets_reforge_salvage() {
        let mut rng = Rng::new(21);
        let mut it = make_gear(&mut rng, 6, Slot::Ring, Rarity::Rare, None, None);
        assert!(can_add_socket(&it));
        it.sockets.push(None);
        it.sockets.push(None);
        assert!(!can_add_socket(&it), "rare caps at 2 sockets");
        let gem = make_gem(0, 2);
        let n = it.mods().len();
        it.sockets[0] = Some((gem.name.clone(), gem.base[0]));
        assert_eq!(it.mods().len(), n + 1);
        let old = it.affixes[0];
        let kept = it.affixes[1];
        reforge(&mut it, 0, &mut rng);
        assert_ne!(it.affixes[0].stat, old.stat);
        assert_eq!(it.affixes[1], kept);
        assert!(salvage_yield(&it) >= 7);
        assert_eq!(salvage_yield(&potion(0, 1)), 0);
    }

    #[test]
    fn magic_find_improves_rolls() {
        let count = |mf: f32| {
            let mut rng = Rng::new(77);
            (0..4000).filter(|_| roll_rarity(&mut rng, mf) >= Rarity::Rare).count()
        };
        assert!(count(150.0) > count(0.0));
    }
}
