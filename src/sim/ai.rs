//! Açgözlü yapay zekâ: her çağrıda tek bir eylem döndürür (oyun her eylemi
//! canlandırabilsin diye). Önce en iyi saldırıyı (gerekirse yürüyüp),
//! yoksa düşmana/tahta doğru ilerleyişi seçer; iş kalmayınca turu bitirir.

use super::battle::{Battle, Unit};
use super::hex::{Hex, SQRT3};
use super::units::{Ability, Side};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Bless(u32),
    Command { unit: u32, target: u32 },
    Deploy { unit: u32, to: Hex },
    Skill { unit: u32, to: Hex },
    Move { unit: u32, to: Hex },
    Attack { unit: u32, target: u32 },
    EndTurn,
}

fn positions(b: &Battle, u: &Unit) -> Vec<Hex> {
    let mut out = vec![u.hex];
    if !u.moved {
        out.extend(b.reachable(u.id).keys().copied());
    }
    out
}

fn exposure(b: &Battle, side: Side, at: Hex, except: u32) -> usize {
    at.neighbors()
        .iter()
        .filter(|n| b.unit_at(**n).is_some_and(|o| o.side != side && o.id != except))
        .count()
}

fn attack_score(b: &Battle, u: &Unit, at: Hex, e: &Unit) -> f32 {
    let mut moved = u.clone();
    moved.hex = at;
    let exp = b.expected_damage(&moved, e, at);
    if b.setup.level == 0 {
        return 10. - at.distance(e.hex) as f32;
    }
    let kill = exp >= e.hp as f32 - 0.25;
    let s = e.kind.stats();
    let mut score = exp * 10.0 + if kill { 25.0 } else { 0.0 };
    if s.hero {
        score += 8.0;
    }
    if b.setup.is_leader(e.kind) {
        score += 12.0;
    }
    let melee = at.distance(e.hex) <= 1;
    if melee && !kill {
        let counter = s.atk.saturating_sub(1).max(1) as f32 * 0.5 - u.kind.stats().def as f32 / 3.0;
        score -= counter.max(0.0) * 6.0;
    }
    score -= exposure(b, u.side, at, e.id) as f32 * 3.0;
    if let Some(t) = b.map.get(&at) {
        score += t.def_bonus() as f32 * 2.0;
    }
    if b.setup.is_leader(u.kind) && !kill {
        score -= 10.0;
    }
    if u.kind.stats().range > 1 && melee {
        score -= 6.0;
    }
    score
}

/// Birliğin yürümek istediği yer: taht (yakınsa ya da tutuluyorsa), yoksa en yakın düşman.
fn goal(b: &Battle, u: &Unit) -> Option<Hex> {
    if let Some(h) = b.order_goal(u.id) {
        return Some(h);
    }
    let enemy = b
        .alive(u.side.other())
        .filter(|e| b.visible(u.side, e))
        .min_by_key(|e| (e.hex.distance(u.hex), e.id))
        .map(|e| e.hex);
    if let Some(t) = b.throne()
        && !b.setup.is_leader(u.kind)
        && b.unit_at(t).is_none_or(|o| o.side != u.side)
        && (u.hex.distance(t) <= 4 || b.unit_at(t).is_some_and(|o| o.side != u.side))
    {
        return Some(t);
    }
    if b.setup.is_leader(u.kind) || u.kind.stats().ability == Ability::Heal {
        // komutan ve şifacı ordunun ortasında kalır
        let mates: Vec<&Unit> = b.alive(u.side).filter(|o| o.id != u.id).collect();
        if !mates.is_empty() {
            let (x, z) = mates.iter().fold((0.0, 0.0), |(x, z), o| {
                let (ox, oz) = o.hex.world();
                (x + ox, z + oz)
            });
            let (cx, cz) = (x / mates.len() as f32, z / mates.len() as f32);
            // komutan ordunun iki karo gerisinde, kendi kıyısına doğru durur
            let back = if b.setup.is_leader(u.kind) {
                if u.side == Side::Heaven { -2.0 * SQRT3 } else { 2.0 * SQRT3 }
            } else {
                0.0
            };
            return Some(Hex::from_world(cx + back, cz));
        }
    }
    enemy.or_else(|| b.setup.fog.then_some(Hex::from_offset(b.cols / 2, b.rows / 2)))
}

