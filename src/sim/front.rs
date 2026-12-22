//! Cepheler: her biri kendi arazi karışımıyla rastgele (tohumlu) bir ada
//! haritası ve lore'a göre komutanlar. Göksel Ordu batıdan, isyan doğudan.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::battle::{ArmySize, Battle, Carry, Front};
use super::hex::Hex;
use super::rng::Pcg32;
use super::units::{Kind, Side, Terrain};

pub const COLS: i32 = 13;
pub const ROWS: i32 = 9;
const DEPLOY: i32 = 3;

/// (bulut, mermer, bahçe, sütun, kan, gölge, boşluk) ağırlıkları; gölge
/// doğuya, mermer batıya doğru artar.
fn weights(front: Front, col: i32) -> [u32; 7] {
    let east = col as u32 * 10 / (COLS as u32 - 1); // 0..10
    let west = 10 - east;
    match front {
        Front::Council => [20, 30 + west * 2, 4, 10, 3, 2 + east, 6],
        Front::Garden => [22, 8, 34, 4, 4, 1 + east, 8],
        Front::BloodLakes => [24, 8, 4, 4, 26, 4 + east, 6],
        Front::ShadowShore => [16, 6 + west * 2, 2, 6 + west, 6, 4 + east * 4, 12],
    }
}

const PICK: [Option<Terrain>; 7] = [
    Some(Terrain::Cloud),
    Some(Terrain::Marble),
    Some(Terrain::Garden),
    Some(Terrain::Pillars),
    Some(Terrain::Blood),
    Some(Terrain::Shadow),
    None,
];

fn pick(rng: &mut Pcg32, w: [u32; 7]) -> Option<Terrain> {
    let total: u32 = w.iter().sum();
    let mut x = rng.below(total);
    for (i, k) in w.iter().enumerate() {
        if x < *k {
            return PICK[i];
        }
        x -= k;
    }
    PICK[0]
}

pub fn generate(front: Front, rng: &mut Pcg32) -> (i32, i32, BTreeMap<Hex, Terrain>) {
    let mut cells: BTreeMap<Hex, Option<Terrain>> = BTreeMap::new();
    for r in 0..ROWS {
        for c in 0..COLS {
            let mut t = pick(rng, weights(front, c));
            if !(DEPLOY..COLS - DEPLOY).contains(&c) && t.is_none() {
                t = Some(Terrain::Cloud);
            }
            cells.insert(Hex::from_offset(c, r), t);
        }
    }
    // kümelenme: komşuların çoğunluğu öbür türdeyse ona dön (yarı olasılıkla)
    let snapshot = cells.clone();
    for (h, t) in cells.iter_mut() {
        let mut counts: BTreeMap<u8, u8> = BTreeMap::new();
        for n in h.neighbors() {
            if let Some(Some(nt)) = snapshot.get(&n) {
                *counts.entry(*nt as u8).or_default() += 1;
            }
        }
        if let Some((best, k)) = counts.iter().max_by_key(|(_, k)| **k)
            && *k >= 3
            && t.is_some()
            && rng.chance(0.5)
        {
            *t = Some(Terrain::ALL[*best as usize]);
        }
    }
    if front == Front::Council {
        let centre = Hex::from_offset(COLS / 2, ROWS / 2);
        cells.insert(centre, Some(Terrain::Throne));
        for n in centre.neighbors() {
            cells.insert(n, Some(Terrain::Marble));
        }
    }
    let mut map: BTreeMap<Hex, Terrain> = cells.iter().filter_map(|(h, t)| t.map(|t| (*h, t))).collect();
    // bağlılık: kopuk ada kalmasın; boşlukları bulutla doldurarak birleştir
    loop {
        let start = Hex::from_offset(0, ROWS / 2);
        let seen = flood(&map, start);
        if seen.len() == map.len() {
            break;
        }
        // erişilemeyen bir karoya bitişik boşlukları doldur
        let lost: Vec<Hex> = map.keys().filter(|h| !seen.contains(h)).copied().collect();
        let mut filled = false;
        for h in &lost {
            for n in h.neighbors() {
                if cells.contains_key(&n) && !map.contains_key(&n) {
                    map.insert(n, Terrain::Cloud);
                    filled = true;
                }
            }
        }
        if !filled {
            break;
        }
    }
    (COLS, ROWS, map)
}

fn flood(map: &BTreeMap<Hex, Terrain>, start: Hex) -> BTreeSet<Hex> {
    let mut seen = BTreeSet::new();
    let mut q = VecDeque::from([start]);
    seen.insert(start);
    while let Some(h) = q.pop_front() {
        for n in h.neighbors() {
            if map.contains_key(&n) && seen.insert(n) {
                q.push_back(n);
            }
        }
    }
    seen
}

pub fn heroes(front: Front) -> &'static [Kind] {
    match front {
        Front::Council => &[Kind::Michael, Kind::Gabriel, Kind::Azazel, Kind::Semyaza],
        Front::Garden => &[Kind::Michael, Kind::Raphael, Kind::Semyaza],
        Front::BloodLakes => &[Kind::Michael, Kind::Uriel, Kind::Azrael, Kind::Azazel],
        Front::ShadowShore => &[Kind::Michael, Kind::Gabriel, Kind::Raphael, Kind::Azrael],
    }
}

