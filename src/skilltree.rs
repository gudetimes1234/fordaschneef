//! The Mycelium: a passive skill web. Three school sectors, rings of small nodes, notables and keystones.
use crate::stats::*;
use crate::util::hash2;
use macroquad::prelude::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum NodeKind {
    Start,
    Small,
    Notable,
    Keystone(Keystone),
}

pub struct Node {
    pub pos: Vec2,
    pub kind: NodeKind,
    pub name: String,
    pub mods: Vec<Mod>,
    pub sector: usize,
    pub links: Vec<usize>,
}

pub struct SkillTree {
    pub nodes: Vec<Node>,
    pub taken: Vec<bool>,
}

const RINGS: usize = 7;
const SMALL: [[(Stat, f32); 6]; 3] = [
    [(Stat::SporeDmg, 4.0), (Stat::Vitality, 3.0), (Stat::Hp, 16.0), (Stat::HpRegen, 0.6), (Stat::Leech, 0.5), (Stat::Area, 4.0)],
    [(Stat::ArcaneDmg, 4.0), (Stat::Intellect, 3.0), (Stat::Mana, 18.0), (Stat::Crit, 1.5), (Stat::Cdr, 2.0), (Stat::CritDmg, 6.0)],
    [(Stat::TideDmg, 4.0), (Stat::Spirit, 3.0), (Stat::ManaRegen, 0.5), (Stat::Armor, 8.0), (Stat::Haste, 2.0), (Stat::CostRed, 2.0)],
];
const BORDER: [(Stat, f32); 4] = [(Stat::Might, 3.0), (Stat::Agility, 3.0), (Stat::Luck, 3.0), (Stat::MoveSpeed, 2.0)];
const NOTABLES: [[(&str, Stat, f32, Stat, f32); 3]; 3] = [
    [("Rot Bloom", Stat::SporeDmg, 12.0, Stat::Area, 8.0), ("Mycelial Vigour", Stat::HpPct, 8.0, Stat::HpRegen, 1.5), ("Spore Storm", Stat::SporeDmg, 16.0, Stat::Leech, 1.5)],
    [("Ley Attunement", Stat::ArcaneDmg, 12.0, Stat::ManaPct, 8.0), ("Astral Focus", Stat::Crit, 4.0, Stat::CritDmg, 20.0), ("Unbound Mind", Stat::ArcaneDmg, 16.0, Stat::Cdr, 6.0)],
    [("Undertow", Stat::TideDmg, 12.0, Stat::Haste, 5.0), ("Still Waters", Stat::ManaRegen, 1.5, Stat::CostRed, 6.0), ("Moon's Pull", Stat::TideDmg, 16.0, Stat::Armor, 25.0)],
];
const KEYSTONES: [[Keystone; 2]; 3] = [[Keystone::Pandemic, Keystone::BloodMagic], [Keystone::ArcaneEcho, Keystone::GlassCannon], [Keystone::DeepFreeze, Keystone::ManaShield]];

fn ring_start(k: usize) -> usize {
    // nodes before ring k: 1 start + 3*(1+..+(k-1))
    1 + 3 * (k - 1) * k / 2
}

fn link(nodes: &mut [Node], a: usize, b: usize) {
    if a != b && !nodes[a].links.contains(&b) {
        nodes[a].links.push(b);
        nodes[b].links.push(a);
    }
}

fn angle_of(k: usize, j: usize) -> f32 {
    (j as f32 + 0.5) / (3 * k) as f32 * TAU - TAU / 4.0
}

