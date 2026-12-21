//! Birinci Çağ seferi, harita üzerinde. Her seferin göklerin haritası
//! tohumdan baştan üretilir: 8–10 bölge, kıyıları bulut boşluğuna açılan
//! düzensiz kıtalar, bölgeler arası sınırlar. Batıda Göksel Taht (Göksel
//! Ordu'nun başkenti), doğuda Kara Taç (Lucifer'in). Bölgeler başlangıçta
//! hangi başkente daha yakınsa onundur.
//!
//! Her adımda bir taraf saldırır (İsyan başlar, sonra sırayla): kendi
//! toprağına komşu bir düşman bölgesini seçer, savaş o bölgenin cephesinde
//! (arazisinde) oynanır, saldıran kazanırsa bölgeyi alır. Önceki savaştan
//! taşınanlar: kazanana +2 birlik, düşen komutan bir savaş yok, yaralar,
//! isyana geçen melek kalıcı olarak Lucifer'in safında.
//!
//! Son: başkent düşerse hemen ("Düşüş" ya da "Gökler Bölündü"); yoksa
//! `MAX_STEPS` savaştan sonra toprak farkına göre (±2 ve üstü kazanır, yoksa
//! "Sonsuz Savaş").

use std::collections::VecDeque;

use super::battle::{Battle, Carry, Front, Setup, WinReason};
use super::front;
use super::rng::Pcg32;
use super::units::{Kind, Side};

/// Cepheler arası iyileşme.
pub const REST_HEAL: u8 = 2;
/// Kazananın sonraki savaştaki ek düz birliği.
pub const MOMENTUM: u8 = 2;
/// Düşen önder (Michael, Lucifer) sonraki savaşa bu kadar yaralı gelir.
pub const LEADER_FALL_WOUND: u8 = 3;
/// Başkent düşmezse sefer bu kadar savaşta biter.
pub const MAX_STEPS: usize = 10;
/// Harita ızgarası (bölge hücreleri; arayüz bunu boyar).
pub const GRID_W: usize = 320;
pub const GRID_H: usize = 200;
/// Bulut boşluğu (bölge yok).
pub const SKY: u8 = 255;

const NAMES: [&str; 18] = [
    "Altın Eşik",
    "Sessiz Koro",
    "Yedinci Kat",
    "Işık Pınarı",
    "Kül Ovası",
    "Kızıl Geçit",
    "Yıldız Tarlası",
    "Mühür Kapısı",
    "Kanat Yuvası",
    "Dokuzuncu Halka",
    "Sis Burnu",
    "Kemik Köprü",
    "Ateş Bahçesi",
    "Ay Göleti",
    "Taht Basamağı",
    "Yankı Vadisi",
    "Cam Deniz",
    "Son Nöbet",
];
pub const HEAVEN_CAPITAL: &str = "Göksel Taht";
pub const REBEL_CAPITAL: &str = "Kara Taç";

#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub name: &'static str,
    /// Haritadaki yer, 0..1.
    pub pos: (f32, f32),
    pub front: Front,
    pub owner: Side,
    pub capital: Option<Side>,
    /// Bölgenin cehennem efendisi: buradaki savaşa İsyan'ın yanında katılır.
    pub lord: Kind,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorldMap {
    pub regions: Vec<Region>,
    /// Sınır komşulukları (i < j).
    pub links: Vec<(usize, usize)>,
    /// `GRID_W × GRID_H` hücre: bölge numarası ya da `SKY`.
    pub cells: Vec<u8>,
}

/// Tohumdan değer gürültüsü (kıyı çizgileri için).
struct Noise {
    w: usize,
    h: usize,
    v: Vec<f32>,
}

impl Noise {
    fn new(rng: &mut Pcg32, w: usize, h: usize) -> Noise {
        Noise { w, h, v: (0..w * h).map(|_| rng.below(1000) as f32 / 1000.0).collect() }
    }
    fn at(&self, x: f32, y: f32) -> f32 {
        let fx = x * (self.w - 1) as f32;
        let fy = y * (self.h - 1) as f32;
        let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(self.w - 1), (y0 + 1).min(self.h - 1));
        let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
        let s = |t: f32| t * t * (3.0 - 2.0 * t);
        let (tx, ty) = (s(tx), s(ty));
        let g = |x: usize, y: usize| self.v[y * self.w + x];
        let a = g(x0, y0) + (g(x1, y0) - g(x0, y0)) * tx;
        let b = g(x0, y1) + (g(x1, y1) - g(x0, y1)) * tx;
        a + (b - a) * ty
    }
}

