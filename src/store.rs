//! Kayıt dosyası: `~/.local/share/eternal-war/kayit-v5-N.txt` (Windows'ta
//! `%APPDATA%\eternal-war\kayit-v5-N.txt`). Biçim `sim::save`. Çekim kipinde
//! (`EW_SHOT`) ve `EW_NOSAVE=1` ile hiçbir şey yazılmaz.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use bevy::prelude::*;

use crate::sim::save::{self, SaveData};
use crate::sim::units::Side;
use crate::{Game, Mode};

static EXISTS: AtomicBool = AtomicBool::new(false);

pub fn disabled() -> bool {
    std::env::var_os("EW_SHOT").is_some() || std::env::var_os("EW_NOSAVE").is_some()
}

pub fn path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(not(target_os = "windows"))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    base.map(|b| {
        b.join("eternal-war")
            .join(format!("kayit-v5-{}.txt", crate::options::SLOT.load(Ordering::Relaxed)))
    })
}

/// Açılışta bir kez: kayıt var mı.
pub fn init() {
    if !disabled()
        && let Some(p) = path()
        && let Ok(s) = std::fs::read_to_string(p.with_file_name("achievements.txt"))
    {
        AWARDS.store(s.parse().unwrap_or(0), Ordering::Relaxed);
    }
    if !disabled()
        && let Some(p) = path()
        && !p.exists()
    {
        let old = p.with_file_name(format!("kayit-v4-{}.txt", crate::options::SLOT.load(Ordering::Relaxed)));
        let marker = p.with_extension("imported");
        if !marker.exists()
            && old.is_file()
            && let Ok(contents) = std::fs::read_to_string(old)
            && SaveData::from_text(&contents).is_some()
            && std::fs::write(&p, contents).is_ok()
        {
            let _ = std::fs::write(marker, b"v4");
        }
    }
    let ok = !disabled() && path().is_some_and(|p| p.is_file());
    EXISTS.store(ok, Ordering::Relaxed);
}

pub fn exists() -> bool {
    EXISTS.load(Ordering::Relaxed)
}

pub fn mode_code(m: Mode) -> u8 {
    match m {
        Mode::Play(Side::Heaven) => 0,
        Mode::Play(Side::Rebel) => 1,
        Mode::HotSeat => 2,
        Mode::Watch => 3,
    }
}

pub fn mode_of(code: u8) -> Mode {
    match code {
        1 => Mode::Play(Side::Rebel),
        2 => Mode::HotSeat,
        3 => Mode::Watch,
        _ => Mode::Play(Side::Heaven),
    }
}

/// Oyunun şu anki hâlini yazar: süren savaş varsa eylemleriyle, yoksa yalnız sefer.
pub fn write(game: &Game) {
    if game.duel.is_some() || game.playback.is_some() || game.lesson.is_some() {
        return;
    }
    if disabled() {
        return;
    }
    let running = game.started && game.battle.winner.is_none();
    if !running && game.campaign.is_none() {
        return;
    }
    let data = SaveData {
        mode: mode_code(game.mode),
        base: game.base,
        campaign: game.campaign.clone(),
        battle: running.then(|| (game.battle.setup, game.actions.clone())),
    };
    let Some(p) = path() else { return };
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // önce geçici dosyaya, sonra yerine: yarım yazılmış kayıt kalmasın
    let tmp = p.with_extension("tmp");
    match std::fs::write(&tmp, data.to_text()).and_then(|_| std::fs::rename(&tmp, &p)) {
        Ok(()) => EXISTS.store(true, Ordering::Relaxed),
        Err(e) => warn!("kayıt yazılamadı: {e}"),
    }
}

static AWARDS: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
pub fn awards() -> u8 {
    AWARDS.load(Ordering::Relaxed)
}
pub fn award_text(bits: u8) -> String {
    let names = if crate::lang::en() {
        ["The Fall without losing an angel", "Heaven Divided with Lucifer alive"]
    } else {
        ["Hiç melek kaybetmeden Düşüş", "Lucifer düşmeden Gökler Bölündü"]
    };
    names
        .iter()
        .enumerate()
        .filter(|(i, _)| bits & (1 << i) != 0)
        .map(|(_, s)| format!("★ {s}"))
        .collect::<Vec<_>>()
        .join(" · ")
}
pub fn unlock(bits: u8) {
    if disabled() || bits == 0 {
        return;
    }
    AWARDS.fetch_or(bits, Ordering::Relaxed);
    if let Some(p) = path() {
        let _ = std::fs::write(p.with_file_name("achievements.txt"), awards().to_string());
    }
}
pub fn clear() {
    if disabled() {
        return;
    }
    if let Some(p) = path() {
        let _ = std::fs::remove_file(p);
    }
    EXISTS.store(false, Ordering::Relaxed);
}

