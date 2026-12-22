//! Kayıt: savaşın kurulumu ve oynanan eylemler. Kurallar deterministik
//! olduğundan aynı kurulum ve aynı eylemler aynı savaşı (aynı zarları) verir;
//! yükleme eylemleri baştan oynatır. Biçim düz metin, satır satır.

use super::ai::Action;
use super::battle::{ArmySize, Battle, Carry, Front, Setup, WinReason};
use super::campaign::{Campaign, Clash};
use super::hex::Hex;
use super::units::{Kind, Side};

/// Sürüm 5 görevleri ve İkinci Çağ durumunu taşır. v4 okuma desteği korunur.
pub const MAGIC: &str = "eternal-war-kayit 5";

#[derive(Clone, Debug, PartialEq)]
pub struct SaveData {
    /// Menüdeki taraf seçimi (0 Göksel Ordu, 1 İsyan, 2 iki oyuncu, 3 izle).
    pub mode: u8,
    /// Menü ayarları (seferin sonraki cephelerinin temeli).
    pub base: Setup,
    pub campaign: Option<Campaign>,
    /// Süren savaş: kurulum ve o ana dek oynanan eylemler.
    pub battle: Option<(Setup, Vec<Action>)>,
}

fn side(i: usize) -> Side {
    if i == 1 { Side::Rebel } else { Side::Heaven }
}

pub fn setup_text(s: &Setup) -> String {
    let c = &s.carry;
    let mut out = format!(
        "{} {} {} {} {} {} {} {} {} {} {}",
        s.front.index(),
        s.size.index(),
        s.seed,
        s.blood_moon as u8,
        s.leader_rule as u8,
        s.max_rounds,
        c.extra[0],
        c.extra[1],
        c.fallen,
        c.absent,
        s.lords
    );
    for w in c.wounds {
        out.push_str(&format!(" {w}"));
    }
    out.push_str(&format!(" {} {} {}", s.level, s.region, s.veterans));
    out.push_str(&format!(" {} {}", s.mission as usize, s.path));
    out.push_str(&format!(" {}", s.fog as u8));
    out.push_str(&format!(" {} {} {} {} {}", s.chapter, s.renown[0], s.renown[1], s.rivals[0], s.rivals[1]));
    for n in s.draft {
        out.push_str(&format!(" {n}"));
    }
    // Karolar 1..935, teçhizat 1000+. Eski tekrarların birlik kimliklerini koru.
    if s.second_age() && !s.legacy_roster {
        out.push_str(" 998");
    }
    if s.morale {
        out.push_str(" 999");
    }
    for i in 0..Kind::COUNT {
        if s.schools[i] != 0 || s.gear[i] != 0 {
            out.push_str(&format!(" {}", 1000 + i * 16 + s.schools[i] as usize * 4 + s.gear[i] as usize));
        }
    }
    for (i, t) in s.tiles.iter().enumerate() {
        if *t > 0 {
            out.push_str(&format!(" {}", i * 8 + *t as usize));
        }
    }
    out
}