impl WorldMap {
    pub fn generate(seed: u64) -> WorldMap {
        let mut rng = Pcg32::new(seed ^ 0x5eed_5eed);
        let n = 8 + rng.below(3) as usize;
        // yerler: en az aralıkla rastgele; başkentler batı ve doğu ucunda
        let mut sites: Vec<(f32, f32)> = vec![(0.07 + rng.below(40) as f32 / 1000.0, 0.3 + rng.below(400) as f32 / 1000.0)];
        sites.push((0.93 - rng.below(40) as f32 / 1000.0, 0.3 + rng.below(400) as f32 / 1000.0));
        let mut tries = 0;
        while sites.len() < n && tries < 4000 {
            tries += 1;
            let p = (0.12 + rng.below(760) as f32 / 1000.0, 0.1 + rng.below(800) as f32 / 1000.0);
            let min = if tries < 2500 { 0.19 } else { 0.13 };
            if sites.iter().all(|s| ((s.0 - p.0) * 1.6).hypot(s.1 - p.1) > min) {
                sites.push(p);
            }
        }
        let n = sites.len();
        let noise = Noise::new(&mut rng, 9, 6);
        let fine = Noise::new(&mut rng, 26, 17);
        // kara eşiği: bağlı bir harita çıkana dek gevşetilir
        let mut reach = 0.13;
        loop {
            let mut cells = vec![SKY; GRID_W * GRID_H];
            for y in 0..GRID_H {
                for x in 0..GRID_W {
                    let (u, v) = (x as f32 / (GRID_W - 1) as f32, y as f32 / (GRID_H - 1) as f32);
                    let wob = (fine.at(u, v) - 0.5) * 0.05;
                    let mut best = (f32::MAX, 0usize);
                    for (i, s) in sites.iter().enumerate() {
                        // sınırlar biraz kıvrılsın
                        let d = ((s.0 - u) * 1.6).hypot(s.1 - v) + wob * (i as f32 % 3.0 - 1.0);
                        if d < best.0 {
                            best = (d, i);
                        }
                    }
                    let edge = u.min(1.0 - u).min(v.min(1.0 - v) * 1.6);
                    let land = best.0 < reach + noise.at(u, v) * 0.16 + fine.at(u, v) * 0.05 && edge > 0.03;
                    if land {
                        cells[y * GRID_W + x] = best.1 as u8;
                    }
                }
            }
            for (i, s) in sites.iter().enumerate() {
                let (x, y) = ((s.0 * (GRID_W - 1) as f32) as usize, (s.1 * (GRID_H - 1) as f32) as usize);
                cells[y * GRID_W + x] = i as u8;
            }
            let links = adjacency(&cells, n);
            if connected(&links, n) || reach > 0.4 {
                return WorldMap::finish(sites, cells, links, &mut rng);
            }
            reach += 0.02;
        }
    }