/// Kaydı okur ve oyunu kurar. Dönen değer: süren savaş var mı.
pub fn load(game: &mut Game) -> Option<bool> {
    let text = std::fs::read_to_string(path()?).ok()?;
    let data = SaveData::from_text(&text)?;
    let mode = mode_of(data.mode);
    match data.battle {
        Some((setup, acts)) => {
            let battle = save::replay(setup, &acts)?;
            game.reset(setup, mode);
            game.battle = battle;
            game.actions = acts;
            game.started = true;
        }
        None => {
            let c = data.campaign.as_ref()?;
            let setup = c.setup(data.base).unwrap_or(data.base);
            game.reset(setup, mode);
        }
    }
    game.base = data.base;
    game.campaign = data.campaign;
    game.push_log(crate::lang::tr("Kayıttan sürdürülüyor.", "Resuming saved game.").into());
    Some(game.started)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::ai;
    use crate::sim::battle::Setup;
    use crate::sim::campaign::Campaign;
    use crate::sim::save::apply;

    #[test]
    fn write_then_load_restores_battle_and_campaign() {
        let dir = std::env::temp_dir().join(format!("ew-kayit-{}", std::process::id()));
        // SAFETY: bu süreçte kayıt yolunu okuyan başka test yok
        unsafe {
            std::env::set_var("XDG_DATA_HOME", &dir);
            std::env::set_var("APPDATA", &dir);
        }
        let base = Setup {
            seed: 42,
            ..Setup::default()
        };
        let mut g = Game::new(base, Mode::Play(Side::Rebel));
        g.campaign = Some(Campaign::new(42));
        g.started = true;
        for _ in 0..40 {
            let a = ai::next_action(&g.battle);
            assert!(apply(&mut g.battle, a));
            g.actions.push(a);
        }
        write(&g);
        assert!(exists());
        let first = path().unwrap();
        for slot in 2..=3 {
            crate::options::SLOT.store(slot, Ordering::Relaxed);
            init();
            assert!(!exists());
            assert_ne!(path().unwrap(), first);
            g.lesson = Some(0);
            write(&g);
            assert!(!exists());
            g.lesson = None;
            write(&g);
            assert!(exists());
            clear();
            assert!(first.is_file());
        }
        crate::options::SLOT.store(1, Ordering::Relaxed);
        init();
        assert!(exists());
        let mut h = Game::new(Setup::default(), Mode::Watch);
        assert_eq!(load(&mut h), Some(true));
        assert_eq!(h.mode, g.mode);
        assert_eq!(h.campaign.as_ref().map(|c| c.seed), Some(42));
        assert_eq!(h.battle.round, g.battle.round);
        assert_eq!(h.battle.active, g.battle.active);
        assert_eq!(h.battle.rng, g.battle.rng);
        clear();
        assert!(!exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}

fn replay_path() -> Option<PathBuf> {
    Some(path()?.with_extension("replay"))
}
pub fn archive(game: &Game) {
    if disabled() || game.lesson.is_some() {
        return;
    }
    let Some(p) = replay_path() else { return };
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let data = SaveData {
        base: game.battle.setup,
        mode: 3,
        battle: Some((game.battle.setup, game.actions.clone())),
        campaign: None,
    };
    let tmp = p.with_extension("replay.tmp");
    if let Err(e) = std::fs::write(&tmp, data.to_text()).and_then(|_| std::fs::rename(tmp, p)) {
        warn!("Tekrar yazılamadı {e}");
    }
}
pub fn play(game: &mut Game) -> bool {
    let Some((setup, acts)) = replay_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| SaveData::from_text(&s))
        .and_then(|d| d.battle)
    else {
        return false;
    };
    if save::replay(setup, &acts).is_none_or(|b| b.winner.is_none()) {
        return false;
    }
    game.reset(setup, Mode::Watch);
    game.playback = Some(acts.into());
    game.started = true;
    true
}
