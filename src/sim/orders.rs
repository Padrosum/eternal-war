//! Tek savaş emirleri. Tüm durum hamlelerden yeniden üretilir.
use super::{
    battle::{Battle, Event, WinReason},
    hex::Hex,
    units::{Ability, Kind, Side},
};
use Side::{Heaven, Rebel};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mission {
    #[default]
    Classic,
    Loyalty,
    LastStand,
    Hunt,
    Escort,
    Seals,
    Rescue,
    Gate,
    Flood,
    Waves,
    Siege,
    Crown,
    Oracle,
}
use Mission::*;
impl Mission {
    pub const ALL: [Self; 13] = [
        Classic, Loyalty, LastStand, Hunt, Escort, Seals, Rescue, Gate, Flood, Waves, Siege, Crown, Oracle,
    ];
    pub fn label(self, en: bool) -> &'static str {
        let labels = if en {
            [
                "Classic",
                "Keep Azazel loyal · 6",
                "Survive · 10",
                "Kill Lucifer · 8",
                "Gabriel → east",
                "Hold 3 seals",
                "2 wounded → east",
                "Guard west · 8",
                "Flood · hold center",
                "Endless waves",
                "Siege · take east keep",
                "Crown · hold 2 of 3",
                "God’s Eye · AI vs AI",
            ]
        } else {
            [
                "Klasik",
                "Azazel sadık kalsın · 6",
                "Dayan · 10",
                "Lucifer’i öldür · 8",
                "Cebrail → doğu",
                "3 mührü tut",
                "2 yaralı → doğu",
                "Batıyı koru · 8",
                "Tufan · merkezi tut",
                "Sonsuz dalga",
                "Kuşatma · doğu kalesini al",
                "Taç · 3 kentten 2’sini tut",
                "Tanrının Gözü · YZ vs YZ",
            ]
        };
        labels[self as usize]
    }
    pub fn limit(self) -> u32 {
        match self {
            Loyalty => 6,
            LastStand => 10,
            Hunt | Gate => 8,
            Flood => 9,
            Siege => 12,
            Crown => 10,
            Waves => u32::MAX,
            _ => 20,
        }
    }
}
impl Battle {
    pub fn objective(&self, h: Hex) -> bool {
        let (x, y) = h.to_offset();
        match self.setup.mission {
            Escort | Rescue => x == self.cols - 1,
            Gate => x == 0,
            Siege => (x, y) == (10, 4),
            Crown => matches!((x, y), (4, 2) | (6, 6) | (8, 2)),
            Seals => x == self.cols / 2 && [1, self.rows / 2, self.rows - 2].contains(&y),
            Flood => x == self.cols / 2 && y == self.rows / 2,
            _ => false,
        }
    }
    pub fn flooded(&self, h: Hex) -> bool {
        let (x, y) = h.to_offset();
        self.setup.mission == Flood && x.min(self.cols - 1 - x).min(y.min(self.rows - 1 - y)) < (self.round / 2) as i32
    }
    pub fn prepare_orders(&mut self) {
        let m = self.setup.mission;
        if m == Classic {
            return;
        }
        self.setup.max_rounds = m.limit();
        self.setup.leader_rule = false;
        let special = match m {
            Loyalty => Some(Kind::Azazel),
            Escort => Some(Kind::Gabriel),
            _ => None,
        };
        if let Some(k) = special
            && !self.alive(Heaven).any(|u| u.kind == k)
        {
            let Some(h) = self.map.keys().copied().find(|h| h.to_offset().0 < 3 && self.unit_at(*h).is_none()) else {
                return;
            };
            self.add_unit(k, Heaven, h);
        }
        if self.setup.second_age() {
            for u in &mut self.units {
                if u.kind == Kind::RedDemon {
                    u.hp += 4;
                }
            }
            for y in 0..self.rows {
                for x in 0..self.cols {
                    let t = if (x == 3 || x == 9) && y == 4 {
                        super::units::Terrain::Pillars
                    } else {
                        super::units::Terrain::Garden
                    };
                    let h = Hex::from_offset(x, y);
                    if t == super::units::Terrain::Pillars {
                        self.map.insert(h, t);
                    } else {
                        if self.setup.tiles[(y * self.cols + x) as usize] == 0 && !self.objective(h) {
                            let terrain = match (x * 5 + y * 13 + self.setup.seed as i32 % 17).rem_euclid(7) {
                                0 | 1 | 3 | 5 => super::units::Terrain::Marble,
                                2 => super::units::Terrain::Cloud,
                                _ => t,
                            };
                            self.map.insert(h, terrain);
                        }
                    }
                }
            }
        }
        for y in 0..self.rows {
            let h = Hex::from_offset(self.cols / 2, y);
            if self.objective(h) {
                self.map.insert(h, super::units::Terrain::Marble);
            }
        }
        if m == Siege {
            for y in 0..self.rows {
                self.map.insert(Hex::from_offset(8, y), super::units::Terrain::Pillars);
            }
            self.map.insert(Hex::from_offset(10, 4), super::units::Terrain::Marble);
        }
        if m == Crown {
            for (x, y) in [(4, 2), (6, 6), (8, 2)] {
                self.map.insert(Hex::from_offset(x, y), super::units::Terrain::Pillars);
            }
        }
        if m == Rescue {
            while self.alive(Heaven).filter(|u| !u.kind.stats().hero).count() < 3 {
                let Some(h) = self.map.keys().copied().find(|h| h.to_offset().0 < 3 && self.unit_at(*h).is_none()) else {
                    break;
                };
                self.add_unit(Kind::Guard, Heaven, h);
            }
            for u in self.units.iter_mut().filter(|u| u.side == Heaven && !u.kind.stats().hero).take(3) {
                u.hp = u.hp.min(2);
                self.evacuate.push(u.id);
            }
        }
        if m == Loyalty {
            for u in &mut self.units {
                if u.kind == Kind::Azazel {
                    u.doubt = 2;
                }
            }
        }
    }
    pub fn order_goal(&self, id: u32) -> Option<Hex> {
        let u = self.unit(id)?;
        match self.setup.mission {
            Loyalty if u.side == Rebel => self.alive(Heaven).find(|o| o.kind == Kind::Azazel).map(|o| o.hex),
            Hunt if u.side == Heaven => self.alive(Rebel).find(|o| o.kind == Kind::Lucifer).map(|o| o.hex),
            Escort if u.side == Rebel => self.alive(Heaven).find(|o| o.kind == Kind::Gabriel).map(|o| o.hex),
            Escort if u.kind != Kind::Gabriel => None,
            Rescue if !self.evacuate.contains(&id) => None,
            Gate if u.side == Heaven => None,
            _ => self
                .map
                .keys()
                .copied()
                .filter(|h| self.objective(*h) && self.unit_at(*h).is_none_or(|o| o.side != u.side || o.id == id))
                .min_by_key(|h| h.distance(u.hex)),
        }
    }
    pub fn orders_winner(&self, deadline: bool) -> Option<Side> {
        let occupied = |side| self.alive(side).filter(|u| self.objective(u.hex)).count();
        let escorts = |k| self.alive(Heaven).find(|u| u.kind == k);
        let success = match self.setup.mission {
            Classic | Waves | Oracle => return None,
            Loyalty => {
                if escorts(Kind::Azazel).is_none() {
                    Some(Rebel)
                } else {
                    deadline.then_some(Heaven)
                }
            }
            LastStand => deadline.then_some(Heaven),
            Siege => (occupied(Heaven) > 0).then_some(Heaven),
            Crown => [Heaven, Rebel].into_iter().find(|s| occupied(*s) >= 2),
            Hunt => (!self.alive(Rebel).any(|u| u.kind == Kind::Lucifer)).then_some(Heaven),
            Escort => match escorts(Kind::Gabriel) {
                None => Some(Rebel),
                Some(u) => self.objective(u.hex).then_some(Heaven),
            },
            Seals => [Heaven, Rebel].into_iter().find(|s| occupied(*s) == 3),
            Rescue => {
                let live = || self.alive(Heaven).filter(|u| self.evacuate.contains(&u.id));
                if live().count() < 2 {
                    Some(Rebel)
                } else {
                    (live().filter(|u| self.objective(u.hex)).count() >= 2).then_some(Heaven)
                }
            }
            Gate => {
                if occupied(Rebel) > 0 {
                    Some(Rebel)
                } else {
                    deadline.then_some(Heaven)
                }
            }
            Flood => {
                if deadline && occupied(Heaven) > 0 {
                    Some(Heaven)
                } else {
                    None
                }
            }
        };
        success.or_else(|| deadline.then_some(Rebel))
    }
    pub fn resolve_orders(&mut self, deadline: bool) {
        if let Some(s) = self.orders_winner(deadline) {
            self.win(s, WinReason::Objective)
        }
    }
    pub fn new_round_orders(&mut self) {
        match self.setup.mission {
            Loyalty => {
                if let Some(id) = self
                    .units
                    .iter()
                    .find(|u| u.alive() && u.side == Heaven && u.kind == Kind::Azazel)
                    .map(|u| u.id)
                {
                    self.add_doubt(id)
                }
            }
            Flood => {
                let wet: Vec<_> = self.units.iter().filter(|u| u.alive() && self.flooded(u.hex)).cloned().collect();
                for u in wet {
                    let now = self.unit_mut(u.id).unwrap();
                    now.hp = now.hp.saturating_sub(if matches!(now.kind, Kind::Guard | Kind::Archer) { 1 } else { 2 });
                    if now.hp == 0 {
                        self.on_death(&u);
                    }
                }
            }
            Waves | LastStand if self.round.is_multiple_of(2) => {
                let spots: Vec<_> = self
                    .map
                    .keys()
                    .copied()
                    .filter(|h| h.to_offset().0 == self.cols - 1 && self.unit_at(*h).is_none())
                    .take((self.round / 4 + 1) as usize)
                    .collect();
                for h in spots {
                    self.add_unit(Kind::RedDemon, Rebel, h);
                }
            }
            _ => {}
        }
    }
    // Bir saldırı karşılığında direniş, yemin veya fısıltı.
    pub fn command(&mut self, id: u32, target: u32) -> bool {
        let (Some(u), Some(d)) = (self.unit(id), self.unit(target)) else {
            return false;
        };
        if self.winner.is_some() || u.side != self.active || u.attacked || d.side != Heaven || d.kind.stats().ability != Ability::Doubt {
            return false;
        }
        let tempt = u.kind == self.setup.rebel_leader();
        let distance = u.hex.distance(d.hex);
        if tempt {
            if !self.visible(u.side, d) || distance > 4 || self.used {
                return false;
            }
        } else if d.doubt == 0 || (id != target && (u.kind != Kind::Michael || distance > 2 || self.used)) {
            return false;
        }
        let amount = if id == target { 1 } else { 2 };
        if id != target {
            self.used = true;
        }
        let u = self.unit_mut(id).unwrap();
        u.attacked = true;
        u.moved = true;
        if tempt {
            self.whisper = Some(target);
        } else {
            let d = self.unit_mut(target).unwrap();
            d.doubt = d.doubt.saturating_sub(amount);
            let level = d.doubt;
            self.events.push(Event::Calmed { unit: target, level });
        }
        self.check_victory();
        true
    }
}