    fn finish(sites: Vec<(f32, f32)>, cells: Vec<u8>, links: Vec<(usize, usize)>, rng: &mut Pcg32) -> WorldMap {
        let n = sites.len();
        let mut names: Vec<&'static str> = NAMES.to_vec();
        for i in (1..names.len()).rev() {
            names.swap(i, rng.below(i as u32 + 1) as usize);
        }
        // Göksel Taht'ı Baal ister (efendi, taht), Kara Taç Satan'ındır; öbürleri karışık
        let mut pool = [Kind::Mammon, Kind::Belphegor, Kind::Beelzebub, Kind::Asmodeus, Kind::Astaroth];
        for i in (1..pool.len()).rev() {
            pool.swap(i, rng.below(i as u32 + 1) as usize);
        }
        let dh = distances(&links, n, 0);
        let dr = distances(&links, n, 1);
        let regions = (0..n)
            .map(|i| {
                let (x, _) = sites[i];
                let capital = match i {
                    0 => Some(Side::Heaven),
                    1 => Some(Side::Rebel),
                    _ => None,
                };
                let owner = if dh[i] < dr[i] || (dh[i] == dr[i] && x < 0.5) { Side::Heaven } else { Side::Rebel };
                let front = match capital {
                    Some(Side::Heaven) => Front::Council,
                    Some(Side::Rebel) => Front::ShadowShore,
                    None => {
                        // batı bahçe ve meclis, doğu kan ve gölge; arada karışık
                        let roll = rng.below(100) as f32 / 100.0;
                        let east = x + (roll - 0.5) * 0.5;
                        if east < 0.35 {
                            if rng.chance(0.6) { Front::Garden } else { Front::Council }
                        } else if east < 0.65 {
                            [Front::Garden, Front::BloodLakes, Front::Council][rng.below(3) as usize]
                        } else if rng.chance(0.55) {
                            Front::BloodLakes
                        } else {
                            Front::ShadowShore
                        }
                    }
                };
                let name = match capital {
                    Some(Side::Heaven) => HEAVEN_CAPITAL,
                    Some(Side::Rebel) => REBEL_CAPITAL,
                    None => names[i],
                };
                let lord = match capital {
                    Some(Side::Heaven) => Kind::Baal,
                    Some(Side::Rebel) => Kind::Satan,
                    None => pool[(i - 2) % pool.len()],
                };
                Region { name, pos: sites[i], front, owner, capital, lord }
            })
            .collect();
        WorldMap { regions, links, cells }
    }

    pub fn neighbors(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        self.links.iter().filter_map(move |&(a, b)| {
            if a == i {
                Some(b)
            } else if b == i {
                Some(a)
            } else {
                None
            }
        })
    }

    pub fn owned(&self, side: Side) -> usize {
        self.regions.iter().filter(|r| r.owner == side).count()
    }

    pub fn capital(&self, side: Side) -> usize {
        self.regions.iter().position(|r| r.capital == Some(side)).unwrap_or(0)
    }

    /// Bu tarafın saldırabileceği bölgeler: kendi toprağına komşu düşman bölgeleri.
    pub fn targets(&self, side: Side) -> Vec<usize> {
        (0..self.regions.len()).filter(|&i| self.regions[i].owner != side && self.neighbors(i).any(|j| self.regions[j].owner == side)).collect()
    }

    pub fn region_at(&self, u: f32, v: f32) -> Option<usize> {
        if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
            return None;
        }
        let c = self.cells[(v * GRID_H as f32) as usize * GRID_W + (u * GRID_W as f32) as usize];
        (c != SKY).then_some(c as usize)
    }
}

fn adjacency(cells: &[u8], n: usize) -> Vec<(usize, usize)> {
    let mut adj = vec![false; n * n];
    for y in 0..GRID_H {
        for x in 0..GRID_W {
            let a = cells[y * GRID_W + x];
            if a == SKY {
                continue;
            }
            for (dx, dy) in [(1, 0), (0, 1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx >= GRID_W || ny >= GRID_H {
                    continue;
                }
                let b = cells[ny * GRID_W + nx];
                if b != SKY && b != a {
                    adj[a as usize * n + b as usize] = true;
                }
            }
        }
    }
    let mut links = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            if adj[i * n + j] || adj[j * n + i] {
                links.push((i, j));
            }
        }
    }
    links
}

fn distances(links: &[(usize, usize)], n: usize, from: usize) -> Vec<usize> {
    let mut d = vec![usize::MAX; n];
    d[from] = 0;
    let mut q = VecDeque::from([from]);
    while let Some(i) = q.pop_front() {
        for &(a, b) in links {
            let j = if a == i {
                b
            } else if b == i {
                a
            } else {
                continue;
            };
            if d[j] == usize::MAX {
                d[j] = d[i] + 1;
                q.push_back(j);
            }
        }
    }
    d
}