pub fn next_action(b: &Battle) -> Action {
    if b.winner.is_some() {
        return Action::EndTurn;
    }
    let side = b.active;
    let mut units: Vec<&Unit> = b.alive(side).filter(|u| !u.attacked).collect();
    // menzilliler önce atar, komutanlar en son yürür
    units.sort_by_key(|u| (b.setup.is_leader(u.kind), u.kind.stats().range == 1, u.id));

    if side == Side::Heaven
        && let Some(u) = units.iter().find(|u| u.doubt >= 3)
    {
        return Action::Command { unit: u.id, target: u.id };
    }
    for u in units.iter().filter(|u| !u.moved) {
        if let Some(g) = b.order_goal(u.id)
            && let Some(&to) = b
                .reachable(u.id)
                .keys()
                .filter(|h| h.distance(g) < u.hex.distance(g))
                .min_by_key(|h| h.distance(g))
        {
            return Action::Move { unit: u.id, to };
        }
    }
    if b.setup.level == 2 {
        for u in units.iter().filter(|u| !u.moved && u.hp <= 2 && exposure(b, side, u.hex, 0) > 0) {
            if let Some(&to) = b
                .reachable(u.id)
                .keys()
                .filter(|h| exposure(b, side, **h, 0) == 0)
                .min_by_key(|h| h.distance(u.hex))
            {
                return Action::Move { unit: u.id, to };
            }
        }
    }
    if b.setup.level > 0 && !b.used {
        for u in &units {
            if b.setup.level == 2
                && u.kind == super::units::Kind::Gabriel
                && !u.moved
                && let Some(g) = goal(b, u)
                && let Some(&to) = b
                    .map
                    .keys()
                    .filter(|h| b.valid_skill(u.id, **h) && h.distance(g) + 3 < u.hex.distance(g))
                    .min_by_key(|h| h.distance(g))
            {
                return Action::Skill { unit: u.id, to };
            }
            if let Some(d) = b
                .units
                .iter()
                .filter(|d| d.alive() && b.valid_skill(u.id, d.hex))
                .filter(|d| d.side != side || d.hp < d.kind.stats().hp)
                .max_by_key(|d| d.kind.stats().atk)
            {
                return Action::Skill { unit: u.id, to: d.hex };
            }
        }
    }
    // 1) en iyi saldırı
    let mut best: Option<(f32, u32, Hex, u32)> = None;
    for u in &units {
        for at in positions(b, u) {
            for e in b.alive(side.other()) {
                if !b.visible(side, e) || !b.in_range(u, at, e.hex) {
                    continue;
                }
                let s = attack_score(b, u, at, e);
                if best.is_none_or(|(bs, ..)| s > bs) {
                    best = Some((s, u.id, at, e.id));
                }
            }
        }
    }
    if let Some((score, id, at, target)) = best
        && score > 2.0
    {
        let u = b.unit(id).expect("birlik");
        return if at == u.hex {
            Action::Attack { unit: id, target }
        } else {
            Action::Move { unit: id, to: at }
        };
    }

    // 2) ilerleyiş: hedefe yaklaştıran en iyi karo
    for u in &units {
        if u.moved {
            continue;
        }
        let Some(g) = goal(b, u) else { continue };
        let ranged = u.kind.stats().range > 1;
        let rate = |h: Hex| {
            let d = h.distance(g) as f32;
            let tb = b.map.get(&h).map(|t| t.def_bonus() as f32).unwrap_or(0.0);
            let exp = exposure(b, side, h, 0) as f32;
            d * 10.0 - tb * 3.0 + if ranged { exp * 8.0 } else { exp * 2.0 }
        };
        let here = rate(u.hex);
        let reach = b.reachable(u.id);
        if let Some((h, s)) = reach
            .keys()
            .map(|h| (*h, rate(*h)))
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
            && s < here - 0.5
        {
            return Action::Move { unit: u.id, to: h };
        }
    }
    Action::EndTurn
}

