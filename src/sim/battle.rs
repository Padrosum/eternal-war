//! Bir cephenin taktik savaşı: harita, birlikler, hareket, d6 zar havuzu ile
//! çarpışma, tur başı etkileri, Kızıl Ay, şüphe ve zafer.
//!
//! Zar kuralı: saldıran `atk + değiştiriciler` kadar d6 atar, 4+ isabet
//! (Azrail 3+). Savunan `def + arazi` kadar atar, her 5+ bir isabeti keser.
//! Yakın dövüşte sağ kalan savunan `atk − 1` zarla karşılık verir.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

use super::hex::Hex;
use super::rng::Pcg32;
use super::units::{Ability, Kind, Side, Terrain};

pub const HIT_ON: u8 = 4;
pub const REAPER_HIT_ON: u8 = 3;
pub const BLOCK_ON: u8 = 5;
pub const MAX_DICE: u8 = 10;
/// İsyan tahtı arka arkaya bu kadar kendi turu başında tutarsa kazanır.
pub const HOLD_TO_WIN: u8 = 3;

/// Şüphe bu değere ulaşınca Azazel/Semyaza taraf değiştirir.
pub const DOUBT_LIMIT: u8 = 4;

#[derive(Clone, Debug)]
pub struct Unit {
    pub id: u32,
    pub kind: Kind,
    pub side: Side,
    pub hex: Hex,
    pub hp: u8,
    pub moved: bool,
    pub attacked: bool,
    pub doubt: u8,
}

impl Unit {
    pub fn alive(&self) -> bool {
        self.hp > 0
    }

    pub fn done(&self) -> bool {
        self.attacked
    }
}

/// Zarlara eklenen ya da çıkarılan şey; arayüz okunur bir liste gösterir.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mod {
    Tactic(i8),
    Veteran,
    Fort,
    Shield,
    Banner(Kind),
    Flank(u8),
    Terrain(Terrain, i8),
    BloodMoon,
    Adjacent,
    /// Asmodeus'un öfkesi (+2).
    Wrath,
    /// Astaroth'un kehaneti: savunana −1.
    Prophecy,
}

#[derive(Clone, Debug, Default)]
pub struct Roll {
    pub dice: Vec<u8>,
    pub need: u8,
    pub mods: Vec<Mod>,
}

impl Roll {
    pub fn successes(&self) -> u8 {
        self.dice.iter().filter(|d| **d >= self.need).count() as u8
    }
}

#[derive(Clone, Debug)]
pub struct Exchange {
    pub attack: Roll,
    pub defense: Roll,
    pub damage: u8,
    pub killed: bool,
}