use super::battle::{Carry, Unit};
impl Battle {
    pub fn training(&self, u: &Unit, branch: u8) -> u8 {
        let school = self.setup.schools[u.kind.index()];
        if school != 0 {
            if branch != school {
                return 0;
            }
            return 1 + u8::from(Carry::has(self.setup.veterans, u.kind)) + u8::from(self.setup.renown[u.side.index()] >= 5);
        }
        let p = self.setup.path;
        if p != branch + 3 * u.side.index() as u8 {
            return 0;
        }
        let veteran = Carry::has(self.setup.veterans, u.kind);
        if self.setup.renown[u.side.index()] >= 5 && self.setup.is_leader(u.kind) {
            return 3;
        }
        if self.setup.is_leader(u.kind) { 1 + u8::from(veteran) } else { u8::from(veteran) }
    }
    pub fn flies(&self, u: &Unit) -> bool {
        self.setup.mission != Classic && matches!(u.kind, Kind::Seraph | Kind::EyeBeast)
    }
    pub fn panicked(&self, u: &Unit) -> bool {
        (self.setup.mission != Classic || self.setup.morale)
            && !u.kind.stats().hero
            && (u.hp <= 2
                || (self.setup.morale || matches!(self.setup.mission, Siege | Crown))
                    && self
                        .units
                        .iter()
                        .any(|o| o.side == u.side && o.kind.stats().hero && !o.alive() && o.hex.distance(u.hex) <= 2))
            && !self.alive(u.side).any(|o| o.kind.stats().hero && o.hex.distance(u.hex) <= 2)
    }
}
impl Battle {
    pub fn visible(&self, side: Side, u: &Unit) -> bool {
        !self.setup.fog || u.side == side || self.alive(side).any(|o| o.hex.distance(u.hex) <= if self.flies(o) { 6 } else { 4 })
    }
}
impl super::battle::Setup {
    pub fn second_age(&self) -> bool {
        self.chapter > 0 || self.mission == Flood
    }
    pub fn budget(&self, side: usize) -> i32 {
        let spent: i32 = self.draft[side * 4..side * 4 + 4]
            .iter()
            .zip([2, 2, 3, 4])
            .map(|(n, c)| *n as i32 * c)
            .sum();
        [10, 16, 22][self.size.index()] - spent
    }
}
impl Battle {
    pub fn next_chapter(&self) -> Option<super::battle::Setup> {
        let (winner, _) = self.winner?;
        let mut s = self.setup;
        (s.mission, s.front) = match s.chapter {
            1 => (Rescue, super::battle::Front::BloodLakes),
            2 => (Flood, super::battle::Front::Council),
            3 if winner == Heaven => (Crown, super::battle::Front::Garden),
            3 => (Siege, super::battle::Front::ShadowShore),
            4 if winner == Heaven => (Gate, super::battle::Front::Council),
            4 => (Rescue, super::battle::Front::BloodLakes),
            5 if winner == Heaven => (Siege, super::battle::Front::ShadowShore),
            5 => (Crown, super::battle::Front::Garden),
            _ => return None,
        };
        s.chapter += 1;
        s.seed = s.seed.wrapping_mul(31).wrapping_add(7) % 100000;
        s.carry.extra = [0; 2];
        s.carry.extra[winner.index()] = 2;
        s.renown[winner.index()] = s.renown[winner.index()].saturating_add(1);
        for u in self.units.iter().filter(|u| u.kind.stats().hero) {
            let i = u.kind.index();
            if u.side != u.kind.native_side() {
                s.carry.fallen |= 1 << i;
            }
            if u.alive() {
                s.veterans |= 1 << i;
            }
            s.carry.wounds[i] = u.kind.stats().hp.saturating_sub(u.hp).saturating_sub(2).min(3);
        }
        Some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{
        ai,
        battle::{Front, Setup},
        save,
    };
    fn sample(mission: Mission) -> Battle {
        Battle::new(Setup {
            mission,
            blood_moon: false,
            ..Default::default()
        })
    }
    #[test]
    fn whisper_waits_until_next_round() {
        let mut b = sample(Classic);
        let target = b.alive(Heaven).find(|u| u.kind == Kind::Azazel).unwrap().id;
        let caster = b.alive(Rebel).find(|u| u.kind == Kind::Lucifer).unwrap().id;
        b.unit_mut(target).unwrap().hex = Hex::from_offset(6, 1);
        b.unit_mut(caster).unwrap().hex = Hex::from_offset(8, 1);
        b.active = Rebel;
        assert!(b.command(caster, target));
        assert_eq!(b.unit(target).unwrap().doubt, 0);
        b.end_turn();
        assert_eq!(b.unit(target).unwrap().doubt, 1);
        assert!(b.whisper.is_none());
    }

    #[test]
    fn loyalty_resistance_and_betrayal() {
        let mut b = sample(Loyalty);
        let az = b.units.iter().find(|u| u.kind == Kind::Azazel).unwrap().id;
        assert!(b.command(az, az));
        assert_eq!(b.unit(az).unwrap().doubt, 1);
        assert!(!b.command(az, az));
        for _ in 0..3 {
            b.add_doubt(az);
        }
        b.check_victory();
        assert_eq!(b.winner, Some((Rebel, WinReason::Objective)));
    }
    #[test]
    fn all_missions_replay() {
        for mission in Mission::ALL {
            for front in Front::ALL {
                let setup = Setup {
                    mission,
                    front,
                    fog: true,
                    ..Default::default()
                };
                let mut b = Battle::new(setup);
                let mut acts = vec![];
                while b.winner.is_none() && b.round <= 21 && acts.len() < 1500 {
                    let a = ai::next_action(&b);
                    assert!(save::apply(&mut b, a), "{mission:?} {front:?} {a:?}");
                    acts.push(a);
                }
                assert!(mission == Waves || b.winner.is_some(), "{mission:?} {front:?}");
                let data = save::SaveData {
                    base: setup,
                    battle: Some((b.setup, acts)),
                    campaign: None,
                    mode: 3,
                };
                let loaded = save::SaveData::from_text(&data.to_text()).unwrap();
                assert_eq!(loaded, data);
                let (s, acts) = loaded.battle.unwrap();
                let r = save::replay(s, &acts).unwrap();
                assert_eq!(b.winner, r.winner);
                assert_eq!(b.history, r.history);
                assert_eq!(b.round, r.round);
            }
        }
    }
    #[test]
    fn gates_and_seals() {
        let mut b = sample(Gate);
        b.units.iter_mut().find(|u| u.side == Rebel).unwrap().hex = Hex::from_offset(0, 0);
        assert_eq!(b.orders_winner(false), Some(Rebel));
        let mut b = sample(Seals);
        for (u, y) in b.units.iter_mut().filter(|u| u.side == Heaven).zip([1, 4, 7]) {
            u.hex = Hex::from_offset(6, y);
        }
        assert_eq!(b.orders_winner(false), Some(Heaven));
    }
    #[test]
    fn flood_and_reinforcement() {
        let mut b = sample(Flood);
        b.end_turn();
        b.end_turn();
        assert!(b.flooded(Hex::from_offset(0, 3)));
        assert!(!b.flooded(Hex::from_offset(6, 4)));
        let mut b = sample(Waves);
        let n = b.units.len();
        b.end_turn();
        b.end_turn();
        assert!(b.units.len() > n);
    }
    #[test]
    fn third_age_branches_and_ends() {
        for winner in [Heaven, Rebel] {
            let mut b = Battle::new(Setup {
                chapter: 3,
                mission: Flood,
                ..Default::default()
            });
            for chapter in 4..=6 {
                b.winner = Some((winner, WinReason::Objective));
                let s = b.next_chapter().unwrap();
                assert_eq!(s.chapter, chapter);
                assert_eq!(save::parse_setup(&save::setup_text(&s)), Some(s));
                if chapter == 4 {
                    assert_eq!(s.mission, if winner == Heaven { Crown } else { Siege });
                }
                b = Battle::new(s);
            }
            b.winner = Some((winner, WinReason::Objective));
            assert!(b.next_chapter().is_none());
        }
    }
    #[test]
    fn third_age_armies_complete_both_routes() {
        for mission in [Siege, Crown] {
            let mut setup = Setup {
                chapter: 4,
                mission,
                ..Default::default()
            };
            for chapter in 4..=6 {
                let mut b = Battle::new(setup);
                let mut actions = vec![];
                while b.winner.is_none() && actions.len() < 1500 {
                    let a = ai::next_action(&b);
                    assert!(save::apply(&mut b, a));
                    actions.push(a);
                }
                assert!(b.winner.is_some());
                assert_eq!(save::replay(setup, &actions).unwrap().winner, b.winner);
                if chapter < 6 {
                    setup = b.next_chapter().unwrap();
                }
            }
        }
    }
    #[test]
    fn siege_and_crown_objectives() {
        let mut b = sample(Siege);
        b.units.clear();
        b.add_unit(Kind::Guard, Heaven, Hex::from_offset(10, 4));
        assert_eq!(b.orders_winner(false), Some(Heaven));
        let mut b = sample(Crown);
        b.units.clear();
        b.add_unit(Kind::Guard, Heaven, Hex::from_offset(4, 2));
        assert_eq!(b.orders_winner(false), None);
        b.add_unit(Kind::Guard, Heaven, Hex::from_offset(8, 2));
        assert_eq!(b.orders_winner(false), Some(Heaven));
    }
    #[test]
    fn age_rosters_and_legacy_replays() {
        use Kind::*;
        for (chapter, mission, leader, angel, ally) in [(1, Gate, Semyaza, Raphael, Satan), (3, Flood, Semyaza, Raphael, Satan), (4, Crown, Baal, Uriel, Mammon)] {
            let mut s = Setup { chapter, mission, ..Default::default() };
            s.carry.fallen = (1 << Semyaza.index()) | (1 << Azazel.index());
            let b = Battle::new(s);
            assert!(b.alive(Heaven).any(|u| u.kind == angel));
            assert!(b.alive(Rebel).any(|u| u.kind == ally));
            assert_eq!(b.alive(Rebel).filter(|u| s.is_leader(u.kind)).map(|u| u.kind).collect::<Vec<_>>(), [leader]);
            assert_eq!(b.alive(Rebel).any(|u| u.kind == Azazel), chapter < 4);
            assert!(!b.units.iter().any(|u| u.kind == Lucifer || (chapter >= 4 && u.kind == Semyaza)));
            let text = save::setup_text(&s);
            assert_eq!(save::parse_setup(&text), Some(s));
            let old = save::parse_setup(&text.replace(" 998", "")).unwrap();
            assert!(Battle::new(old).alive(Rebel).any(|u| u.kind == Lucifer));
        }
    }
    #[test]
    fn chapters_carry_defections_and_support() {
        let mut b = Battle::new(Setup {
            chapter: 1,
            mission: Gate,
            ..Default::default()
        });
        b.units.iter_mut().find(|u| u.kind == Kind::Azazel).unwrap().side = Rebel;
        b.winner = Some((Rebel, WinReason::Objective));
        let s = b.next_chapter().unwrap();
        assert_eq!(s.mission, Rescue);
        assert_eq!(s.carry.extra, [0, 2]);
        assert!(Carry::has(s.carry.fallen, Kind::Azazel));
        let mut second = Battle::new(s);
        second.winner = Some((Heaven, WinReason::Objective));
        let third = second.next_chapter().unwrap();
        assert_eq!(third.mission, Flood);
        assert_eq!(save::parse_setup(&save::setup_text(&third)), Some(third));
        assert_eq!(third.renown, [1, 1]);
        assert_eq!(Battle::new(third).next_chapter(), None);
    }
    #[test]
    fn chapter_pair_and_equipment_progress() {
        let mut s = super::super::battle::Setup {
            path: 2,
            renown: [5, 0],
            ..Default::default()
        };
        s.carry.wounds[Kind::Michael.index()] = 1;
        s.gear[Kind::Michael.index()] = 3;
        s.schools[Kind::Gabriel.index()] = 1;
        assert_eq!(save::parse_setup(&save::setup_text(&s)), Some(s));
        let b = Battle::new(s);
        let leader = b.alive(Heaven).find(|u| u.kind == Kind::Michael).unwrap();
        assert_eq!(b.training(leader, 2), 3);
        assert!(b.move_points(leader) > leader.kind.stats().mov);
        assert_eq!(b.training(leader, 1), 0);
    }

    #[test]
    fn legacy_and_custom_setup() {
        let mut s = Setup::default();
        let text = save::setup_text(&s);
        let old = text.split_whitespace().take(14 + Kind::COUNT).collect::<Vec<_>>().join(" ");
        assert_eq!(save::parse_setup(&old), Some(s));
        s.tiles[116] = 5;
        s.draft[0] = 4;
        assert_eq!(save::parse_setup(&save::setup_text(&s)), Some(s));
        s.draft[0] = 99;
        assert!(save::parse_setup(&save::setup_text(&s)).is_none());
    }
}