fn connected(links: &[(usize, usize)], n: usize) -> bool {
    distances(links, n, 0).iter().all(|d| *d != usize::MAX)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    /// Komutan düştü; sonraki savaşa yetişemez.
    Fell(Kind),
    /// Önder düştü ama geri döner, yaralı.
    LeaderWounded(Kind, u8),
    /// Komutan yaralı, sonraki savaşta eksik canla.
    Wounded(Kind, u8),
    /// Melek isyana geçti.
    Defected(Kind),
    /// Bu tarafa sonraki savaşta ek birlik.
    Momentum(Side),
    /// Bölge el değiştirdi.
    Captured(usize, Side),
    /// Saldırı püskürtüldü.
    Held(usize, Side),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// Göksel Ordu üstün: Lucifer ve isyancılar Gölge Kıyısı'na sürüldü.
    Fall,
    /// Kimse üstün gelemedi.
    Eternal,
    /// İsyan üstün: gökler ikiye bölündü.
    Divided,
}

/// Bir savaşın kaydı: hangi bölge, kim saldırdı, kim kazandı, nasıl.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clash {
    pub region: usize,
    pub attacker: Side,
    pub winner: Side,
    pub reason: WinReason,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Campaign {
    pub treasury: [u8; 2],
    /// Başkentler: tapınak, kışla ve sur bitleri.
    pub buildings: [u8; 2],
    pub truce: bool,
    pub lost: u8,
    pub veterans: u32,
    pub choice: bool,
    pub bonus: bool,
    pub history: Vec<String>,
    pub page: usize,
    pub seed: u64,
    pub map: WorldMap,
    /// Sıradaki savaşta saldıran.
    pub turn: Side,
    /// Saldıranın seçtiği bölge.
    pub pending: Option<usize>,
    pub results: Vec<Clash>,
    pub carry: Carry,
    /// Son savaştan sonra olanlar (harita ekranında).
    pub notes: Vec<Note>,
}

impl Campaign {
    pub fn new(seed: u64) -> Campaign {
        let mut c = Campaign {
            treasury: [3; 2],
            buildings: [0; 2],
            truce: false,
            lost: 0,
            veterans: 0,
            choice: false,
            bonus: false,
            history: vec![],
            page: 0,
            seed,
            map: WorldMap::generate(seed),
            turn: Side::Rebel,
            pending: None,
            results: Vec::new(),
            carry: Carry::default(),
            notes: Vec::new(),
        };
        c.pending = c.ai_choice();
        c
    }

    /// Yapay zekânın hedef seçimi: düşman başkentine en yakın, kendi
    /// toprağıyla en çok sınırı olan bölge.
    pub fn ai_choice(&self) -> Option<usize> {
        let side = self.turn;
        let enemy_cap = self.map.capital(side.other());
        let d = distances(&self.map.links, self.map.regions.len(), enemy_cap);
        let mut rng = Pcg32::new(self.seed.wrapping_add(self.results.len() as u64 * 101));
        self.map
            .targets(side)
            .into_iter()
            .map(|t| {
                let border = self.map.neighbors(t).filter(|&j| self.map.regions[j].owner == side).count() as i32;
                let danger = self.map.neighbors(self.map.capital(side)).any(|j| j == t);
                let support = self.map.neighbors(t).filter(|&j| self.map.regions[j].owner != side).count() as i32;
                (
                    if t == enemy_cap {
                        -500
                    } else if danger {
                        -200
                    } else {
                        0
                    } + support * 3
                        + d[t] as i32 * 10
                        - border * 4
                        - rng.below(4) as i32,
                    t,
                )
            })
            .min()
            .map(|(_, t)| t)
    }

    /// Saldıranın seçimi; yalnız geçerli hedef kabul edilir.
    pub fn choose(&mut self, region: usize) -> bool {
        if self.ending().is_none() && self.map.targets(self.turn).contains(&region) {
            self.pending = Some(region);
            return true;
        }
        false
    }

    /// Sıradaki savaşın kurulumu: menünün ayarları, bölgenin cephesi, tohum, taşınanlar.
    pub fn feature(&self, p: usize) -> u8 {
        ((self.seed % 3 + p as u64) % 3) as u8
    }
    pub fn event(&self) -> usize {
        if self.results.last().is_some_and(|r| r.winner == r.attacker) && self.lost != 0 {
            return 3;
        }
        if self.results.len() % 4 == 3 {
            return 4;
        }
        (self.seed as usize % 3 + self.results.len()) % 3
    }
    /// Her galibiyet 1 XP verir. Bir kahramanı düşüren tür rövanş hedefi olur.
    pub fn council(&self) -> ([u8; 2], [u32; 2]) {
        let mut renown = [0u8; 2];
        let mut rivals = [0; 2];
        for r in &self.results {
            let i = r.winner.index();
            renown[i] = renown[i].saturating_add(1);
        }
        for record in self.history.iter().filter_map(|s| s.strip_prefix("x ")) {
            let mut parts = record.split_whitespace().skip(1).filter_map(|x| x.parse::<usize>().ok()).filter_map(|i| Kind::ALL.get(i));
            if let (Some(k), Some(v)) = (parts.next(), parts.next()) && v.stats().hero {
                rivals[v.native_side().index()] |= 1 << k.index();
            }
        }
        (renown, rivals)
    }