#[derive(Clone, Debug)]
pub struct Combat {
    pub attacker: u32,
    pub defender: u32,
    pub ranged: bool,
    pub strike: Exchange,
    pub counter: Option<Exchange>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    TurnStart {
        side: Side,
        round: u32,
    },
    BloodMoon,
    Healed {
        unit: u32,
        amount: u8,
    },
    Doubt {
        unit: u32,
        level: u8,
    },
    Calmed {
        unit: u32,
        level: u8,
    },
    Defected {
        unit: u32,
    },
    Died {
        unit: u32,
    },
    /// Beelzebub'un sinek bulutu: tur başı yarası.
    Plague {
        unit: u32,
        amount: u8,
    },
    /// Satan'ın fısıltısı: şüphe büyüdü.
    Tempted {
        unit: u32,
    },
    Holding {
        side: Side,
        turns: u8,
    },
    Victory {
        side: Side,
        reason: WinReason,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WinReason {
    Annihilation,
    LeaderFell,
    Throne,
    TimeUp,
    Objective,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front {
    /// Göksel Meclis: Taht önü, ortada taht.
    Council,
    /// Bahçe Sınırı: Adem ile Havva'nın bahçesinin üstündeki gökler.
    Garden,
    /// Kan Gölleri: kızıl yağmurun ilk düştüğü yer.
    BloodLakes,
    /// Gölge Kıyısı: Lucifer'ın sürüleceği karanlık.
    ShadowShore,
}

impl Front {
    pub const ALL: [Front; 4] = [Front::Council, Front::Garden, Front::BloodLakes, Front::ShadowShore];

    pub fn index(self) -> usize {
        Front::ALL.iter().position(|f| *f == self).unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmySize {
    Small,
    Medium,
    Large,
}

impl ArmySize {
    pub const ALL: [ArmySize; 3] = [ArmySize::Small, ArmySize::Medium, ArmySize::Large];

    pub fn index(self) -> usize {
        ArmySize::ALL.iter().position(|s| *s == self).unwrap_or(1)
    }
}

impl WinReason {
    pub const ALL: [WinReason; 5] = [
        WinReason::Annihilation,
        WinReason::LeaderFell,
        WinReason::Throne,
        WinReason::TimeUp,
        WinReason::Objective,
    ];

    pub fn index(self) -> usize {
        WinReason::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }
}

/// Seferde bir cepheden ötekine taşınanlar (tek savaşta hepsi boş).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Carry {
    /// Tarafa göre ek düz birlik (önceki cephenin zaferi).
    pub extra: [u8; 2],
    /// İsyana geçmiş melek komutanlar (`Kind::index` bit maskesi); artık
    /// Lucifer'in safında başlarlar.
    pub fallen: u32,
    /// Önceki cephede düşen, bu cepheye yetişemeyen komutanlar.
    pub absent: u32,
    /// Komutan başına can kaybı (yaralar).
    pub wounds: [u8; Kind::COUNT],
}

impl Carry {
    pub fn has(mask: u32, k: Kind) -> bool {
        mask & (1 << k.index()) != 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    pub morale: bool,
    pub mission: super::orders::Mission,
    pub path: u8,
    /// Her komutana ayrı yol ve tek teçhizat yuvası.
    pub schools: [u8; Kind::COUNT],
    pub gear: [u8; Kind::COUNT],
    pub chapter: u8,
    pub legacy_roster: bool,
    pub renown: [u8; 2],
    pub rivals: [u32; 2],
    pub draft: [u8; 8],
    pub tiles: [u8; 117],
    pub fog: bool,
    pub level: u8,
    pub region: u8,
    pub veterans: u32,
    pub front: Front,
    pub size: ArmySize,
    pub seed: u64,
    pub blood_moon: bool,
    pub leader_rule: bool,
    pub max_rounds: u32,
    pub carry: Carry,
    /// Savaşa katılan cehennem efendileri (`Kind::LORDS` bit maskesi);
    /// 0 ise tohumdan iki efendi seçilir.
    pub lords: u8,
}

impl Default for Setup {
    fn default() -> Self {
        Setup {
            mission: Default::default(),
            path: 0,
            schools: [0; Kind::COUNT],
            gear: [0; Kind::COUNT],
            chapter: 0,
            legacy_roster: false,
            renown: [0; 2],
            rivals: [0; 2],
            draft: [0; 8],
            tiles: [0; 117],
            fog: false,
            level: 1,
            region: 0,
            morale: false,
            veterans: 0,
            front: Front::Council,
            size: ArmySize::Medium,
            seed: 1,
            blood_moon: true,
            leader_rule: true,
            max_rounds: 20,
            carry: Carry::default(),
            lords: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Battle {
    pub blessed_round: u32,
    pub whisper: Option<u32>,
    pub evacuate: Vec<u32>,
    pub history: Vec<String>,
    pub used: bool,
    pub shield: Option<u32>,
    pub sleep: Option<u32>,
    pub fear: Option<u32>,
    pub setup: Setup,
    pub map: BTreeMap<Hex, Terrain>,
    pub units: Vec<Unit>,
    pub round: u32,
    pub active: Side,
    pub rng: Pcg32,
    pub blood_moon: bool,
    pub moon_last_round: bool,
    pub hold: [u8; 2],
    pub winner: Option<(Side, WinReason)>,
    pub events: Vec<Event>,
    pub cols: i32,
    pub rows: i32,
}

impl Battle {
    pub fn new(setup: Setup) -> Battle {
        let mut rng = Pcg32::new(setup.seed);
        let (cols, rows, map) = super::front::generate(setup.front, &mut rng);
        let mut b = Battle {
            blessed_round: 0,
            whisper: None,
            evacuate: vec![],
            history: vec![],
            used: false,
            shield: None,
            sleep: None,
            fear: None,
            setup,
            map,
            units: Vec::new(),
            round: 1,
            active: Side::Heaven,
            rng,
            blood_moon: false,
            moon_last_round: false,
            hold: [0, 0],
            winner: None,
            events: Vec::new(),
            cols,
            rows,
        };
        for (i, t) in setup.tiles.into_iter().enumerate() {
            if t > 0 {
                b.map
                    .insert(Hex::from_offset(i as i32 % cols, i as i32 / cols), Terrain::ALL[t as usize - 1]);
            }
        }
        super::front::deploy(&mut b);
        b.prepare_orders();
        b.events.push(Event::TurnStart {
            side: Side::Heaven,
            round: 1,
        });
        b
    }

    pub fn unit(&self, id: u32) -> Option<&Unit> {
        self.units.iter().find(|u| u.id == id && u.alive())
    }

    pub(super) fn unit_mut(&mut self, id: u32) -> Option<&mut Unit> {
        self.units.iter_mut().find(|u| u.id == id && u.alive())
    }

    pub fn unit_at(&self, h: Hex) -> Option<&Unit> {
        self.units.iter().find(|u| u.alive() && u.hex == h)
    }

    pub fn alive(&self, side: Side) -> impl Iterator<Item = &Unit> {
        self.units.iter().filter(move |u| u.alive() && u.side == side)
    }

    pub fn throne(&self) -> Option<Hex> {
        self.map.iter().find(|(_, t)| **t == Terrain::Throne).map(|(h, _)| *h)
    }

    pub fn add_unit(&mut self, kind: Kind, side: Side, hex: Hex) -> u32 {
        let id = self.units.len() as u32 + 1;
        self.units.push(Unit {
            id,
            kind,
            side,
            hex,
            hp: kind.stats().hp,
            moved: false,
            attacked: false,
            doubt: 0,
        });
        id
    }

    // ------------------------------------------------------------ hareket

    /// Bu tur için hareket puanı (Cebrail'in borusu dahil).
    pub fn move_points(&self, u: &Unit) -> u8 {
        let prosthesis = self.setup.gear[u.kind.index()] == 3 && self.setup.carry.wounds[u.kind.index()] > 0;
        let base = u.kind.stats().mov + self.training(u, 3) + 2 * u8::from(prosthesis);
        let herald = self
            .alive(u.side)
            .any(|o| o.id != u.id && o.kind.stats().ability == Ability::Herald && o.hex.distance(u.hex) <= 2);
        let sloth = self
            .alive(u.side.other())
            .any(|o| o.kind.stats().ability == Ability::Sloth && o.hex.distance(u.hex) <= 1);
        (base + herald as u8).saturating_sub(sloth as u8).max(1)
    }

    fn enemy_adjacent(&self, side: Side, h: Hex) -> bool {
        h.neighbors().iter().any(|n| self.unit_at(*n).is_some_and(|o| o.side != side))
    }

    /// Ulaşılabilir karolar ve (maliyet, önceki karo). Düşmandan geçilmez;
    /// dosttan geçilir ama üstünde durulmaz; düşmana bitişik karoya giren
    /// durur (kontrol bölgesi).
    pub fn reachable(&self, id: u32) -> BTreeMap<Hex, (u8, Hex)> {
        let start = self.unit(id).map(|u| u.hex);
        self.search(id)
            .into_iter()
            .filter(|(h, _)| Some(*h) != start && self.unit_at(*h).is_none())
            .collect()
    }

    /// Bütün arama ağacı: dostların durduğu ara karolar dahil (yol kurmak için).
    fn search(&self, id: u32) -> BTreeMap<Hex, (u8, Hex)> {
        let Some(u) = self.unit(id) else { return BTreeMap::new() };
        if u.moved || u.attacked {
            return BTreeMap::new();
        }
        let mp = self.move_points(u);
        let mut best: BTreeMap<Hex, (u8, Hex)> = BTreeMap::new();
        best.insert(u.hex, (0, u.hex));
        let mut heap = BinaryHeap::new();
        heap.push(Reverse((0u8, u.hex)));
        while let Some(Reverse((cost, h))) = heap.pop() {
            if best.get(&h).is_some_and(|(c, _)| *c < cost) {
                continue;
            }
            // başlangıçtan başka bir yerde düşmana bitişiksek burada dururuz
            if !self.flies(u) && h != u.hex && self.enemy_adjacent(u.side, h) {
                continue;
            }
            for n in h.neighbors() {
                let Some(t) = self.map.get(&n) else { continue };
                if !self.flies(u) && self.unit_at(n).is_some_and(|o| o.side != u.side) {
                    continue;
                }
                let c = cost + if self.flies(u) { 1 } else { t.move_cost() };
                if c > mp {
                    continue;
                }
                if best.get(&n).is_none_or(|(old, _)| c < *old) {
                    best.insert(n, (c, h));
                    heap.push(Reverse((c, n)));
                }
            }
        }
        best
    }

    pub fn path_to(&self, id: u32, dest: Hex) -> Option<Vec<Hex>> {
        if !self.reachable(id).contains_key(&dest) {
            return None;
        }
        let reach = self.search(id);
        let start = self.unit(id)?.hex;
        let mut path = vec![dest];
        let mut at = dest;
        while at != start {
            at = reach.get(&at).map(|(_, p)| *p)?;
            path.push(at);
        }
        path.reverse();
        Some(path)
    }

    pub fn move_unit(&mut self, id: u32, dest: Hex) -> Option<Vec<Hex>> {
        if self.winner.is_some() || self.unit(id)?.side != self.active {
            return None;
        }
        let path = self.path_to(id, dest)?;
        let u = self.unit_mut(id)?;
        u.hex = dest;
        u.moved = true;
        self.resolve_orders(false);
        Some(path)
    }

    // ------------------------------------------------------------ saldırı

    pub fn can_attack(&self, id: u32, target: u32) -> bool {
        let (Some(a), Some(d)) = (self.unit(id), self.unit(target)) else {
            return false;
        };
        self.visible(a.side, d) && !a.attacked && a.side == self.active && a.side != d.side && self.in_range(a, a.hex, d.hex)
    }

    pub fn deploying(&self) -> bool {
        self.round == 1 && self.winner.is_none() && !self.used && self.alive(self.active).all(|u| !u.moved && !u.attacked)
    }
    pub fn deploy(&mut self, id: u32, to: Hex) -> bool {
        let Some(u) = self.unit(id) else { return false };
        let home = |h: Hex| {
            if self.active == Side::Heaven {
                h.to_offset().0 < 3
            } else {
                h.to_offset().0 >= self.cols - 3
            }
        };
        if !self.deploying() || u.side != self.active || !self.map.contains_key(&to) || !home(u.hex) || !home(to) || self.unit_at(to).is_some() {
            return false;
        }
        self.unit_mut(id).unwrap().hex = to;
        true
    }
    pub fn in_range(&self, u: &Unit, at: Hex, to: Hex) -> bool {
        let n = at.distance(to);
        if n > u.kind.stats().range as i32 || (self.setup.front == Front::ShadowShore && n > 2) {
            return false;
        }
        if self.setup.front != Front::Council || n <= 1 {
            return true;
        }
        let (x, z) = at.world();
        let (a, b) = to.world();
        (1..n).all(|i| {
            let t = i as f32 / n as f32;
            self.map.get(&Hex::from_world(x + (a - x) * t, z + (b - z) * t)) != Some(&Terrain::Pillars)
        })
    }
    pub fn skill(k: Kind) -> Option<&'static str> {
        Some(match k {
            Kind::Uriel => "Ateş · çevreye 2 yara",
            Kind::Raphael => "Şifa · dosta +2 can",
            Kind::Sentinel | Kind::Michael => "Kalkan · dosta +2 savunma",
            Kind::Gabriel => "Işınlan · 4 karo",
            Kind::Lucifer => "Korku · hareketi kes",
            Kind::Mammon => "Rüşvet · yaralı eri al",
            Kind::Baal => "Kurban · 1 can ver, 2 al",
            Kind::Asmodeus => "Gazap · 3 yara",
            Kind::Beelzebub => "Salgın · 2 yara",
            Kind::Satan => "Ayart · +1 şüphe",
            Kind::Astaroth => "Kehanet · kalkan kır",
            Kind::Belphegor => "Uyku · tur atlat",
            _ => return None,
        })
    }
    pub fn valid_skill(&self, id: u32, to: Hex) -> bool {
        let Some(u) = self.unit(id) else { return false };
        if self.used || self.winner.is_some() || u.attacked || u.side != self.active || !self.map.contains_key(&to) {
            return false;
        }
        let n = u.hex.distance(to);
        if u.kind == Kind::Gabriel {
            return !u.moved && n <= 4 && self.unit_at(to).is_none();
        }
        let Some(d) = self.unit_at(to) else { return false };
        if !self.visible(u.side, d) {
            return false;
        }
        let ally = d.side == u.side;
        n <= 2
            && match u.kind {
                Kind::Uriel => !ally && n == 1,
                Kind::Raphael => ally && d.hp < d.kind.stats().hp,
                Kind::Sentinel | Kind::Michael => ally,
                Kind::Lucifer => !ally,
                Kind::Mammon => !ally && !d.kind.stats().hero && d.hp <= 2,
                Kind::Baal => ally && d.id != id && d.hp > 1 && u.hp < u.kind.stats().hp,
                Kind::Asmodeus => !ally && n == 1 && u.hp <= u.kind.stats().hp / 2,
                Kind::Beelzebub => !ally && d.hp > 1,
                Kind::Satan => !ally && d.kind.stats().ability == Ability::Doubt,
                Kind::Astaroth => !ally && self.shield == Some(d.id),
                Kind::Belphegor => !ally && !self.setup.is_leader(d.kind),
                _ => false,
            }
    }
    pub fn cast(&mut self, id: u32, to: Hex) -> bool {
        if !self.valid_skill(id, to) {
            return false;
        }
        let u = self.unit_mut(id).unwrap();
        u.moved = true;
        u.attacked = true;
        let (k, h, side) = (u.kind, u.hex, u.side);
        self.used = true;
        if k == Kind::Gabriel {
            self.unit_mut(id).unwrap().hex = to;
            return true;
        }
        let target = self.unit_at(to).unwrap().id;
        match k {
            Kind::Uriel => {
                let victims: Vec<_> = self.alive(side.other()).filter(|d| h.distance(d.hex) == 1).cloned().collect();
                for d in victims {
                    let v = self.unit_mut(d.id).unwrap();
                    v.hp = v.hp.saturating_sub(2);
                    if v.hp == 0 {
                        self.events.push(Event::Died { unit: d.id });
                        self.fall(k, &d);
                    }
                }
            }
            Kind::Raphael => self.restore(target, 2),
            Kind::Sentinel | Kind::Michael => self.shield = Some(target),
            Kind::Lucifer => self.fear = Some(target),
            Kind::Mammon => {
                let d = self.unit_mut(target).unwrap();
                d.side = side;
                d.attacked = true;
                d.moved = true;
                let kind = d.kind;
                self.history.push(format!("{} {} 99", self.round, kind.index()));
                self.events.push(Event::Defected { unit: target });
            }
            Kind::Baal => {
                self.unit_mut(target).unwrap().hp -= 1;
                self.restore(id, 2);
            }
            Kind::Asmodeus => {
                let d = self.unit(target).unwrap().clone();
                self.unit_mut(target).unwrap().hp = d.hp.saturating_sub(3);
                if d.hp <= 3 {
                    self.events.push(Event::Died { unit: target });
                    self.fall(k, &d);
                }
            }
            Kind::Beelzebub => {
                let d = self.unit_mut(target).unwrap();
                let amount = 2.min(d.hp - 1);
                d.hp -= amount;
                self.events.push(Event::Plague { unit: target, amount });
            }
            Kind::Satan => self.add_doubt(target),
            Kind::Astaroth => self.shield = None,
            Kind::Belphegor => self.sleep = Some(target),
            _ => unreachable!(),
        }
        self.check_victory();
        true
    }
    pub fn targets(&self, id: u32) -> Vec<u32> {
        self.units
            .iter()
            .filter(|d| d.alive() && self.can_attack(id, d.id))
            .map(|d| d.id)
            .collect()
    }

    /// Saldırı zarı sayısı ve değiştiriciler (zar atmadan; yapay zekâ da kullanır).
    pub fn attack_dice(&self, a: &Unit, d: &Unit, from: Hex, counter: bool) -> (u8, Vec<Mod>) {
        let s = a.kind.stats();
        let mut n = if counter { s.atk.saturating_sub(1).max(1) as i8 } else { s.atk as i8 };
        let mut mods = Vec::new();
        let mut extra = self.training(a, 2) as i8;
        if self.setup.chapter >= 4 && a.kind == Kind::Imp && from.to_offset().0 < self.cols / 2 {
            extra += 1;
        }
        extra += match self.setup.gear[a.kind.index()] {
            1 => 1,
            2 => 2,
            _ => 0,
        };
        if self.setup.rivals[a.side.index()] & (1 << d.kind.index()) != 0 && a.kind.stats().hero {
            extra += 1;
        }
        if self.setup.renown[a.side.index()] >= 3 && self.setup.is_leader(a.kind) {
            extra += 1;
        }
        if self.setup.second_age() {
            if a.kind == Kind::RedDemon {
                extra += 2;
            }
            if matches!(a.kind, Kind::Azazel | Kind::Semyaza) && self.flooded(d.hex) {
                extra += 2;
            }
        }
        if self.setup.path != 0 && a.side == Side::Heaven && Carry::has(self.setup.carry.fallen, d.kind) {
            extra += 1;
        }
        if self.setup.mission != Default::default() {
            let back = if a.side == Side::Heaven {
                from.to_offset().0 > d.hex.to_offset().0
            } else {
                from.to_offset().0 < d.hex.to_offset().0
            };
            extra += i8::from(!counter && back && from.distance(d.hex) == 1);
            extra += i8::from(self.map.get(&from) == Some(&Terrain::Marble) && self.map.get(&d.hex) != Some(&Terrain::Marble));
            extra += i8::from(self.flies(a) && !self.flies(d));
        }
        extra -= i8::from(self.panicked(a));
        if self.setup.mission == super::orders::Mission::Siege
            && self.map.get(&d.hex) == Some(&Terrain::Pillars)
            && from.distance(d.hex) == 1
        {
            extra += 2;
        }
        if extra != 0 {
            n += extra;
            mods.push(Mod::Tactic(extra));
        }
        if Carry::has(self.setup.veterans, a.kind) {
            n += 1;
            mods.push(Mod::Veteran);
        }
        if !counter {
            // komutan sancağı: bitişik dost Michael/Lucifer
            if let Some(b) = self
                .alive(a.side)
                .find(|o| o.id != a.id && o.kind.stats().ability == Ability::Banner && o.hex.distance(from) == 1)
            {
                n += 1;
                mods.push(Mod::Banner(b.kind));
            }
            // kuşatma: savunana bitişik diğer dostlar (en çok +2)
            let flank = d
                .hex
                .neighbors()
                .iter()
                .filter(|h| **h != from && self.unit_at(**h).is_some_and(|o| o.side == a.side && o.id != a.id))
                .count()
                .min(2) as u8;
            if flank > 0 {
                n += flank as i8;
                mods.push(Mod::Flank(flank));
            }
            if s.range > 1 && from.distance(d.hex) == 1 {
                n -= 1;
                mods.push(Mod::Adjacent);
            }
        }
        if s.ability == Ability::Wrath && a.hp * 2 <= s.hp {
            n += 2;
            mods.push(Mod::Wrath);
        }
        if let Some(t) = self.map.get(&from) {
            let k = t.atk_bonus(a.side);
            if k != 0 {
                n += k;
                mods.push(Mod::Terrain(*t, k));
            }
        }
        if self.blood_moon && a.side == Side::Rebel {
            n += 1;
            mods.push(Mod::BloodMoon);
        }
        (n.clamp(1, MAX_DICE as i8) as u8, mods)
    }

    pub fn defense_dice(&self, d: &Unit) -> (u8, Vec<Mod>) {
        self.defense_vs(None, d)
    }

    /// Savunma zarı; saldıran biliniyorsa onun yeteneği de (Astaroth).
    pub fn defense_vs(&self, attacker: Option<Kind>, d: &Unit) -> (u8, Vec<Mod>) {
        let mut n = d.kind.stats().def as i8;
        let mut mods = Vec::new();
        let guard_pair = self.setup.path != 0
            && d.kind.stats().hero
            && Carry::has(self.setup.veterans, d.kind)
            && self
                .alive(d.side)
                .any(|o| o.id != d.id && o.hex.distance(d.hex) == 1 && Carry::has(self.setup.veterans, o.kind));
        let formation = self.setup.chapter >= 4
            && matches!(d.kind, Kind::Guard | Kind::Archer)
            && self.alive(d.side).any(|u| u.kind == Kind::Guard && u.hex.distance(d.hex) == 1);
        let trained =
            self.training(d, 1) as i8 + i8::from(guard_pair) + i8::from(formation) - i8::from(self.setup.gear[d.kind.index()] == 2);
        if trained != 0 {
            n += trained;
            mods.push(Mod::Tactic(trained));
        }
        if self.setup.region == 2 + d.side.index() as u8 {
            n += 1;
            mods.push(Mod::Fort);
        }
        if self.shield == Some(d.id) {
            n += 2;
            mods.push(Mod::Shield);
        }
        if attacker.is_some_and(|k| k.stats().ability == Ability::Prophecy) {
            n -= 1;
            mods.push(Mod::Prophecy);
        }
        if let Some(t) = self.map.get(&d.hex) {
            let k = t.def_bonus();
            if k != 0 {
                n += k;
                mods.push(Mod::Terrain(*t, k));
            }
        }
        (n.clamp(0, MAX_DICE as i8) as u8, mods)
    }

    fn hit_need(k: Kind) -> u8 {
        if k.stats().ability == Ability::Reaper { REAPER_HIT_ON } else { HIT_ON }
    }

    /// Beklenen hasar (zar atmadan).
    pub fn expected_damage(&self, a: &Unit, d: &Unit, from: Hex) -> f32 {
        self.forecast(a, d, from, false).0
    }

    /// Beklenen can kaybı ve öldürme olasılığı. Rastgele sayı akışını tüketmez.
    pub fn forecast(&self, a: &Unit, d: &Unit, from: Hex, counter: bool) -> (f32, f32) {
        let (n, _) = self.attack_dice(a, d, from, counter);
        let p = (7 - Self::hit_need(a.kind)) as f32 / 6.0;
        let (m, _) = self.defense_vs(Some(a.kind), d);
        fn dist(n: u8, p: f32) -> Vec<f32> {
            let mut v = vec![1.0];
            for _ in 0..n {
                v.push(0.);
                for i in (1..v.len()).rev() {
                    v[i] = v[i] * (1. - p) + v[i - 1] * p;
                }
                v[0] *= 1. - p;
            }
            v
        }
        let blocks = dist(m, (7 - BLOCK_ON) as f32 / 6.);
        let mut mean = 0.;
        let mut lethal = 0.;
        for (hits, x) in dist(n, p).iter().enumerate() {
            for (blocked, y) in blocks.iter().enumerate() {
                let damage = hits.saturating_sub(blocked).min(d.hp as usize);
                mean += x * y * damage as f32;
                if damage == d.hp as usize {
                    lethal += x * y;
                }
            }
        }
        (mean, lethal.clamp(0., 1.))
    }

    fn exchange(&mut self, a_id: u32, d_id: u32, counter: bool) -> Exchange {
        let a = self.unit(a_id).cloned().expect("saldıran yok");
        let d = self.unit(d_id).cloned().expect("savunan yok");
        let (n, mods) = self.attack_dice(&a, &d, a.hex, counter);
        let attack = Roll {
            dice: (0..n).map(|_| self.rng.d6()).collect(),
            need: Self::hit_need(a.kind),
            mods,
        };
        let (m, dmods) = self.defense_vs(Some(a.kind), &d);
        let defense = Roll {
            dice: (0..m).map(|_| self.rng.d6()).collect(),
            need: BLOCK_ON,
            mods: dmods,
        };
        let damage = attack.successes().saturating_sub(defense.successes());
        if damage > 0 && self.setup.mission != Default::default() && self.map.get(&d.hex) == Some(&Terrain::Pillars) {
            self.map.insert(d.hex, Terrain::Cloud);
        }
        let target = self.unit_mut(d_id).expect("savunan yok");
        target.hp = target.hp.saturating_sub(damage);
        let killed = target.hp == 0;
        if killed {
            self.events.push(Event::Died { unit: d_id });
            self.fall(a.kind, &d);
            // Mammon'un açgözlülüğü: öldürdüğünden can alır
            if a.kind.stats().ability == Ability::Greed {
                self.restore(a_id, 2);
            }
        }
        Exchange {
            attack,
            defense,
            damage,
            killed,
        }
    }

    pub fn attack(&mut self, id: u32, target: u32) -> Option<Combat> {
        if self.winner.is_some() || !self.can_attack(id, target) {
            return None;
        }
        let a = self.unit(id)?.clone();
        let d = self.unit(target)?.clone();
        let ranged = a.hex.distance(d.hex) > 1;
        {
            let u = self.unit_mut(id)?;
            u.attacked = true;
            u.moved = true;
        }
        let strike = self.exchange(id, target, false);
        let counter = if !strike.killed && !ranged {
            Some(self.exchange(target, id, true))
        } else {
            None
        };
        self.check_victory();
        Some(Combat {
            attacker: id,
            defender: target,
            ranged,
            strike,
            counter,
        })
    }

    pub fn bless(&mut self, id: u32) -> bool {
        if self.setup.mission != super::orders::Mission::Oracle
            || self.winner.is_some()
            || self.blessed_round == self.round
            || self.unit(id).is_none()
        {
            return false;
        }
        self.blessed_round = self.round;
        self.restore(id, 2);
        self.shield = Some(id);
        true
    }

    fn restore(&mut self, id: u32, amount: u8) {
        let Some(u) = self.unit_mut(id) else { return };
        let max = u.kind.stats().hp;
        let gained = amount.min(max.saturating_sub(u.hp));
        if gained > 0 {
            u.hp += gained;
            self.events.push(Event::Healed { unit: id, amount: gained });
        }
    }

    /// Ölüm şüpheyi büyütür: bitişikteki şüpheli dostlar sarsılır; Baal
    /// bitişikte düşen dostundan güç alır.
    fn fall(&mut self, k: Kind, d: &Unit) {
        self.history.push(format!("{} {} {}", self.round, k.index(), d.kind.index()));
        self.on_death(d);
    }
    pub(super) fn on_death(&mut self, dead: &Unit) {
        let baal: Vec<u32> = self
            .alive(dead.side)
            .filter(|u| u.kind.stats().ability == Ability::Sacrifice && u.hex.distance(dead.hex) <= 1)
            .map(|u| u.id)
            .collect();
        for id in baal {
            self.restore(id, 2);
        }
        let ids: Vec<u32> = self
            .units
            .iter()
            .filter(|u| {
                u.alive()
                    && u.side == dead.side
                    && u.side == Side::Heaven
                    && u.kind.stats().ability == Ability::Doubt
                    && u.hex.distance(dead.hex) <= 1
            })
            .map(|u| u.id)
            .collect();
        for id in ids {
            self.add_doubt(id);
        }
    }

    pub(super) fn add_doubt(&mut self, id: u32) {
        let Some(u) = self.unit_mut(id) else { return };
        u.doubt += 1;
        let level = u.doubt;
        if level >= DOUBT_LIMIT {
            u.side = Side::Rebel;
            u.doubt = 0;
            let k = u.kind;
            self.history.push(format!("{} {} 99", self.round, k.index()));
            self.events.push(Event::Defected { unit: id });
        } else {
            self.events.push(Event::Doubt { unit: id, level });
        }
    }

    // ------------------------------------------------------------ tur

    pub fn end_turn(&mut self) {
        if self.winner.is_some() {
            return;
        }
        self.used = false;
        if self.shield.and_then(|id| self.unit(id)).is_some_and(|u| u.side != self.active) {
            self.shield = None;
        }
        self.active = self.active.other();
        if self.active == Side::Heaven {
            if self.round >= self.setup.max_rounds {
                self.resolve_orders(true);
                if self.winner.is_some() {
                    return;
                }
            }
            self.round += 1;
            if let Some(id) = self.whisper.take()
                && self.unit(id).is_some_and(|u| u.side == Side::Heaven)
            {
                self.add_doubt(id);
            }
            self.new_round_orders();
            if self.setup.mission != super::orders::Mission::Classic {
                self.check_victory();
                if self.winner.is_some() {
                    return;
                }
            }
            if self.round > self.setup.max_rounds {
                self.time_up();
                return;
            }
            self.roll_moon();
        }
        self.events.push(Event::TurnStart {
            side: self.active,
            round: self.round,
        });
        let side = self.active;
        for u in self.units.iter_mut().filter(|u| u.side == side) {
            u.attacked = self.sleep == Some(u.id);
            u.moved = u.attacked || self.fear == Some(u.id);
        }
        self.sleep = None;
        self.fear = None;
        self.heal(side);
        if self.setup.region == 1 {
            for id in self.alive(side).map(|u| u.id).collect::<Vec<_>>() {
                self.restore(id, 1);
            }
        }
        self.plague(side);
        self.tempt(side);
        self.calm(side);
        if self.setup.mission == super::orders::Mission::Classic {
            self.hold_throne(side);
        }
        self.check_victory();
    }

    fn roll_moon(&mut self) {
        let was = self.blood_moon;
        self.blood_moon = self.setup.blood_moon && !was && self.round >= 2 && self.rng.chance(0.3);
        if self.blood_moon {
            self.events.push(Event::BloodMoon);
            let doubters: Vec<u32> = self
                .alive(Side::Heaven)
                .filter(|u| u.kind.stats().ability == Ability::Doubt)
                .map(|u| u.id)
                .collect();
            for id in doubters {
                if self.rng.chance(0.5) {
                    self.add_doubt(id);
                }
            }
        }
    }

    /// "Korkma!": tur başında Michael'ın yanındaki şüphelinin şüphesi azalır.
    fn calm(&mut self, side: Side) {
        let michael: Vec<Hex> = self.alive(side).filter(|u| u.kind == Kind::Michael).map(|u| u.hex).collect();
        let mut calmed = Vec::new();
        for u in self.units.iter_mut().filter(|u| u.alive() && u.side == side && u.doubt > 0) {
            if michael.iter().any(|h| h.distance(u.hex) <= 1) {
                u.doubt -= 1;
                calmed.push((u.id, u.doubt));
            }
        }
        for (unit, level) in calmed {
            self.events.push(Event::Calmed { unit, level });
        }
    }

    fn heal(&mut self, side: Side) {
        let healers: Vec<Hex> = self
            .alive(side)
            .filter(|u| u.kind.stats().ability == Ability::Heal)
            .map(|u| u.hex)
            .collect();
        let mut healed = Vec::new();
        for u in self.units.iter_mut().filter(|u| u.alive() && u.side == side) {
            if healers.iter().any(|h| h.distance(u.hex) <= 1) {
                let max = u.kind.stats().hp;
                if u.hp < max {
                    u.hp += 1;
                    healed.push(u.id);
                }
            }
        }
        for id in healed {
            self.events.push(Event::Healed { unit: id, amount: 1 });
        }
    }

    /// Beelzebub'un sinekleri: bitişik düşmanlar 1 yara alır ama ölmez.
    fn plague(&mut self, side: Side) {
        let flies: Vec<Hex> = self
            .alive(side)
            .filter(|u| u.kind.stats().ability == Ability::Plague)
            .map(|u| u.hex)
            .collect();
        if flies.is_empty() {
            return;
        }
        let mut hit = Vec::new();
        for u in self.units.iter_mut().filter(|u| u.alive() && u.side != side && u.hp > 1) {
            if flies.iter().any(|h| h.distance(u.hex) <= 1) {
                u.hp -= 1;
                hit.push(u.id);
            }
        }
        for unit in hit {
            self.events.push(Event::Plague { unit, amount: 1 });
        }
    }

    /// Satan'ın fısıltısı: 2 karo içindeki şüpheli meleklerin şüphesi büyür.
    fn tempt(&mut self, side: Side) {
        let tempters: Vec<Hex> = self
            .alive(side)
            .filter(|u| u.kind.stats().ability == Ability::Temptation)
            .map(|u| u.hex)
            .collect();
        if tempters.is_empty() {
            return;
        }
        let ids: Vec<u32> = self
            .alive(side.other())
            .filter(|u| u.kind.stats().ability == Ability::Doubt && tempters.iter().any(|h| h.distance(u.hex) <= 2))
            .map(|u| u.id)
            .collect();
        for id in ids {
            self.events.push(Event::Tempted { unit: id });
            self.add_doubt(id);
        }
    }

    /// Taht kuşatanındır: Göksel Ordu tahtta başlar, onu üç tur tutan isyan kazanır.
    fn hold_throne(&mut self, side: Side) {
        if side != Side::Rebel {
            return;
        }
        let Some(t) = self.throne() else { return };
        let holder = self.unit_at(t).map(|u| u.side);
        if holder == Some(side) {
            self.hold[side.index()] += 1;
            self.events.push(Event::Holding {
                side,
                turns: self.hold[side.index()],
            });
            if self.hold[side.index()] >= HOLD_TO_WIN {
                self.win(side, WinReason::Throne);
            }
        } else {
            self.hold[side.index()] = 0;
        }
    }

    fn time_up(&mut self) {
        let score = |s: Side| self.alive(s).map(|u| u.hp as u32 + if u.kind.stats().hero { 3 } else { 0 }).sum::<u32>();
        let side = if score(Side::Rebel) > score(Side::Heaven) {
            Side::Rebel
        } else {
            Side::Heaven
        };
        self.win(side, WinReason::TimeUp);
    }

    pub(super) fn win(&mut self, side: Side, reason: WinReason) {
        if self.winner.is_none() {
            self.winner = Some((side, reason));
            self.events.push(Event::Victory { side, reason });
        }
    }

    pub fn check_victory(&mut self) {
        self.resolve_orders(false);
        if self.winner.is_some() {
            return;
        }
        for side in [Side::Heaven, Side::Rebel] {
            if self.alive(side).next().is_none() && !(side == Side::Rebel && self.setup.mission == super::orders::Mission::Waves) {
                self.win(side.other(), WinReason::Annihilation);
                return;
            }
            if self.setup.leader_rule {
                let had = self.units.iter().any(|u| self.setup.is_leader(u.kind) && u.side == side);
                let has = self.alive(side).any(|u| self.setup.is_leader(u.kind));
                if had && !has {
                    self.win(side.other(), WinReason::LeaderFell);
                    return;
                }
            }
        }
    }

    pub fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty(front: Front) -> Battle {
        let mut b = Battle::new(Setup {
            front,
            seed: 3,
            ..Setup::default()
        });
        b.units.clear();
        b.map.clear();
        for r in 0..b.rows {
            for c in 0..b.cols {
                b.map.insert(Hex::from_offset(c, r), Terrain::Cloud);
            }
        }
        b
    }

    #[test]
    fn one_hp_forecast_and_rally() {
        let mut b = empty(Front::Garden);
        b.setup.morale = true;
        let h = Hex::new(3, 3);
        let id = b.add_unit(Kind::Guard, Side::Heaven, h);
        let d = b.add_unit(Kind::Imp, Side::Rebel, h.neighbors()[0]);
        b.unit_mut(d).unwrap().hp = 1;
        let (mean, kill) = b.forecast(b.unit(id).unwrap(), b.unit(d).unwrap(), h, false);
        assert!(kill > 0. && kill < 1. && (mean - kill).abs() < 0.0001);
        let hero = b.add_unit(Kind::Michael, Side::Heaven, h.neighbors()[1]);
        b.unit_mut(hero).unwrap().hp = 0;
        assert!(b.panicked(b.unit(id).unwrap()));
        b.add_unit(Kind::Gabriel, Side::Heaven, h.neighbors()[2]);
        assert!(!b.panicked(b.unit(id).unwrap()));
    }
    #[test]
    fn zone_of_control_stops_movement() {
        let mut b = empty(Front::Garden);
        let a = b.add_unit(Kind::Seraph, Side::Heaven, Hex::from_offset(2, 4));
        b.add_unit(Kind::RedDemon, Side::Rebel, Hex::from_offset(5, 4));
        let reach = b.reachable(a);
        // düşmana bitişik karoya girilir ama ötesine geçilmez
        let beyond = Hex::from_offset(6, 4);
        assert!(!reach.contains_key(&beyond));
        assert!(reach.contains_key(&Hex::from_offset(4, 4)));
        assert!(!reach.contains_key(&Hex::from_offset(5, 4)));
    }

    #[test]
    fn terrain_costs_movement() {
        let mut b = empty(Front::Garden);
        let a = b.add_unit(Kind::Guard, Side::Heaven, Hex::from_offset(2, 4));
        let target = Hex::from_offset(5, 4);
        assert!(b.reachable(a).contains_key(&target));
        for h in [Hex::from_offset(3, 4), Hex::from_offset(4, 4)] {
            b.map.insert(h, Terrain::Blood);
        }
        for n in Hex::from_offset(3, 4).neighbors().into_iter().chain(Hex::from_offset(4, 4).neighbors()) {
            if b.map.contains_key(&n) && n != Hex::from_offset(2, 4) && n != target {
                b.map.insert(n, Terrain::Garden);
            }
        }
        assert!(!b.reachable(a).contains_key(&target));
    }

    #[test]
    fn modifiers_add_dice() {
        let mut b = empty(Front::Garden);
        let a = b.add_unit(Kind::Guard, Side::Heaven, Hex::from_offset(3, 4));
        let d = b.add_unit(Kind::RedDemon, Side::Rebel, Hex::from_offset(4, 4));
        let (n, _) = b.attack_dice(b.unit(a).unwrap(), b.unit(d).unwrap(), Hex::from_offset(3, 4), false);
        assert_eq!(n, 3);
        // Michael bitişikte: +1; demonun öbür yanında bir melek: +1 kuşatma
        b.add_unit(Kind::Michael, Side::Heaven, Hex::from_offset(3, 3));
        b.add_unit(Kind::Seraph, Side::Heaven, Hex::from_offset(5, 4));
        let (n, mods) = b.attack_dice(b.unit(a).unwrap(), b.unit(d).unwrap(), Hex::from_offset(3, 4), false);
        assert!(mods.contains(&Mod::Banner(Kind::Michael)), "{mods:?}");
        assert!(n >= 5, "{n} {mods:?}");
        // savunan bahçede: +1 savunma zarı
        b.map.insert(Hex::from_offset(4, 4), Terrain::Garden);
        assert_eq!(b.defense_dice(b.unit(d).unwrap()).0, 3);
    }

    #[test]
    fn damage_is_hits_minus_blocks() {
        let mut b = empty(Front::Garden);
        let a = b.add_unit(Kind::Michael, Side::Heaven, Hex::from_offset(3, 4));
        let d = b.add_unit(Kind::EyeBeast, Side::Rebel, Hex::from_offset(4, 4));
        b.add_unit(Kind::Lucifer, Side::Rebel, Hex::from_offset(8, 6));
        let before = b.unit(d).unwrap().hp;
        let c = b.attack(a, d).expect("saldırı");
        let s = &c.strike;
        assert_eq!(s.damage, s.attack.successes().saturating_sub(s.defense.successes()));
        assert_eq!(b.units.iter().find(|u| u.id == d).unwrap().hp, before.saturating_sub(s.damage));
        assert!(b.unit(a).unwrap().attacked);
        assert!(b.attack(a, d).is_none(), "ikinci saldırı yok");
    }

    #[test]
    fn ranged_has_no_counter() {
        let mut b = empty(Front::Garden);
        let a = b.add_unit(Kind::Archer, Side::Heaven, Hex::from_offset(2, 4));
        let d = b.add_unit(Kind::EyeBeast, Side::Rebel, Hex::from_offset(4, 4));
        b.add_unit(Kind::Lucifer, Side::Rebel, Hex::from_offset(8, 6));
        let c = b.attack(a, d).expect("menzilli saldırı");
        assert!(c.ranged && c.counter.is_none());
    }

    #[test]
    fn leader_death_ends_battle() {
        let mut b = empty(Front::Garden);
        let a = b.add_unit(Kind::Azrael, Side::Heaven, Hex::from_offset(3, 4));
        b.add_unit(Kind::Michael, Side::Heaven, Hex::from_offset(1, 1));
        let l = b.add_unit(Kind::Lucifer, Side::Rebel, Hex::from_offset(4, 4));
        b.add_unit(Kind::Imp, Side::Rebel, Hex::from_offset(8, 6));
        b.units.iter_mut().find(|u| u.id == l).unwrap().hp = 1;
        // 1 canı kalan Lucifer'a birkaç saldırı yeter
        for _ in 0..20 {
            if b.winner.is_some() {
                break;
            }
            b.units.iter_mut().find(|u| u.id == a).unwrap().attacked = false;
            b.attack(a, l);
        }
        assert_eq!(b.winner, Some((Side::Heaven, WinReason::LeaderFell)));
    }

    #[test]
    fn doubters_defect() {
        let mut b = empty(Front::Garden);
        let z = b.add_unit(Kind::Azazel, Side::Heaven, Hex::from_offset(3, 4));
        b.add_unit(Kind::Michael, Side::Heaven, Hex::from_offset(1, 1));
        b.add_unit(Kind::Lucifer, Side::Rebel, Hex::from_offset(8, 6));
        for _ in 0..DOUBT_LIMIT {
            let g = b.add_unit(Kind::Guard, Side::Heaven, Hex::from_offset(3, 5));
            let dead = b.unit(g).unwrap().clone();
            b.units.iter_mut().find(|u| u.id == g).unwrap().hp = 0;
            b.on_death(&dead);
        }
        assert_eq!(b.unit(z).unwrap().side, Side::Rebel);
        assert!(b.drain_events().contains(&Event::Defected { unit: z }));
    }

    #[test]
    fn healer_restores_neighbors() {
        let mut b = empty(Front::Garden);
        b.add_unit(Kind::Raphael, Side::Heaven, Hex::from_offset(3, 4));
        let g = b.add_unit(Kind::Guard, Side::Heaven, Hex::from_offset(4, 4));
        b.add_unit(Kind::Lucifer, Side::Rebel, Hex::from_offset(8, 6));
        b.units.iter_mut().find(|u| u.id == g).unwrap().hp = 1;
        b.end_turn();
        b.end_turn();
        assert_eq!(b.unit(g).unwrap().hp, 2);
    }

    #[test]
    fn throne_holding_wins() {
        let mut b = Battle::new(Setup {
            front: Front::Council,
            seed: 5,
            ..Setup::default()
        });
        let t = b.throne().expect("mecliste taht var");
        // tahttaki muhafızı kenara al, yerine bir isyancı koy
        let guard = b.unit_at(t).expect("tahtta muhafız").id;
        b.units.iter_mut().find(|u| u.id == guard).unwrap().hp = 0;
        let id = b.alive(Side::Rebel).next().unwrap().id;
        b.units.iter_mut().find(|u| u.id == id).unwrap().hex = t;
        for _ in 0..(HOLD_TO_WIN * 2) {
            b.end_turn();
        }
        assert_eq!(b.winner, Some((Side::Rebel, WinReason::Throne)));
    }

    #[test]
    fn lord_abilities() {
        // Belphegor: bitişik düşmanın hareketi 1 eksik
        let mut b = empty(Front::Garden);
        let g = b.add_unit(Kind::Guard, Side::Heaven, Hex::from_offset(4, 4));
        let base = b.move_points(b.unit(g).unwrap());
        b.add_unit(Kind::Belphegor, Side::Rebel, Hex::from_offset(5, 4));
        assert_eq!(b.move_points(b.unit(g).unwrap()), base - 1);

        // Asmodeus: yarı canın altında +2 zar
        let mut b = empty(Front::Garden);
        let a = b.add_unit(Kind::Asmodeus, Side::Rebel, Hex::from_offset(4, 4));
        let d = b.add_unit(Kind::Guard, Side::Heaven, Hex::from_offset(5, 4));
        let (full, _) = b.attack_dice(b.unit(a).unwrap(), b.unit(d).unwrap(), Hex::from_offset(4, 4), false);
        b.units.iter_mut().find(|u| u.id == a).unwrap().hp = 3;
        let (hurt, mods) = b.attack_dice(b.unit(a).unwrap(), b.unit(d).unwrap(), Hex::from_offset(4, 4), false);
        assert_eq!(hurt, full + 2);
        assert!(mods.contains(&Mod::Wrath));

        // Astaroth: hedefin savunma zarı 1 eksik
        let mut b = empty(Front::Garden);
        b.add_unit(Kind::Astaroth, Side::Rebel, Hex::from_offset(4, 4));
        let d = b.add_unit(Kind::Guard, Side::Heaven, Hex::from_offset(6, 4));
        let du = b.unit(d).unwrap();
        assert_eq!(b.defense_vs(Some(Kind::Astaroth), du).0 + 1, b.defense_dice(du).0);

        // Beelzebub: isyanın tur başında bitişik düşman 1 yara alır, 1 canda ölmez
        let mut b = empty(Front::Garden);
        b.add_unit(Kind::Beelzebub, Side::Rebel, Hex::from_offset(4, 4));
        let g = b.add_unit(Kind::Guard, Side::Heaven, Hex::from_offset(5, 4));
        let weak = b.add_unit(Kind::Archer, Side::Heaven, Hex::from_offset(3, 4));
        b.units.iter_mut().find(|u| u.id == weak).unwrap().hp = 1;
        b.add_unit(Kind::Michael, Side::Heaven, Hex::from_offset(0, 0));
        b.end_turn();
        assert_eq!(b.unit(g).unwrap().hp, Kind::Guard.stats().hp - 1);
        assert_eq!(b.unit(weak).unwrap().hp, 1);

        // Satan: 2 karo içindeki şüpheli meleğe tur başında +1 şüphe
        let mut b = empty(Front::Garden);
        b.add_unit(Kind::Satan, Side::Rebel, Hex::from_offset(4, 4));
        let az = b.add_unit(Kind::Azazel, Side::Heaven, Hex::from_offset(6, 4));
        b.add_unit(Kind::Michael, Side::Heaven, Hex::from_offset(0, 0));
        b.end_turn();
        assert_eq!(b.unit(az).unwrap().doubt, 1);

        // Baal: bitişikte dostu düşünce +2 can
        let mut b = empty(Front::Garden);
        let baal = b.add_unit(Kind::Baal, Side::Rebel, Hex::from_offset(4, 4));
        let imp = b.add_unit(Kind::Imp, Side::Rebel, Hex::from_offset(5, 4));
        b.units.iter_mut().find(|u| u.id == baal).unwrap().hp = 3;
        let dead = b.unit(imp).unwrap().clone();
        b.units.iter_mut().find(|u| u.id == imp).unwrap().hp = 0;
        b.on_death(&dead);
        assert_eq!(b.unit(baal).unwrap().hp, 5);

        // Mammon: öldürünce +2 can (en çok tam can)
        let mut b = empty(Front::Garden);
        let m = b.add_unit(Kind::Mammon, Side::Rebel, Hex::from_offset(4, 4));
        b.units.iter_mut().find(|u| u.id == m).unwrap().hp = 2;
        b.restore(m, 2);
        assert_eq!(b.unit(m).unwrap().hp, 4);
    }
    #[test]
    fn area_skill_spares_allies_and_resets_each_turn() {
        let mut b = empty(Front::BloodLakes);
        let h = Hex::new(2, 3);
        let id = b.add_unit(Kind::Uriel, Side::Heaven, h);
        let ally = b.add_unit(Kind::Guard, Side::Heaven, h.neighbors()[0]);
        let v = b.add_unit(Kind::Imp, Side::Rebel, h.neighbors()[1]);
        let d = b.add_unit(Kind::RedDemon, Side::Rebel, h.neighbors()[2]);
        assert!(!b.cast(id, h));
        assert!(b.cast(id, h.neighbors()[1]));
        assert!(b.unit(v).is_none());
        assert_eq!(b.unit(d).unwrap().hp, 3);
        assert_eq!(b.unit(ally).unwrap().hp, 4);
        assert!(b.used);
        b.end_turn();
        assert!(!b.used);
    }
    #[test]
    fn sight_cover_and_preview() {
        let mut b = empty(Front::Council);
        let h = Hex::new(2, 3);
        let t = Hex::new(5, 3);
        let a = b.add_unit(Kind::Archer, Side::Heaven, h);
        let d = b.add_unit(Kind::Imp, Side::Rebel, t);
        assert!(b.can_attack(a, d));
        b.map.insert(Hex::new(3, 3), Terrain::Pillars);
        assert!(!b.can_attack(a, d));
        b.setup.front = Front::ShadowShore;
        b.map.insert(Hex::new(3, 3), Terrain::Cloud);
        assert!(!b.can_attack(a, d));
        b.setup.front = Front::Garden;
        let damage = |b: &Battle| b.expected_damage(b.unit(a).unwrap(), b.unit(d).unwrap(), h);
        let initial = damage(&b);
        b.map.insert(t, Terrain::Garden);
        assert!(damage(&b) < initial);
        assert_eq!(Terrain::Blood.move_cost(), 2);
    }
    #[test]
    fn deploy_only_on_home_ground_before_acting() {
        let mut b = empty(Front::Garden);
        let a = b.add_unit(Kind::Gabriel, Side::Heaven, Hex::from_offset(0, 2));
        assert!(!b.deploy(a, Hex::from_offset(5, 2)));
        assert!(b.deploy(a, Hex::from_offset(2, 2)));
        assert!(b.cast(a, Hex::from_offset(5, 2)));
        assert!(!b.deploying());
    }
    #[test]
    fn shield_sleep_and_bribe() {
        let mut b = empty(Front::Garden);
        let h = Hex::new(2, 3);
        let a = b.add_unit(Kind::Sentinel, Side::Heaven, h);
        let d = b.add_unit(Kind::Belphegor, Side::Rebel, h.neighbors()[0]);
        let m = b.add_unit(Kind::Mammon, Side::Rebel, h.neighbors()[1]);
        b.add_unit(Kind::Guard, Side::Heaven, h.neighbors()[2]);
        assert!(b.cast(a, h));
        assert_eq!(b.defense_dice(b.unit(a).unwrap()).0, 6);
        b.end_turn();
        assert!(b.cast(d, h));
        assert!(!b.cast(m, h));
        b.end_turn();
        assert!(b.unit(a).unwrap().attacked);
        assert_eq!(b.shield, None);
        b.end_turn();
        b.unit_mut(a).unwrap().hp = 2;
        assert!(b.cast(m, h));
        assert_eq!(b.unit(a).unwrap().side, Side::Rebel);
    }
    #[test]
    fn difficulty_does_not_change_armies_or_rng() {
        for level in 0..3 {
            let mut b = Battle::new(Setup { level, ..Setup::default() });
            let normal = Battle::new(Setup::default());
            assert_eq!(b.rng, normal.rng);
            assert_eq!(b.units.len(), normal.units.len());
            for _ in 0..42 {
                if b.winner.is_some() {
                    break;
                }
                crate::sim::ai::play_turn(&mut b);
            }
            assert!(b.winner.is_some());
        }
    }
}