pub fn parse_setup(t: &str) -> Option<Setup> {
    let v: Vec<u64> = t.split_whitespace().map(|x| x.parse().ok()).collect::<Option<_>>()?;
    if v.len() != 14 + Kind::COUNT && !(30 + Kind::COUNT..=149 + 2 * Kind::COUNT).contains(&v.len()) {
        return None;
    }
    let mut wounds = [0u8; Kind::COUNT];
    for (i, w) in wounds.iter_mut().enumerate() {
        *w = v[11 + i] as u8;
    }
    let i = 11 + Kind::COUNT;
    let mut schools = [0; Kind::COUNT];
    let mut gear = schools;
    let mut draft = [0; 8];
    let mut tiles = [0; 117];
    let mut morale = false;
    let mut age_roster = false;
    if v.len() > i + 3 {
        for (n, value) in draft.iter_mut().zip(&v[i + 11..]) {
            *n = u8::try_from(*value).ok()?;
        }
        for code in &v[i + 19..] {
            if *code == 998 {
                age_roster = true;
                continue;
            }
            if *code == 999 {
                morale = true;
                continue;
            }
            if *code >= 1000 {
                let n = usize::try_from(code - 1000).ok()?;
                *schools.get_mut(n / 16)? = ((n % 16) / 4) as u8;
                gear[n / 16] = (n % 4) as u8;
                continue;
            }
            let t = (code % 8) as u8;
            if t == 0 || t == 3 {
                return None;
            }
            *tiles.get_mut(usize::try_from(code / 8).ok()?)? = t;
        }
    }
    let val = |k: usize| v.get(i + k).copied().unwrap_or_default();
    let mut s = Setup {
        legacy_roster: false,
        morale,
        schools,
        gear,
        chapter: val(6).min(6) as u8,
        renown: [val(7) as u8, val(8) as u8],
        rivals: [val(9) as u32, val(10) as u32],
        draft,
        tiles,
        fog: v.get(i + 5) == Some(&1),
        mission: *super::orders::Mission::ALL.get(*v.get(i + 3).unwrap_or(&0) as usize)?,
        path: v.get(i + 4).copied().unwrap_or(0).min(6) as u8,
        level: v[i].min(2) as u8,
        region: v[i + 1].min(4) as u8,
        veterans: v[i + 2] as u32,
        front: *Front::ALL.get(v[0] as usize)?,
        size: *ArmySize::ALL.get(v[1] as usize)?,
        seed: v[2],
        blood_moon: v[3] != 0,
        leader_rule: v[4] != 0,
        max_rounds: v[5] as u32,
        carry: Carry {
            extra: [v[6] as u8, v[7] as u8],
            fallen: v[8] as u32,
            absent: v[9] as u32,
            wounds,
        },
        lords: v[10] as u8,
    };
    s.legacy_roster = s.second_age() && !age_roster;
    (s.budget(0) >= 0 && s.budget(1) >= 0).then_some(s)
}

impl SaveData {
    pub fn to_text(&self) -> String {
        let mut out = format!("{MAGIC}\nmode {}\nbase {}\n", self.mode, setup_text(&self.base));
        if let Some(c) = &self.campaign {
            out.push_str(&format!("campaign {}\n", c.seed));
            out.push_str(&format!(
                "cities {} {} {} {} {}\n",
                c.treasury[0], c.treasury[1], c.buildings[0], c.buildings[1], c.truce as u8
            ));
            out.push_str(&format!(
                "carry {}\n",
                setup_text(&Setup {
                    carry: c.carry,
                    ..self.base
                })
            ));
            out.push_str(&format!("turn {}\n", c.turn.index()));
            out.push_str(&format!("pending {}\n", c.pending.map(|p| p as i64).unwrap_or(-1)));
            let owners: String = c.map.regions.iter().map(|r| if r.owner == Side::Rebel { '1' } else { '0' }).collect();
            out.push_str(&format!("owners {owners}\n"));
            out.push_str(&format!("progress {} {} {} {}\n", c.veterans, c.choice as u8, c.bonus as u8, c.lost));
            for line in &c.history {
                out.push_str(&format!("history {line}\n"));
            }
            for r in &c.results {
                out.push_str(&format!(
                    "result {} {} {} {}\n",
                    r.region,
                    r.attacker.index(),
                    r.winner.index(),
                    r.reason.index()
                ));
            }
        }
        if let Some((setup, acts)) = &self.battle {
            out.push_str(&format!("battle {}\n", setup_text(setup)));
            for a in acts {
                out.push_str(&match a {
                    Action::Deploy { unit, to } => format!("p {unit} {} {}\n", to.q, to.r),
                    Action::Skill { unit, to } => format!("s {unit} {} {}\n", to.q, to.r),
                    Action::Move { unit, to } => format!("m {unit} {} {}\n", to.q, to.r),
                    Action::Attack { unit, target } => format!("a {unit} {target}\n"),
                    Action::Command { unit, target } => format!("c {unit} {target}\n"),
                    Action::Bless(id) => format!("b {id}\n"),
                    Action::EndTurn => "e\n".into(),
                });
            }
        }
        out
    }

