//! The quest chain, from getting dressed to felling Old Mirejaw.

pub const NPC_ELDER: usize = 0;
pub const NPC_TAILOR: usize = 1;
pub const NPC_VENDOR: usize = 2;
pub const NPC_ENCHANTER: usize = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Obj {
    Talk(usize),
    Kill(usize, u32),
    Collect(u8, u32),
    Enchant,
}

impl Obj {
    pub fn need(&self) -> u32 {
        match self {
            Obj::Kill(_, n) | Obj::Collect(_, n) => *n,
            _ => 1,
        }
    }
}

pub struct QuestDef {
    pub name: &'static str,
    pub giver: usize,
    pub turn_in: usize,
    pub text: &'static str,
    pub done_text: &'static str,
    pub obj: Obj,
    pub obj_text: &'static str,
    pub xp: u32,
    pub gold: u32,
    pub reward_text: &'static str,
    /// Quests that must be finished first.
    pub needs: &'static [usize],
}

pub const QUESTS: [QuestDef; 6] = [
    QuestDef {
        name: "Get Dressed",
        giver: NPC_ELDER,
        turn_in: NPC_TAILOR,
        text: "Awake at last, apprentice. And in nothing but your smallclothes. You cannot face the marsh like that. Pim the tailor owes me a favour: go and see him at his stall by the Sporefont, and pick out something fresh while you are there.",
        done_text: "Thrumm sent you? Oh my. Yes, I see the problem. Let's start from the skin out: choose a pair. Then take this robe and hat, on the house.",
        obj: Obj::Talk(NPC_TAILOR),
        obj_text: "Speak to Pim the tailor",
        xp: 40,
        gold: 5,
        reward_text: "Your choice of underwear, an Apprentice Robe and a hat",
        needs: &[],
    },
    QuestDef {
        name: "Lurkers in the Reeds",
        giver: NPC_ELDER,
        turn_in: NPC_ELDER,
        text: "Now you look like a mage. Bog lurkers have been creeping up on the pier at night. Thin them out. You will find them in the Drowned Bog, west and south of town.",
        done_text: "Six fewer sets of teeth in the dark. Take this staff. It will serve you better than bare hands.",
        obj: Obj::Kill(0, 6),
        obj_text: "Bog Lurkers slain",
        xp: 160,
        gold: 20,
        reward_text: "A staff",
        needs: &[0],
    },
    QuestDef {
        name: "Glowcap Harvest",
        giver: NPC_ENCHANTER,
        turn_in: NPC_ENCHANTER,
        text: "My enchantments run on glowcap spores, and the spore bats eat them all. Bring me five spores. The bats carry them in their tails.",
        done_text: "Perfect, still warm. Here: gems, and dust for your first enchantment.",
        obj: Obj::Collect(0, 5),
        obj_text: "Glowcap Spores",
        xp: 220,
        gold: 25,
        reward_text: "Two gems and 20 arcane dust",
        needs: &[0],
    },
    QuestDef {
        name: "Tempered by the Marsh",
        giver: NPC_ENCHANTER,
        turn_in: NPC_ENCHANTER,
        text: "Dust is no use in your pocket. Hand me any piece of gear and I will show you: enchant one item at my table.",
        done_text: "You felt that hum? That is the marsh agreeing with you. Take this ring.",
        obj: Obj::Enchant,
        obj_text: "Enchant an item",
        xp: 150,
        gold: 0,
        reward_text: "A rare ring",
        needs: &[2],
    },
    QuestDef {
        name: "Stride and Seek",
        giver: NPC_VENDOR,
        turn_in: NPC_VENDOR,
        text: "Marsh striders are trampling my supply route through Emberglow Grove, east of here. Four of them, tall as huts. Bring them down and I will make it worth your while.",
        done_text: "Ha! The caravans can roll again. Boots made from the hide of the first strider I ever dropped. Yours.",
        obj: Obj::Kill(2, 4),
        obj_text: "Marsh Striders slain",
        xp: 520,
        gold: 60,
        reward_text: "Rare boots and tonics",
        needs: &[1],
    },
    QuestDef {
        name: "Old Mirejaw",
        giver: NPC_ELDER,
        turn_in: NPC_ELDER,
        text: "The rot spreading from the north has a source. Old Mirejaw, a fen giant older than this town, has woken in his hollow at the end of the causeway. Follow the raised path north. Do not go unprepared.",
        done_text: "The hollow is quiet. Glimmercap owes you its nights, mage. This was cut from his own root. Wield it well.",
        obj: Obj::Kill(3, 1),
        obj_text: "Old Mirejaw slain",
        xp: 1500,
        gold: 250,
        reward_text: "Mirejaw's Rootstaff (legendary)",
        needs: &[1, 4],
    },
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum QState {
    Locked,
    Available,
    Active,
    Done,
}

pub struct Quests {
    pub state: [QState; 6],
    pub progress: [u32; 6],
}

impl Quests {
    pub fn new() -> Quests {
        let mut q = Quests { state: [QState::Locked; 6], progress: [0; 6] };
        q.unlock();
        q
    }

    fn unlock(&mut self) {
        for (i, d) in QUESTS.iter().enumerate() {
            if self.state[i] == QState::Locked && d.needs.iter().all(|&n| self.state[n] == QState::Done) {
                self.state[i] = QState::Available;
            }
        }
    }

    pub fn accept(&mut self, i: usize) {
        if self.state[i] == QState::Available {
            self.state[i] = QState::Active;
            self.progress[i] = 0;
        }
    }

    pub fn ready(&self, i: usize) -> bool {
        self.state[i] == QState::Active && self.progress[i] >= QUESTS[i].obj.need()
    }

    pub fn complete(&mut self, i: usize) {
        self.state[i] = QState::Done;
        self.unlock();
    }

    /// Returns true when a tracked objective moved.
    pub fn on_kill(&mut self, kind: usize) -> bool {
        self.bump(|o| matches!(o, Obj::Kill(k, _) if *k == kind))
    }
    pub fn on_talk(&mut self, npc: usize) -> bool {
        self.bump(|o| matches!(o, Obj::Talk(n) if *n == npc))
    }
    pub fn on_enchant(&mut self) -> bool {
        self.bump(|o| matches!(o, Obj::Enchant))
    }
    /// Collect quests track the bag count directly.
    pub fn set_collected(&mut self, item: u8, have: u32) {
        for (i, d) in QUESTS.iter().enumerate() {
            if self.state[i] == QState::Active {
                if let Obj::Collect(it, n) = d.obj {
                    if it == item {
                        self.progress[i] = have.min(n);
                    }
                }
            }
        }
    }

    fn bump(&mut self, f: impl Fn(&Obj) -> bool) -> bool {
        let mut moved = false;
        for (i, d) in QUESTS.iter().enumerate() {
            if self.state[i] == QState::Active && f(&d.obj) && self.progress[i] < d.obj.need() {
                self.progress[i] += 1;
                moved = true;
            }
        }
        moved
    }

    /// Quest this NPC can hand in right now, else one they offer.
    pub fn for_npc(&self, npc: usize) -> (Option<usize>, Option<usize>) {
        let turn_in = (0..QUESTS.len()).find(|&i| QUESTS[i].turn_in == npc && self.ready(i));
        let offer = (0..QUESTS.len()).find(|&i| QUESTS[i].giver == npc && self.state[i] == QState::Available);
        (turn_in, offer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_unlocks_in_order() {
        let mut q = Quests::new();
        assert_eq!(q.state[0], QState::Available);
        assert!(q.state[1..].iter().all(|s| *s == QState::Locked));
        q.accept(0);
        assert!(!q.ready(0));
        assert!(q.on_talk(NPC_TAILOR));
        assert!(q.ready(0));
        assert_eq!(q.for_npc(NPC_TAILOR).0, Some(0));
        q.complete(0);
        assert_eq!(q.state[1], QState::Available);
        assert_eq!(q.state[2], QState::Available);
        assert_eq!(q.state[5], QState::Locked);
    }

    #[test]
    fn kills_only_count_for_active_quests() {
        let mut q = Quests::new();
        q.accept(0);
        q.on_talk(NPC_TAILOR);
        q.complete(0);
        assert!(!q.on_kill(0), "not accepted yet");
        q.accept(1);
        for _ in 0..6 {
            assert!(q.on_kill(0));
        }
        assert!(!q.on_kill(0), "does not overcount");
        assert!(!q.on_kill(2));
        assert!(q.ready(1));
        q.complete(1);
        assert_eq!(q.state[4], QState::Available);
        q.accept(2);
        q.set_collected(0, 3);
        assert!(!q.ready(2));
        q.set_collected(0, 9);
        assert!(q.ready(2));
    }

    #[test]
    fn boss_needs_both_branches() {
        let mut q = Quests::new();
        for i in [0, 1] {
            q.accept(i);
            q.progress[i] = 99;
            q.complete(i);
        }
        assert_eq!(q.state[5], QState::Locked);
        q.accept(4);
        q.progress[4] = 4;
        q.complete(4);
        assert_eq!(q.state[5], QState::Available);
    }
}
