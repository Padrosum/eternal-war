//! Birinci Çağ seferi: dört cephe sırayla oynanır; her cephenin sonucu
//! sonrakine taşınır. Kazanan sonraki cephede iki ek birlikle başlar, düşen
//! komutan bir cephe yetişemez, yaralı komutan eksik canla gelir (cepheler
//! arası 2 can iyileşir), isyana geçen melek bir daha dönmez.
//!
//! Son: Göksel Ordu üç cephe ve üstü kazanırsa "Düşüş" (Lucifer sürülür),
//! ikide ikide "Sonsuz Savaş", isyan üç ve üstü kazanırsa "Gökler Bölündü".

use super::battle::{Battle, Carry, Front, Setup, WinReason};
use super::units::{Kind, Side};

/// Cepheler arası iyileşme.
pub const REST_HEAL: u8 = 2;
/// Kazananın sonraki cephedeki ek düz birliği.
pub const MOMENTUM: u8 = 2;
/// Düşen önder (Michael, Lucifer) sonraki cepheye bu kadar yaralı gelir.
pub const LEADER_FALL_WOUND: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    /// Komutan düştü; sonraki cepheye yetişemez.
    Fell(Kind),
    /// Önder düştü ama geri döner, yaralı.
    LeaderWounded(Kind, u8),
    /// Komutan yaralı, sonraki cephede eksik canla.
    Wounded(Kind, u8),
    /// Melek isyana geçti.
    Defected(Kind),
    /// Bu tarafa sonraki cephede ek birlik.
    Momentum(Side),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// Göksel Ordu ezici: Lucifer ve isyancılar Gölge Kıyısı'na sürüldü.
    Fall,
    /// Kimse üstün gelemedi.
    Eternal,
    /// İsyan ezici: gökler ikiye bölündü.
    Divided,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Campaign {
    pub seed: u64,
    pub results: Vec<(Front, Side, WinReason)>,
    pub carry: Carry,
    /// Son cepheden sonra olanlar (sefer ekranında).
    pub notes: Vec<Note>,
}

impl Campaign {
    pub fn new(seed: u64) -> Campaign {
        Campaign { seed, results: Vec::new(), carry: Carry::default(), notes: Vec::new() }
    }

    pub fn next_front(&self) -> Option<Front> {
        Front::ALL.get(self.results.len()).copied()
    }

    /// Sıradaki cephenin kurulumu: menünün ayarları, cephe, tohum ve taşınanlar.
    pub fn setup(&self, base: Setup) -> Option<Setup> {
        let front = self.next_front()?;
        let seed = self.seed.wrapping_mul(31).wrapping_add(front.index() as u64 * 7919) % 100_000;
        Some(Setup { front, seed, carry: self.carry, ..base })
    }

    pub fn wins(&self, side: Side) -> usize {
        self.results.iter().filter(|r| r.1 == side).count()
    }

    pub fn ending(&self) -> Option<Ending> {
        if self.next_front().is_some() {
            return None;
        }
        Some(match self.wins(Side::Heaven) {
            3.. => Ending::Fall,
            2 => Ending::Eternal,
            _ => Ending::Divided,
        })
    }

    /// Biten savaşı kaydeder ve sonraki cepheye taşınacakları hesaplar.
    pub fn record(&mut self, b: &Battle) {
        let Some((winner, reason)) = b.winner else { return };
        let old = self.carry;
        let mut carry = Carry::default();
        let mut notes = Vec::new();
        carry.extra[winner.index()] = MOMENTUM;
        notes.push(Note::Momentum(winner));
        carry.fallen = old.fallen;
        for k in Kind::ALL.iter().copied().filter(|k| k.stats().hero) {
            let i = k.index();
            let unit = b.units.iter().find(|u| u.kind == k);
            match unit {
                None => {
                    // savaşta yoktu: dinlendi
                    carry.wounds[i] = old.wounds[i].saturating_sub(REST_HEAL);
                }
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
                        // yara en çok canın yarısı: kimse sefere yarı ölü girmesin
                        let lost = k.stats().hp.saturating_sub(u.hp).saturating_sub(REST_HEAL).min(k.stats().hp / 2);
                        carry.wounds[i] = lost;
                        if lost > 0 {
                            notes.push(Note::Wounded(k, lost));
                        }
                    }
                }
            }
        }
        self.carry = carry;
        self.notes = notes;
        self.results.push((b.setup.front, winner, reason));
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
    fn campaign_runs_four_fronts_to_an_ending() {
        for seed in 0..6 {
            let mut c = Campaign::new(seed);
            while let Some(setup) = c.setup(Setup::default()) {
                let b = play(setup);
                assert!(b.winner.is_some());
                c.record(&b);
                // bir komutan hem yok hem isyancı olabilir ama Michael hep gelir
                assert!(!Carry::has(c.carry.absent, Kind::Michael));
            }
            assert_eq!(c.results.len(), 4);
            assert!(c.ending().is_some());
        }
    }

    #[test]
    fn fallen_angel_stays_with_the_rebels() {
        let mut c = Campaign::new(3);
        let mut b = Battle::new(c.setup(Setup::default()).unwrap());
        let id = b.units.iter().find(|u| u.kind == Kind::Azazel).unwrap().id;
        b.units.iter_mut().find(|u| u.id == id).unwrap().side = Side::Rebel;
        b.winner = Some((Side::Rebel, WinReason::Throne));
        c.record(&b);
        assert!(c.notes.contains(&Note::Defected(Kind::Azazel)));
        assert!(c.notes.contains(&Note::Momentum(Side::Rebel)));
        let next = Battle::new(c.setup(Setup::default()).unwrap());
        assert_eq!(next.setup.front, Front::Garden);
        if let Some(a) = next.units.iter().find(|u| u.kind == Kind::Azazel) {
            assert_eq!(a.side, Side::Rebel);
        }
    }
}