    pub fn build(&mut self, side: Side, building: u8) -> bool {
        let i = side.index();
        if !matches!(building, 1 | 2 | 4) || self.buildings[i] & building != 0 || self.treasury[i] < 3 || self.ending().is_some() {
            return false;
        }
        self.treasury[i] -= 3;
        self.buildings[i] |= building;
        true
    }
    pub fn setup(&self, base: Setup) -> Option<Setup> {
        if self.ending().is_some() {
            return None;
        }
        let p = self.pending?;
        let r = self.map.regions.get(p)?;
        let seed = self
            .seed
            .wrapping_mul(31)
            .wrapping_add(self.results.len() as u64 * 7919 + p as u64 * 13)
            % 100_000;
        let mut region = match self.feature(p) {
            0 => 1,
            1 => 2 + r.owner.index() as u8,
            _ => 4,
        };
        let mut carry = self.carry;
        let mut moon = base.blood_moon;
        if self.choice {
            match self.event() {
                0 => carry.extra[self.turn.index()] = carry.extra[self.turn.index()].saturating_add(1),
                1 => carry.wounds.fill(0),
                2 => moon = true,
                3 => carry.extra[r.owner.index()] = carry.extra[r.owner.index()].saturating_add(2),
                _ => carry.extra = carry.extra.map(|n| n.saturating_add(1)),
            }
        } else if self.event() == 2 {
            moon = false
        }
        for side in [Side::Heaven, Side::Rebel] {
            let i = side.index();
            let city = self.buildings[i];
            if city & 1 != 0 {
                for k in Kind::ALL {
                    let owner = if Carry::has(carry.fallen, k) {
                        Side::Rebel
                    } else {
                        k.native_side()
                    };
                    if owner == side {
                        carry.wounds[k.index()] = carry.wounds[k.index()].saturating_sub(1);
                    }
                }
            }
            if city & 2 != 0 {
                carry.extra[i] = carry.extra[i].saturating_add(1);
            }
            if city & 4 != 0 && r.owner == side && self.map.capital(side) == p {
                region = 2 + i as u8;
            }
        }
        if self.truce {
            carry.extra = [0; 2];
            carry.wounds.fill(0);
            moon = false;
        }
        let (renown, rivals) = self.council();
        Some(Setup {
            morale: true,
            renown,
            rivals,
            region,
            veterans: self.veterans,
            blood_moon: moon,
            front: r.front,
            seed,
            carry,
            lords: self.lords(p),
            ..base
        })
    }

    /// Bölgedeki savaşın efendileri: bölgenin efendisi ve komşu bir İsyan
    /// bölgesinden yardıma gelen ikinci efendi. Düşmüş (bu savaşa yetişemeyen)
    /// efendinin yerine sıradaki gelir.
    pub fn lords(&self, region: usize) -> u8 {
        let here = |k: &Kind| !Carry::has(self.carry.absent, *k);
        let m = &self.map;
        let mut want: Vec<Kind> = vec![m.regions[region].lord];
        want.extend(m.neighbors(region).filter(|&j| m.regions[j].owner == Side::Rebel).map(|j| m.regions[j].lord));
        want.extend(Kind::LORDS);
        let mut mask = 0u8;
        let mut picked = 0;
        for k in want {
            if picked == 2 {
                break;
            }
            let bit = front::lord_bit(k);
            if here(&k) && mask & bit == 0 {
                mask |= bit;
                picked += 1;
            }
        }
        mask
    }