    pub fn from_text(text: &str) -> Option<SaveData> {
        let mut lines = text.lines();
        if !matches!(lines.next()?, MAGIC | "eternal-war-kayit 4") {
            return None;
        }
        let mut data = SaveData {
            mode: 0,
            base: Setup::default(),
            campaign: None,
            battle: None,
        };
        for line in lines {
            let (key, rest) = line.split_once(' ').unwrap_or((line, ""));
            let nums = || rest.split_whitespace().map(|x| x.parse::<i64>().ok()).collect::<Option<Vec<_>>>();
            match key {
                "mode" => data.mode = rest.trim().parse().ok()?,
                "base" => data.base = parse_setup(rest)?,
                "campaign" => data.campaign = Some(Campaign::new(rest.trim().parse().ok()?)),
                "cities" => {
                    let city = rest.split_whitespace().map(str::parse::<u8>).collect::<Result<Vec<_>, _>>().ok()?;
                    let [a, b, x @ 0..=7, y @ 0..=7, t @ 0..=1] = city[..] else {
                        return None;
                    };
                    let c = data.campaign.as_mut()?;
                    c.treasury = [a, b];
                    c.buildings = [x, y];
                    c.truce = t != 0;
                }
                "carry" => data.campaign.as_mut()?.carry = parse_setup(rest)?.carry,
                "turn" => data.campaign.as_mut()?.turn = side(rest.trim().parse().ok()?),
                "pending" => {
                    let p: i64 = rest.trim().parse().ok()?;
                    data.campaign.as_mut()?.pending = (p >= 0).then_some(p as usize);
                }
                "owners" => {
                    let c = data.campaign.as_mut()?;
                    let o = rest.trim();
                    if o.len() != c.map.regions.len() {
                        return None;
                    }
                    for (r, ch) in c.map.regions.iter_mut().zip(o.chars()) {
                        r.owner = if ch == '1' { Side::Rebel } else { Side::Heaven };
                    }
                }
                "progress" => {
                    let v = nums()?;
                    let c = data.campaign.as_mut()?;
                    c.veterans = *v.first()? as u32;
                    c.choice = *v.get(1)? != 0;
                    c.bonus = *v.get(2)? != 0;
                    c.lost = *v.get(3)? as u8;
                }
                "history" => {
                    data.campaign.as_mut()?.history.push(rest.to_string());
                }
                "result" => {
                    let v = nums()?;
                    let r = Clash {
                        region: *v.first()? as usize,
                        attacker: side(*v.get(1)? as usize),
                        winner: side(*v.get(2)? as usize),
                        reason: *WinReason::ALL.get(*v.get(3)? as usize)?,
                    };
                    data.campaign.as_mut()?.results.push(r);
                }
                "battle" => data.battle = Some((parse_setup(rest)?, Vec::new())),
                "p" | "s" | "m" => {
                    let v = nums()?;
                    let to = Hex::new(*v.get(1)? as i32, *v.get(2)? as i32);
                    data.battle.as_mut()?.1.push(if key == "p" {
                        Action::Deploy {
                            unit: *v.first()? as u32,
                            to,
                        }
                    } else if key == "s" {
                        Action::Skill {
                            unit: *v.first()? as u32,
                            to,
                        }
                    } else {
                        Action::Move {
                            unit: *v.first()? as u32,
                            to,
                        }
                    });
                }
                "a" => {
                    let v = nums()?;
                    data.battle.as_mut()?.1.push(Action::Attack {
                        unit: *v.first()? as u32,
                        target: *v.get(1)? as u32,
                    });
                }
                "c" => {
                    let v = nums()?;
                    data.battle.as_mut()?.1.push(Action::Command {
                        unit: *v.first()? as u32,
                        target: *v.get(1)? as u32,
                    });
                }
                "e" => data.battle.as_mut()?.1.push(Action::EndTurn),
                "b" => data.battle.as_mut()?.1.push(Action::Bless(rest.trim().parse().ok()?)),
                "" => {}
                _ => return None,
            }
        }
        if let Some(c) = &data.campaign
            && (c.pending.is_some_and(|i| i >= c.map.regions.len()) || c.results.iter().any(|r| r.region >= c.map.regions.len()))
        {
            return None;
        }
        Some(data)
    }
}

/// Eylemi kurallara uygular; geçersizse `false`.
pub fn apply(b: &mut Battle, a: Action) -> bool {
    if b.winner.is_some() {
        return false;
    }
    match a {
        Action::Command { unit, target } => b.command(unit, target),
        Action::Bless(id) => b.bless(id),
        Action::Deploy { unit, to } => b.deploy(unit, to),
        Action::Skill { unit, to } => b.cast(unit, to),
        Action::Move { unit, to } => b.move_unit(unit, to).is_some(),
        Action::Attack { unit, target } => b.attack(unit, target).is_some(),
        Action::EndTurn => {
            b.end_turn();
            true
        }
    }
}