/// Bir tarafın bütün turunu oynar (testler ve hızlı benzetim için).
pub fn play_turn(b: &mut Battle) {
    for _ in 0..200 {
        match next_action(b) {
            Action::Move { unit, to } => {
                assert!(b.move_unit(unit, to).is_some(), "YZ geçersiz yürüyüş seçti: {unit} → {to:?}");
            }
            Action::Attack { unit, target } => {
                assert!(b.attack(unit, target).is_some(), "YZ geçersiz saldırı seçti: {unit} → {target}");
            }
            Action::Command { unit, target } => assert!(b.command(unit, target)),
            Action::Bless(id) => assert!(b.bless(id)),
            Action::Deploy { unit, to } => assert!(b.deploy(unit, to)),
            Action::Skill { unit, to } => assert!(b.cast(unit, to)),
            Action::EndTurn => break,
        }
    }
    b.end_turn();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::battle::{ArmySize, Front, Setup};

    /// Yapay zekâ kendine karşı oynar: savaşlar biter, iki taraf da kazanabilir.
    /// Dökümü görmek için: `cargo test --release denge -- --ignored --nocapture`.
    fn tally(front: Front, size: ArmySize, games: u64) -> ([u32; 2], u32) {
        let mut wins = [0u32; 2];
        let mut rounds = 0;
        for seed in 0..games {
            let mut b = Battle::new(Setup {
                front,
                size,
                seed: seed * 7919 + 3,
                ..Setup::default()
            });
            for _ in 0..200 {
                if b.winner.is_some() {
                    break;
                }
                play_turn(&mut b);
            }
            let (side, _) = b.winner.expect("savaş bitmedi");
            wins[side.index()] += 1;
            rounds += b.round;
        }
        (wins, rounds)
    }

    #[test]
    fn ai_battles_finish_and_both_sides_can_win() {
        for front in Front::ALL {
            let (wins, _) = tally(front, ArmySize::Small, 24);
            assert!(wins[0] >= 2 && wins[1] >= 2, "{front:?} tek taraflı: {wins:?}");
        }
    }

    #[test]
    #[ignore]
    fn denge() {
        for front in Front::ALL {
            for size in [ArmySize::Small, ArmySize::Medium, ArmySize::Large] {
                let n = 60;
                let (wins, rounds) = tally(front, size, n);
                println!(
                    "{front:?} {size:?}: Göksel {} / İsyan {}, ort. {:.1} tur",
                    wins[0],
                    wins[1],
                    rounds as f32 / n as f32
                );
            }
        }
    }
}

#[cfg(test)]
mod probe {
    use super::*;
    use crate::sim::battle::{ArmySize, Event, Front, Setup};

    #[test]
    #[ignore]
    fn meclis_neden() {
        let mut reasons = std::collections::BTreeMap::new();
        let mut defect = 0;
        for seed in 0..60u64 {
            let mut b = Battle::new(Setup {
                front: Front::Council,
                size: ArmySize::Medium,
                seed: seed * 7919 + 3,
                ..Setup::default()
            });
            for _ in 0..200 {
                if b.winner.is_some() {
                    break;
                }
                play_turn(&mut b);
                defect += b.events.iter().filter(|e| matches!(e, Event::Defected { .. })).count();
                b.events.clear();
            }
            *reasons.entry(format!("{:?}", b.winner.unwrap())).or_insert(0) += 1;
        }
        println!("{reasons:?} ihanet {defect}");
    }
}