/// İsyanın Göksel Ordu'dan fazla düz birliği: yapay zekâ kendine karşı
/// oynarken cepheleri dengeleyen değer (`cargo test --release denge -- --ignored`).
pub fn rebel_extra(front: Front) -> usize {
    match front {
        Front::Council => 5,
        Front::Garden => 4,
        Front::BloodLakes => 6,
        Front::ShadowShore => 5,
    }
}

/// Savaştaki efendiler: kurulumdaki maske, boşsa tohumdan iki efendi.
pub fn lords(setup: &super::battle::Setup) -> Vec<Kind> {
    if setup.lords != 0 {
        return Kind::LORDS
            .iter()
            .enumerate()
            .filter(|(i, _)| setup.lords & (1 << i) != 0)
            .map(|(_, k)| *k)
            .collect();
    }
    let mut rng = Pcg32::new(setup.seed ^ 0x10_4d5);
    let a = rng.below(7) as usize;
    let b = (a + 1 + rng.below(6) as usize) % 7;
    vec![Kind::LORDS[a], Kind::LORDS[b]]
}

/// Bir efendinin maskedeki biti.
pub fn lord_bit(k: Kind) -> u8 {
    Kind::LORDS.iter().position(|l| *l == k).map(|i| 1u8 << i).unwrap_or(0)
}

pub fn regulars(size: ArmySize) -> usize {
    match size {
        ArmySize::Small => 4,
        ArmySize::Medium => 7,
        ArmySize::Large => 10,
    }
}

/// Bir efendinin yerini aldığı düz birlik sayısı (denge).
pub const LORD_COST: usize = 2;

const HEAVEN_LINE: [Kind; 4] = [Kind::Guard, Kind::Archer, Kind::Sentinel, Kind::Seraph];
const REBEL_LINE: [Kind; 6] = [Kind::RedDemon, Kind::Imp, Kind::Hooded, Kind::Fallen, Kind::EyeBeast, Kind::Imp];

impl super::battle::Setup {
    pub fn rebel_leader(&self) -> Kind {
        if self.legacy_roster || !self.second_age() {
            Kind::Lucifer
        } else if self.chapter >= 4 {
            Kind::Baal
        } else {
            Kind::Semyaza
        }
    }

    pub fn is_leader(&self, kind: Kind) -> bool {
        kind == Kind::Michael || kind == self.rebel_leader()
    }
}