/// Kurulumdan başlayıp eylemleri sırayla oynatır.
pub fn replay(setup: Setup, acts: &[Action]) -> Option<Battle> {
    let mut b = Battle::new(setup);
    for a in acts {
        if !apply(&mut b, *a) {
            return None;
        }
    }
    b.drain_events();
    Some(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::ai;

    #[test]
    fn blessing_has_a_round_limit_and_replays() {
        let setup = Setup {
            mission: super::super::orders::Mission::Oracle,
            ..Default::default()
        };
        let mut b = Battle::new(setup);
        let id = b.units[0].id;
        assert!(!b.bless(u32::MAX));
        assert!(b.bless(id));
        assert!(!b.bless(id));
        let data = SaveData {
            mode: 3,
            base: setup,
            campaign: None,
            battle: Some((setup, vec![Action::Bless(id)])),
        };
        let (s, acts) = SaveData::from_text(&data.to_text()).unwrap().battle.unwrap();
        let mut restored = replay(s, &acts).unwrap();
        assert_eq!(restored.shield, Some(id));
        assert!(!restored.bless(id));
        restored.end_turn();
        restored.end_turn();
        assert!(restored.bless(id));
        assert!(!Battle::new(Setup::default()).bless(id));
    }

    #[test]
    fn replay_reproduces_the_battle_exactly() {
        let setup = Setup {
            seed: 77,
            front: Front::BloodLakes,
            ..Setup::default()
        };
        let mut b = Battle::new(setup);
        let mut acts = Vec::new();
        for _ in 0..120 {
            if b.winner.is_some() {
                break;
            }
            let a = ai::next_action(&b);
            assert!(apply(&mut b, a));
            acts.push(a);
        }
        let mut camp = Campaign::new(5);
        camp.results.push(Clash {
            region: 2,
            attacker: Side::Rebel,
            winner: Side::Rebel,
            reason: WinReason::Throne,
        });
        camp.map.regions[2].owner = Side::Rebel;
        camp.turn = Side::Heaven;
        camp.pending = camp.ai_choice();
        camp.choice = true;
        camp.treasury = [7, 5];
        camp.buildings = [1, 6];
        camp.truce = true;
        camp.bonus = true;
        camp.veterans = 12;
        camp.lost = 2;
        camp.history.push("x 2 4 99".into());
        camp.carry.fallen = 1 << 7;
        camp.carry.wounds[3] = 2;
        let data = SaveData {
            mode: 1,
            base: setup,
            campaign: Some(camp),
            battle: Some((setup, acts.clone())),
        };
        let back = SaveData::from_text(&data.to_text()).expect("kayıt okunmalı");
        assert_eq!(back.to_text(), data.to_text());
        let (bc, dc) = (back.campaign.as_ref().unwrap(), data.campaign.as_ref().unwrap());
        assert_eq!(bc.map, dc.map);
        assert_eq!((bc.treasury, bc.buildings, bc.truce), ([7, 5], [1, 6], true));
        assert_eq!((bc.turn, bc.pending, &bc.results), (dc.turn, dc.pending, &dc.results));
        let r = replay(setup, &back.battle.unwrap().1).expect("yeniden oynanmalı");
        assert_eq!(r.round, b.round);
        assert_eq!(r.active, b.active);
        assert_eq!(r.winner, b.winner);
        assert_eq!(r.rng, b.rng);
        for (x, y) in r.units.iter().zip(&b.units) {
            assert_eq!((x.id, x.hp, x.hex, x.side), (y.id, y.hp, y.hex, y.side));
        }
    }

    #[test]
    fn opening_replays_deployment_and_skill_lock() {
        let setup = Setup::default();
        let battle = Battle::new(setup);
        let unit = battle.alive(Side::Heaven).find(|u| u.kind == Kind::Michael).unwrap().id;
        let to = *battle.map.keys().find(|h| h.to_offset().0 == 0 && battle.unit_at(**h).is_none()).unwrap();
        let acts = vec![Action::Deploy { unit, to }, Action::Skill { unit, to }];
        let data = SaveData {
            mode: 2,
            base: setup,
            campaign: None,
            battle: Some((setup, acts)),
        };
        let (s, a) = SaveData::from_text(&data.to_text()).unwrap().battle.unwrap();
        let mut restored = replay(s, &a).unwrap();
        assert_eq!(restored.shield, Some(unit));
        assert_eq!(restored.unit(unit).unwrap().hex, to);
        assert!(restored.used);
        assert!(!restored.cast(unit, to));
    }

    #[test]
    fn broken_save_is_rejected() {
        assert!(SaveData::from_text("rastgele").is_none());
        assert!(SaveData::from_text(&format!("{MAGIC}\nbase 1 2 3\n")).is_none());
    }
}