impl SkillTree {
    pub fn generate() -> SkillTree {
        let mut nodes = vec![Node { pos: Vec2::ZERO, kind: NodeKind::Start, name: "Awakening".into(), mods: vec![], sector: 0, links: vec![] }];
        for k in 1..=RINGS {
            for j in 0..3 * k {
                let a = angle_of(k, j);
                let sector = j / k;
                let in_sector = j % k;
                let jitter = (hash2(k as i32, j as i32, 4) - 0.5) * 0.18;
                let pos = vec2(a.cos(), a.sin()) * (k as f32 + jitter);
                let notable = k % 2 == 0 && in_sector == k / 2;
                let (kind, name, mods) = if notable {
                    let (n, s1, v1, s2, v2) = NOTABLES[sector][k / 2 - 1];
                    (NodeKind::Notable, n.to_string(), vec![md(s1, v1), md(s2, v2)])
                } else {
                    let h = (hash2(k as i32 * 7, j as i32 * 3, 11) * 1000.0) as usize;
                    // sector edges carry the general-purpose stats
                    let (s, v) = if in_sector == 0 && k > 1 { BORDER[h % 4] } else { SMALL[sector][h % 6] };
                    (NodeKind::Small, s.name().to_string(), vec![md(s, v)])
                };
                nodes.push(Node { pos, kind, name, mods, sector, links: vec![] });
            }
        }
        // spokes inward: every node hangs off the nearest node of the ring below, so the web is always connected
        for k in 1..=RINGS {
            for j in 0..3 * k {
                let me = ring_start(k) + j;
                if k == 1 {
                    link(&mut nodes, me, 0);
                    continue;
                }
                let a = angle_of(k, j);
                let n = 3 * (k - 1);
                let best = (0..n)
                    .min_by(|&x, &y| {
                        let dx = crate::util::angle_diff(a, angle_of(k - 1, x)).abs();
                        let dy = crate::util::angle_diff(a, angle_of(k - 1, y)).abs();
                        dx.total_cmp(&dy)
                    })
                    .unwrap();
                link(&mut nodes, me, ring_start(k - 1) + best);
                // and some rim links, so there are loops and shortcuts
                if hash2(k as i32, j as i32, 23) < 0.62 {
                    link(&mut nodes, me, ring_start(k) + (j + 1) % (3 * k));
                }
            }
        }
        for s in 0..3 {
            for q in 0..2 {
                let j = s * RINGS + if q == 0 { 2 } else { 5 };
                let a = angle_of(RINGS, j);
                let ks = KEYSTONES[s][q];
                let idx = nodes.len();
                nodes.push(Node { pos: vec2(a.cos(), a.sin()) * (RINGS as f32 + 1.25), kind: NodeKind::Keystone(ks), name: ks.name().into(), mods: vec![], sector: s, links: vec![] });
                link(&mut nodes, idx, ring_start(RINGS) + j);
            }
        }
        let mut taken = vec![false; nodes.len()];
        taken[0] = true;
        SkillTree { nodes, taken }
    }

    pub fn can_take(&self, i: usize) -> bool {
        !self.taken[i] && self.nodes[i].links.iter().any(|&l| self.taken[l])
    }

    pub fn take(&mut self, i: usize) -> bool {
        if self.can_take(i) {
            self.taken[i] = true;
            true
        } else {
            false
        }
    }

    pub fn spent(&self) -> usize {
        self.taken.iter().filter(|t| **t).count() - 1
    }

    pub fn reset(&mut self) {
        for t in &mut self.taken {
            *t = false;
        }
        self.taken[0] = true;
    }

    pub fn mods(&self) -> Vec<Mod> {
        self.nodes.iter().zip(&self.taken).filter(|(_, t)| **t).flat_map(|(n, _)| n.mods.iter().copied()).collect()
    }

    pub fn keystones(&self) -> [bool; 6] {
        let mut out = [false; 6];
        for (n, t) in self.nodes.iter().zip(&self.taken) {
            if let (NodeKind::Keystone(k), true) = (n.kind, *t) {
                out[k as usize] = true;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_is_connected_and_symmetric() {
        let t = SkillTree::generate();
        assert!(t.nodes.len() >= 90, "{} nodes", t.nodes.len());
        let mut seen = vec![false; t.nodes.len()];
        let mut stack = vec![0];
        while let Some(i) = stack.pop() {
            if std::mem::replace(&mut seen[i], true) {
                continue;
            }
            for &l in &t.nodes[i].links {
                assert!(t.nodes[l].links.contains(&i), "link {i}->{l} is one-way");
                assert_ne!(l, i);
                stack.push(l);
            }
        }
        assert!(seen.iter().all(|s| *s), "every node must be reachable from the start");
    }

    #[test]
    fn allocation_needs_a_neighbour() {
        let mut t = SkillTree::generate();
        let far = t.nodes.len() - 1;
        assert!(!t.take(far), "cannot jump to a keystone");
        let first = t.nodes[0].links[0];
        assert!(t.take(first));
        assert!(!t.take(first), "cannot take twice");
        assert_eq!(t.spent(), 1);
        assert_eq!(t.mods().len(), t.nodes[first].mods.len());
        t.reset();
        assert_eq!(t.spent(), 0);
    }

    #[test]
    fn six_keystones_and_nine_notables() {
        let t = SkillTree::generate();
        assert_eq!(t.nodes.iter().filter(|n| matches!(n.kind, NodeKind::Keystone(_))).count(), 6);
        assert_eq!(t.nodes.iter().filter(|n| n.kind == NodeKind::Notable).count(), 9);
        for s in 0..3 {
            assert!(t.nodes.iter().filter(|n| n.sector == s).count() > 25);
        }
    }
}