pub fn deploy(b: &mut Battle) {
    let n = regulars(b.setup.size);
    let carry = b.setup.carry;
    let here = |k: &Kind| !Carry::has(carry.absent, *k);
    let leader = b.setup.rebel_leader();
    let (angels, allies, ranks): (&[Kind], Vec<Kind>, &[Kind]) = match leader {
        Kind::Semyaza => (
            &[Kind::Michael, Kind::Raphael, Kind::Azazel],
            vec![Kind::Satan],
            &[Kind::RedDemon, Kind::Fallen, Kind::Hooded, Kind::Fallen],
        ),
        Kind::Baal => (
            &[Kind::Michael, Kind::Gabriel, Kind::Uriel],
            vec![Kind::Mammon, Kind::Astaroth],
            &[Kind::Imp, Kind::RedDemon, Kind::Imp, Kind::EyeBeast],
        ),
        _ => (heroes(b.setup.front), lords(&b.setup), &REBEL_LINE),
    };
    let mut heaven: Vec<Kind> = angels
        .iter()
        .copied()
        .filter(|k| here(k) && !Carry::has(carry.fallen, *k))
        .collect();
    heaven.extend((0..n + carry.extra[0] as usize).map(|i| HEAVEN_LINE[i % HEAVEN_LINE.len()]));
    // Yalnız bu çağda sahneye çıkan düşmüş melekleri getir; lideri iki kez ekleme.
    let mut rebel = vec![leader];
    rebel.extend(Kind::ALL.iter().copied().filter(|k| {
        *k != leader && (leader == Kind::Lucifer || angels.contains(k)) && Carry::has(carry.fallen, *k) && here(k)
    }));
    let lords: Vec<Kind> = allies.into_iter().filter(here).collect();
    let line = (n + rebel_extra(b.setup.front) + carry.extra[1] as usize).saturating_sub(lords.len() * LORD_COST);
    rebel.extend(lords);
    rebel.extend((0..line).map(|i| ranks[i % ranks.len()]));
    if b.setup.chapter >= 4 {
        for k in &mut heaven {
            *k = match *k {
                Kind::Sentinel => Kind::Guard,
                Kind::Seraph => Kind::Archer,
                other => other,
            };
        }
        for k in &mut rebel {
            if matches!(*k, Kind::Fallen | Kind::Hooded) {
                *k = Kind::Imp;
            }
        }
    }
    for (side, army, anchor_col) in [(Side::Heaven, heaven, 1), (Side::Rebel, rebel, COLS - 2)] {
        let anchor = Hex::from_offset(anchor_col, ROWS / 2);
        let mut spots: Vec<Hex> = b
            .map
            .keys()
            .filter(|h| {
                let (c, _) = h.to_offset();
                if side == Side::Heaven { c < DEPLOY } else { c >= COLS - DEPLOY }
            })
            .copied()
            .collect();
        spots.sort_by_key(|h| (h.distance(anchor), h.r, h.q));
        // komutanlar ortada, ön safta yakın dövüşçüler (sıralama zaten merkezden)
        let mut army = army;
        let shop = if side == Side::Heaven {
            HEAVEN_LINE
        } else {
            [Kind::RedDemon, Kind::Imp, Kind::Fallen, Kind::EyeBeast]
        };
        let order = &b.setup.draft[side.index() * 4..side.index() * 4 + 4];
        if order.iter().any(|n| *n != 0) {
            army.retain(|k| k.stats().hero);
            for (k, n) in shop.into_iter().zip(order) {
                army.extend(std::iter::repeat_n(k, *n as usize));
            }
        }
        // mecliste taht Göksel Ordu'nun elinde başlar: bir muhafız tahtın başında
        if side == Side::Heaven
            && let Some(t) = b.throne()
            && let Some(i) = army.iter().position(|k| *k == Kind::Sentinel)
        {
            b.add_unit(army.remove(i), side, t);
        }
        // komutan en arka sütunun ortasında
        let back = Hex::from_offset(if side == Side::Heaven { 0 } else { COLS - 1 }, ROWS / 2);
        if let Some(i) = army.iter().position(|k| b.setup.is_leader(*k))
            && let Some(j) = spots.iter().position(|h| *h == back)
        {
            b.add_unit(army.remove(i), side, spots.remove(j));
        }
        for (kind, at) in army.into_iter().zip(spots) {
            b.add_unit(kind, side, at);
        }
    }
    // yaralar: komutan en az 1 canla gelir
    for u in &mut b.units {
        let w = carry.wounds[u.kind.index()];
        if w > 0 && u.kind.stats().hero {
            u.hp = u.hp.saturating_sub(w).max(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::battle::Setup;

    #[test]
    fn maps_are_connected_and_deterministic() {
        for front in Front::ALL {
            for seed in 0..20 {
                let a = Battle::new(Setup {
                    front,
                    seed,
                    ..Setup::default()
                });
                let b = Battle::new(Setup {
                    front,
                    seed,
                    ..Setup::default()
                });
                assert_eq!(a.map, b.map);
                let start = *a.map.keys().next().unwrap();
                assert_eq!(flood(&a.map, start).len(), a.map.len(), "{front:?} {seed}");
                assert_eq!(a.throne().is_some(), front == Front::Council);
            }
        }
    }

    #[test]
    fn armies_deploy_on_land_without_overlap() {
        for front in Front::ALL {
            for size in [ArmySize::Small, ArmySize::Medium, ArmySize::Large] {
                let b = Battle::new(Setup {
                    front,
                    size,
                    seed: 9,
                    ..Setup::default()
                });
                let mut seen = BTreeSet::new();
                for u in &b.units {
                    assert!(b.map.contains_key(&u.hex));
                    assert!(seen.insert(u.hex), "üst üste birlik");
                }
                assert_eq!(b.alive(Side::Heaven).count(), heroes(front).len() + regulars(size));
                assert!(b.alive(Side::Rebel).any(|u| u.kind == Kind::Lucifer));
            }
        }
    }

    #[test]
    fn carry_moves_fallen_angels_and_applies_wounds() {
        let mut carry = Carry {
            extra: [0, 2],
            ..Carry::default()
        };
        carry.fallen |= 1 << Kind::Azazel.index();
        carry.absent |= 1 << Kind::Gabriel.index();
        carry.wounds[Kind::Michael.index()] = 3;
        let b = Battle::new(Setup {
            front: Front::Council,
            carry,
            ..Setup::default()
        });
        let az = b.units.iter().find(|u| u.kind == Kind::Azazel).unwrap();
        assert_eq!(az.side, Side::Rebel);
        assert!(!b.units.iter().any(|u| u.kind == Kind::Gabriel));
        assert_eq!(b.units.iter().find(|u| u.kind == Kind::Michael).unwrap().hp, Kind::Michael.stats().hp - 3);
        let plain = Battle::new(Setup {
            front: Front::Council,
            ..Setup::default()
        });
        assert_eq!(b.alive(Side::Rebel).count(), plain.alive(Side::Rebel).count() + 3);
        assert_eq!(plain.units.iter().filter(|u| u.kind.is_lord()).count(), 2);
        let chosen = Battle::new(Setup {
            lords: lord_bit(Kind::Satan) | lord_bit(Kind::Mammon),
            ..Setup::default()
        });
        let mut lords: Vec<Kind> = chosen.units.iter().filter(|u| u.kind.is_lord()).map(|u| u.kind).collect();
        lords.sort_by_key(|k| k.index());
        assert_eq!(lords, vec![Kind::Mammon, Kind::Satan]);
    }
}