    pub fn ending(&self) -> Option<Ending> {
        let m = &self.map;
        if m.regions[m.capital(Side::Rebel)].owner == Side::Heaven {
            return Some(Ending::Fall);
        }
        if m.regions[m.capital(Side::Heaven)].owner == Side::Rebel {
            return Some(Ending::Divided);
        }
        if self.results.len() < MAX_STEPS && !m.targets(self.turn).is_empty() {
            return None;
        }
        let diff = m.owned(Side::Heaven) as i32 - m.owned(Side::Rebel) as i32;
        Some(match diff {
            2.. => Ending::Fall,
            ..=-2 => Ending::Divided,
            _ => Ending::Eternal,
        })
    }

    /// Biten savaşı kaydeder: bölge el değiştirir, taşınanlar hesaplanır, sıra döner.
    pub fn achievement(&self) -> u8 {
        match self.ending() {
            Some(Ending::Fall) if self.lost & 1 == 0 => 1,
            Some(Ending::Divided) if self.lost & 2 == 0 => 2,
            _ => 0,
        }
    }
    pub fn record(&mut self, b: &Battle) {
        let (Some((winner, reason)), Some(region)) = (b.winner, self.pending) else { return };
        let attacker = self.turn;
        for u in b.units.iter().filter(|u| !u.alive()) {
            if u.side == Side::Heaven {
                self.lost |= 1;
            }
            if u.kind == Kind::Lucifer {
                self.lost |= 2;
            }
        }
        self.history.push(format!("{} {} {}", region, winner.index(), self.results.len() + 1));
        self.history.extend(b.history.iter().map(|h| format!("x {h}")));
        let old = self.carry;
        let mut carry = Carry::default();
        let mut notes = Vec::new();
        if winner == attacker {
            self.map.regions[region].owner = attacker;
            notes.push(Note::Captured(region, attacker));
        } else {
            notes.push(Note::Held(region, winner));
        }
        carry.extra[winner.index()] = MOMENTUM;
        notes.push(Note::Momentum(winner));
        carry.fallen = old.fallen;
        for k in Kind::ALL.iter().copied().filter(|k| k.stats().hero) {
            let i = k.index();
            match b.units.iter().find(|u| u.kind == k) {
                None => carry.wounds[i] = old.wounds[i].saturating_sub(REST_HEAL),
                Some(u) => {
                    if u.side != k.native_side() && k.native_side() == Side::Heaven && !Carry::has(old.fallen, k) {
                        carry.fallen |= 1 << i;
                        notes.push(Note::Defected(k));
                    }
                    if !u.alive() {
                        if k.is_leader() {
                            carry.wounds[i] = LEADER_FALL_WOUND;
                            notes.push(Note::LeaderWounded(k, LEADER_FALL_WOUND));
                        } else {
                            carry.absent |= 1 << i;
                            notes.push(Note::Fell(k));
                        }
                    } else {
                        self.veterans |= 1 << i; // yara en çok canın yarısı: kimse sefere yarı ölü girmesin
                        let lost = k.stats().hp.saturating_sub(u.hp).saturating_sub(REST_HEAL).min(k.stats().hp / 2);
                        carry.wounds[i] = lost;
                        if lost > 0 {
                            notes.push(Note::Wounded(k, lost));
                        }
                    }
                }
            }
        }
        for side in [Side::Heaven, Side::Rebel] {
            let i = side.index();
            self.treasury[i] = self.treasury[i].saturating_add(1 + u8::from(winner == side) + u8::from(self.map.owned(side) >= 5));
        }
        self.truce = false;
        self.carry = carry;
        self.notes = notes;
        self.results.push(Clash { region, attacker, winner, reason });
        self.bonus = !self.bonus && winner == attacker && b.setup.region == 4;
        if !self.bonus {
            self.turn = attacker.other();
        }
        self.choice = false;
        self.pending = None;
        if self.ending().is_none() {
            self.pending = self.ai_choice();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::ai;

    fn play(setup: Setup) -> Battle {
        let mut b = Battle::new(setup);
        for _ in 0..400 {
            if b.winner.is_some() {
                break;
            }
            ai::play_turn(&mut b);
        }
        b
    }

    #[test]
    fn capital_spending_and_truce() {
        let mut c = Campaign::new(13);
        let s = Setup::default();
        let before = c.setup(s).unwrap();
        assert!(c.build(Side::Heaven, 2));
        assert!(!c.build(Side::Heaven, 1));
        assert_eq!(c.setup(s).unwrap().carry.extra[0], before.carry.extra[0] + 1);
        c.carry.wounds[0] = 3;
        c.truce = true;
        let deal = c.setup(s).unwrap();
        assert!(!deal.blood_moon);
        assert_eq!(deal.carry.extra, [0, 0]);
        assert_eq!(deal.carry.wounds[0], 0);
        assert_eq!(c.carry.wounds[0], 3);
    }
    #[test]
    fn maps_differ_per_seed_and_are_connected() {
        let mut shapes = std::collections::BTreeSet::new();
        for seed in 0..30 {
            let m = WorldMap::generate(seed);
            assert_eq!(m, WorldMap::generate(seed), "deterministik");
            let n = m.regions.len();
            assert!((8..=10).contains(&n), "tohum {seed}: {n} bölge");
            assert!(connected(&m.links, n), "tohum {seed} bağlı değil");
            assert_eq!(m.regions[m.capital(Side::Heaven)].owner, Side::Heaven);
            assert_eq!(m.regions[m.capital(Side::Rebel)].owner, Side::Rebel);
            assert!(!m.targets(Side::Rebel).is_empty());
            shapes.insert((n, m.links.clone()));
        }
        assert!(shapes.len() > 20, "haritalar birbirinden farklı olmalı");
    }

    #[test]
    fn campaign_runs_to_an_ending() {
        for seed in 0..6 {
            let mut c = Campaign::new(seed);
            let mut steps = 0;
            while let Some(setup) = c.setup(Setup::default()) {
                let b = play(setup);
                assert!(b.winner.is_some());
                c.record(&b);
                assert!(!Carry::has(c.carry.absent, Kind::Michael));
                steps += 1;
                assert!(steps <= MAX_STEPS);
            }
            assert!(c.ending().is_some());
        }
    }

    #[test]
    fn attacker_takes_region_and_fallen_angel_stays() {
        let mut c = Campaign::new(3);
        let target = c.pending.unwrap();
        assert_eq!(c.turn, Side::Rebel);
        let mut b = Battle::new(c.setup(Setup::default()).unwrap());
        b.winner = Some((Side::Rebel, WinReason::Throne));
        let doubter = b.units.iter_mut().find(|u| u.kind == Kind::Azazel || u.kind == Kind::Semyaza);
        let had = doubter.is_some();
        if let Some(a) = doubter {
            a.side = Side::Rebel;
        }
        c.record(&b);
        assert_eq!(c.map.regions[target].owner, Side::Rebel);
        if had {
            assert!(c.notes.iter().any(|n| matches!(n, Note::Defected(_))));
            assert!(c.carry.fallen != 0);
        }
        assert_eq!(c.turn, Side::Heaven);
        assert!(!c.choose(c.map.capital(Side::Heaven)), "kendi başkentine saldıramaz");
    }

    #[test]
    fn pass_bonus_does_not_chain_and_survivors_advance() {
        let mut c = Campaign::new(4);
        let mut b = Battle::new(c.setup(Setup::default()).unwrap());
        b.setup.region = 4;
        b.winner = Some((Side::Rebel, WinReason::LeaderFell));
        c.record(&b);
        assert!(c.bonus);
        assert_eq!(c.turn, Side::Rebel);
        assert!(Carry::has(c.veterans, Kind::Lucifer));
        assert!(!c.history.is_empty());
        if c.pending.is_some() {
            c.record(&b);
            assert!(!c.bonus);
            assert_eq!(c.turn, Side::Heaven);
        }
    }
    #[test]
    fn achievements_require_survival() {
        let mut c = Campaign::new(5);
        let i = c.map.capital(Side::Rebel);
        c.map.regions[i].owner = Side::Heaven;
        assert_eq!(c.achievement(), 1);
        c.lost = 1;
        assert_eq!(c.achievement(), 0);
        c.map.regions[i].owner = Side::Rebel;
        let j = c.map.capital(Side::Heaven);
        c.map.regions[j].owner = Side::Rebel;
        assert_eq!(c.achievement(), 2);
        c.lost = 3;
        assert_eq!(c.achievement(), 0);
    }
}
