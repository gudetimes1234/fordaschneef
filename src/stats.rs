//! Attributes, modifiers and the derived numbers combat runs on.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Stat {
    Might,
    Agility,
    Intellect,
    Spirit,
    Vitality,
    Luck,
    Hp,
    Mana,
    SpellPower,
    Crit,
    CritDmg,
    Haste,
    Armor,
    HpRegen,
    ManaRegen,
    MoveSpeed,
    SporeDmg,
    ArcaneDmg,
    TideDmg,
    Cdr,
    Leech,
    HpPct,
    ManaPct,
    CostRed,
    MagicFind,
    Area,
}

pub const NSTAT: usize = 26;
pub const ATTRS: [Stat; 6] = [Stat::Might, Stat::Agility, Stat::Intellect, Stat::Spirit, Stat::Vitality, Stat::Luck];
pub const ATTR_HELP: [&str; 6] = [
    "Might: armour, a little spell power, a little health",
    "Agility: cast speed, crit chance, run speed",
    "Intellect: spell power and maximum mana",
    "Spirit: mana and health regeneration",
    "Vitality: maximum health",
    "Luck: crit chance and better loot",
];

impl Stat {
    pub fn name(self) -> &'static str {
        use Stat::*;
        match self {
            Might => "Might",
            Agility => "Agility",
            Intellect => "Intellect",
            Spirit => "Spirit",
            Vitality => "Vitality",
            Luck => "Luck",
            Hp => "Health",
            Mana => "Mana",
            SpellPower => "Spell Power",
            Crit => "Crit Chance",
            CritDmg => "Crit Damage",
            Haste => "Cast Speed",
            Armor => "Armour",
            HpRegen => "Health per sec",
            ManaRegen => "Mana per sec",
            MoveSpeed => "Run Speed",
            SporeDmg => "Spore Damage",
            ArcaneDmg => "Arcane Damage",
            TideDmg => "Tide Damage",
            Cdr => "Cooldown Recovery",
            Leech => "Damage Leeched as Health",
            HpPct => "Maximum Health",
            ManaPct => "Maximum Mana",
            CostRed => "Reduced Mana Cost",
            MagicFind => "Magic Find",
            Area => "Area of Effect",
        }
    }
    pub fn is_pct(self) -> bool {
        use Stat::*;
        matches!(self, Crit | CritDmg | Haste | MoveSpeed | SporeDmg | ArcaneDmg | TideDmg | Cdr | Leech | HpPct | ManaPct | CostRed | MagicFind | Area)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mod {
    pub stat: Stat,
    pub val: f32,
}

pub fn md(stat: Stat, val: f32) -> Mod {
    Mod { stat, val }
}

impl Mod {
    pub fn text(&self) -> String {
        let v = if self.val.abs() < 10.0 && self.val.fract().abs() > 0.05 { format!("{:.1}", self.val) } else { format!("{:.0}", self.val) };
        format!("+{}{} {}", v, if self.stat.is_pct() { "%" } else { "" }, self.stat.name())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Keystone {
    BloodMagic,
    ArcaneEcho,
    Pandemic,
    DeepFreeze,
    ManaShield,
    GlassCannon,
}

impl Keystone {
    pub fn name(self) -> &'static str {
        match self {
            Keystone::BloodMagic => "Blood Magic",
            Keystone::ArcaneEcho => "Arcane Echo",
            Keystone::Pandemic => "Pandemic",
            Keystone::DeepFreeze => "Deep Freeze",
            Keystone::ManaShield => "Mind Over Matter",
            Keystone::GlassCannon => "Glass Cannon",
        }
    }
    pub fn desc(self) -> &'static str {
        match self {
            Keystone::BloodMagic => "Spells cost health instead of mana. +25% spell damage.",
            Keystone::ArcaneEcho => "Bolts, lances and missiles have a 30% chance to fire twice.",
            Keystone::Pandemic => "When a rotting enemy dies, its rot spreads to enemies within 9 m.",
            Keystone::DeepFreeze => "Tide slows freeze the target solid for 1.5 s instead.",
            Keystone::ManaShield => "Half of all damage you take drains mana instead of health.",
            Keystone::GlassCannon => "+40% spell damage. -25% maximum health.",
        }
    }
}

#[derive(Clone, Default, Debug)]
pub struct Derived {
    pub raw: [f32; NSTAT],
    pub hp_max: f32,
    pub mana_max: f32,
    pub spell_power: f32,
    pub crit: f32,
    pub crit_mult: f32,
    pub haste: f32,
    pub armor: f32,
    pub hp_regen: f32,
    pub mana_regen: f32,
    pub move_speed: f32,
    pub school: [f32; 3],
    pub cdr: f32,
    pub leech: f32,
    pub cost_mult: f32,
    pub magic_find: f32,
    pub area: f32,
    pub dmg_mult: f32,
    pub keystones: [bool; 6],
}

impl Derived {
    pub fn has(&self, k: Keystone) -> bool {
        self.keystones[k as usize]
    }
    /// Fraction of a hit that armour removes.
    pub fn mitigation(&self, attacker_level: u32) -> f32 {
        self.armor / (self.armor + 60.0 + 12.0 * attacker_level as f32)
    }
}

/// `school` is the mage's chosen school, which gets a flat 15% bonus.
pub fn derive(level: u32, attrs: [i32; 6], mods: &[Mod], keystones: [bool; 6], school: usize) -> Derived {
    let mut raw = [0.0f32; NSTAT];
    for (i, a) in attrs.iter().enumerate() {
        raw[i] = *a as f32;
    }
    for m in mods {
        raw[m.stat as usize] += m.val;
    }
    let g = |s: Stat| raw[s as usize];
    let lvl = level as f32;
    let mut d = Derived { raw, keystones, ..Default::default() };
    d.hp_max = (60.0 + 12.0 * lvl + g(Stat::Vitality) * 10.0 + g(Stat::Might) * 2.0 + g(Stat::Hp)) * (1.0 + g(Stat::HpPct) / 100.0);
    d.mana_max = (40.0 + 6.0 * lvl + g(Stat::Intellect) * 8.0 + g(Stat::Mana)) * (1.0 + g(Stat::ManaPct) / 100.0);
    d.spell_power = g(Stat::Intellect) + g(Stat::Might) * 0.3 + g(Stat::SpellPower);
    d.crit = (5.0 + g(Stat::Agility) * 0.4 + g(Stat::Luck) * 0.3 + g(Stat::Crit)).min(75.0);
    d.crit_mult = 1.5 + g(Stat::CritDmg) / 100.0;
    d.haste = g(Stat::Agility) * 0.5 + g(Stat::Haste);
    d.armor = g(Stat::Might) + g(Stat::Armor);
    d.hp_regen = 0.5 + g(Stat::Spirit) * 0.1 + g(Stat::Vitality) * 0.1 + g(Stat::HpRegen);
    d.mana_regen = 1.5 + g(Stat::Spirit) * 0.35 + g(Stat::ManaRegen);
    d.move_speed = 6.5 * (1.0 + (g(Stat::Agility) * 0.2 + g(Stat::MoveSpeed)).min(60.0) / 100.0);
    for s in 0..3 {
        d.school[s] = 1.0 + raw[Stat::SporeDmg as usize + s] / 100.0 + if s == school { 0.15 } else { 0.0 };
    }
    d.cdr = g(Stat::Cdr).min(50.0);
    d.leech = g(Stat::Leech);
    d.cost_mult = (1.0 - g(Stat::CostRed) / 100.0).max(0.4);
    d.magic_find = g(Stat::Luck) + g(Stat::MagicFind);
    d.area = 1.0 + g(Stat::Area) / 100.0;
    d.dmg_mult = 1.0;
    if d.has(Keystone::BloodMagic) {
        d.dmg_mult += 0.25;
    }
    if d.has(Keystone::GlassCannon) {
        d.dmg_mult += 0.4;
        d.hp_max *= 0.75;
    }
    d
}

pub fn xp_for(level: u32) -> u32 {
    (60.0 * (level as f32).powf(1.5)) as u32
}

pub const MAX_LEVEL: u32 = 20;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attributes_feed_derived_stats() {
        let base = derive(1, [5; 6], &[], [false; 6], 0);
        let smart = derive(1, [5, 5, 15, 5, 5, 5], &[], [false; 6], 0);
        assert!(smart.spell_power > base.spell_power);
        assert!(smart.mana_max > base.mana_max);
        assert_eq!(smart.hp_max, base.hp_max);
        assert!((base.school[0] - 1.15).abs() < 1e-5 && (base.school[1] - 1.0).abs() < 1e-5);
    }

    #[test]
    fn mods_and_keystones_apply() {
        let mut ks = [false; 6];
        ks[Keystone::GlassCannon as usize] = true;
        let d = derive(5, [5; 6], &[md(Stat::Hp, 100.0), md(Stat::ArcaneDmg, 20.0)], ks, 1);
        let plain = derive(5, [5; 6], &[md(Stat::Hp, 100.0)], [false; 6], 1);
        assert!((d.hp_max - plain.hp_max * 0.75).abs() < 0.01);
        assert!((d.school[1] - 1.35).abs() < 1e-5);
        assert!((d.dmg_mult - 1.4).abs() < 1e-5);
    }

    #[test]
    fn xp_curve_rises() {
        for l in 1..MAX_LEVEL {
            assert!(xp_for(l + 1) > xp_for(l));
        }
    }

    #[test]
    fn mod_text_is_readable() {
        assert_eq!(md(Stat::Intellect, 4.0).text(), "+4 Intellect");
        assert_eq!(md(Stat::Crit, 2.5).text(), "+2.5% Crit Chance");
    }
}
