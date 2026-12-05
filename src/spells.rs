//! Spell definitions for the three schools.
use crate::util::col;
use macroquad::prelude::Color;

pub const SCHOOLS: [&str; 3] = ["Spore", "Arcane", "Tide"];
pub const SCHOOL_DESC: [&str; 3] = [
    "Rot, bloom and summoned shroomlings. Damage over time, hard to kill.",
    "Raw starlight. Burst damage, blinks and wards.",
    "Cold water. Slows, knockbacks and healing mist.",
];

pub fn school_col(s: usize) -> Color {
    [col(120, 230, 90), col(190, 120, 255), col(90, 200, 255)][s % 3]
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SK {
    Bolt,
    Dot,
    GroundAoe,
    Summon,
    Channel,
    Blink,
    Shield,
    Starfall,
    Lance,
    Wave,
    Hot,
    Maelstrom,
}

pub struct SpellDef {
    pub name: &'static str,
    pub abbr: &'static str,
    pub school: usize,
    pub kind: SK,
    pub cast: f32,
    pub cd: f32,
    pub mana: f32,
    pub base: f32,
    pub coef: f32,
    pub range: f32,
    pub unlock: u32,
    pub desc: &'static str,
}

impl SpellDef {
    pub fn needs_target(&self) -> bool {
        matches!(self.kind, SK::Bolt | SK::Dot | SK::GroundAoe | SK::Channel | SK::Starfall | SK::Lance)
    }
}

pub const SPELLS: [SpellDef; 12] = [
    SpellDef { name: "Spore Bolt", abbr: "Bolt", school: 0, kind: SK::Bolt, cast: 1.3, cd: 0.0, mana: 8.0, base: 10.0, coef: 0.9, range: 30.0, unlock: 1, desc: "Hurl a clump of spores. Leaves a little rot behind." },
    SpellDef { name: "Creeping Rot", abbr: "Rot", school: 0, kind: SK::Dot, cast: 0.0, cd: 0.0, mana: 12.0, base: 4.0, coef: 0.22, range: 30.0, unlock: 2, desc: "Instant. The target rots for 10 seconds." },
    SpellDef { name: "Puffball Burst", abbr: "Puff", school: 0, kind: SK::GroundAoe, cast: 1.8, cd: 8.0, mana: 22.0, base: 24.0, coef: 1.3, range: 28.0, unlock: 5, desc: "A puffball swells under the target and bursts, hitting everything nearby." },
    SpellDef { name: "Summon Shroomling", abbr: "Pet", school: 0, kind: SK::Summon, cast: 1.5, cd: 30.0, mana: 30.0, base: 4.0, coef: 0.35, range: 0.0, unlock: 8, desc: "A loyal shroomling fights beside you for 30 seconds." },
    SpellDef { name: "Arcane Missiles", abbr: "Misl", school: 1, kind: SK::Channel, cast: 2.4, cd: 0.0, mana: 16.0, base: 5.0, coef: 0.42, range: 30.0, unlock: 1, desc: "Channel five homing missiles." },
    SpellDef { name: "Blink", abbr: "Blnk", school: 1, kind: SK::Blink, cast: 0.0, cd: 12.0, mana: 10.0, base: 0.0, coef: 0.0, range: 12.0, unlock: 3, desc: "Instant. Teleport 12 m the way you are moving." },
    SpellDef { name: "Mana Ward", abbr: "Ward", school: 1, kind: SK::Shield, cast: 0.0, cd: 20.0, mana: 20.0, base: 30.0, coef: 1.5, range: 0.0, unlock: 4, desc: "Instant. A ward soaks up damage for 15 seconds." },
    SpellDef { name: "Starfall", abbr: "Star", school: 1, kind: SK::Starfall, cast: 2.2, cd: 22.0, mana: 40.0, base: 20.0, coef: 0.9, range: 30.0, unlock: 10, desc: "Three stars crash onto the target area." },
    SpellDef { name: "Frost Lance", abbr: "Lnce", school: 2, kind: SK::Lance, cast: 1.0, cd: 0.0, mana: 9.0, base: 8.0, coef: 0.75, range: 30.0, unlock: 1, desc: "A quick shard of marsh ice. Slows the target by 40%." },
    SpellDef { name: "Tidal Wave", abbr: "Wave", school: 2, kind: SK::Wave, cast: 0.0, cd: 10.0, mana: 18.0, base: 14.0, coef: 0.8, range: 10.0, unlock: 3, desc: "Instant. A wave knocks back everything in front of you." },
    SpellDef { name: "Mending Mist", abbr: "Mist", school: 2, kind: SK::Hot, cast: 0.0, cd: 14.0, mana: 20.0, base: 20.0, coef: 1.2, range: 0.0, unlock: 2, desc: "Instant. Heals you over 8 seconds." },
    SpellDef { name: "Maelstrom", abbr: "Mael", school: 2, kind: SK::Maelstrom, cast: 1.0, cd: 28.0, mana: 38.0, base: 5.0, coef: 0.3, range: 7.0, unlock: 9, desc: "A whirlpool drags enemies to you and grinds them for 5 seconds." },
];
