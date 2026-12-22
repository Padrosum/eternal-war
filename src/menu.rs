//! Kızıl Ufuk: ana menü ve savaş hazırlığı.
use bevy::prelude::*;
use bevy::ui::{BackgroundGradient, ColorStop, LinearGradient, RelativeCursorPosition};

use crate::board::HEAVEN_GOLD;
use crate::hud::{BONE, DIM, Fonts, font};
use crate::lang;
use crate::sim::battle::{ArmySize, Front, Setup};
use crate::sim::campaign::Campaign;
use crate::sim::units::Side;
use crate::sound::{Cue, Sfx};
use crate::{Banner, Game, Mode, Screen};

const MODES: [Mode; 4] = [Mode::Play(Side::Heaven), Mode::Play(Side::Rebel), Mode::HotSeat, Mode::Watch];
const SIZES: [ArmySize; 3] = [ArmySize::Small, ArmySize::Medium, ArmySize::Large];
const SETTINGS: usize = 7;
const ROW_BATTLE: usize = 7;
const ROW_CAMPAIGN: usize = 8;
const ROW_CONTINUE: usize = 9;
const ROW_LORE: usize = 10;
const ROW_DONATE: usize = 11;
const QUIT: usize = 12;
const DUEL: usize = 13;
const OPTIONS: usize = 14;
const START: usize = 15;
const BACK: usize = 16;
const HOME: &[usize] = &[ROW_CONTINUE, ROW_CAMPAIGN, ROW_BATTLE, DUEL, ROW_LORE, OPTIONS, ROW_DONATE, QUIT];
const PREP: &[usize] = &[0, 1, 2, 3, 4, 5, 6, START, BACK];

/// Tek savaşın efendi seçenekleri: 0 rastgele (tohumdan), sonra bütün ikililer.
fn lord_choices() -> Vec<u8> {
    let mut v = vec![0u8];
    for a in 0..7 {
        for b in a + 1..7 {
            v.push((1 << a) | (1 << b));
        }
    }
    v
}

fn lords_name(mask: u8) -> String {
    if mask == 0 {
        return "rastgele".into();
    }
    crate::sim::units::Kind::LORDS
        .iter()
        .enumerate()
        .filter(|(i, _)| mask & (1 << i) != 0)
        .map(|(_, k)| lang::kind(*k))
        .collect::<Vec<_>>()
        .join(" + ")
}
/// Geliştiriciye destek: menüde "Bir kahve ısmarla" satırı ve B tuşu açar.
pub const DONATE_URL: &str = "https://buymeacoffee.com/padrosum";

#[derive(Resource)]
pub struct MenuState {
    pub editing: bool,
    shop: bool,
    preparing: bool,
    hover: Option<usize>,
    pub setup: Setup,
    pub mode: usize,
    pub cursor: usize,
}

impl MenuState {
    pub fn new(setup: Setup) -> Self {
        let shot = std::env::var("EW_SHOT_SCREEN")
            .ok()
            .filter(|_| std::env::var_os("EW_SHOT").is_some());
        let editing = shot.as_deref() == Some("editor");
        let preparing = editing || shot.as_deref() == Some("setup");
        MenuState {
            editing,
            shop: false,
            preparing,
            hover: None,
            setup,
            mode: 0,
            cursor: if preparing {
                START
            } else if crate::store::exists() {
                ROW_CONTINUE
            } else {
                ROW_BATTLE
            },
        }
    }
}

#[derive(Component)]
pub struct MenuRoot;
#[derive(Component)]
pub struct MenuRow(usize);
#[derive(Component)]
pub struct MenuKey;
#[derive(Component)]
pub struct MenuValue;
#[derive(Component)]
pub struct MenuLore;
#[derive(Component)]
pub struct EditorBar;
#[derive(Component)]
pub struct MenuArt;
#[derive(Component)]
pub struct Page(bool);
/// Hazırlıktaki çağ kartı (0 Birinci, 1 İkinci, 2 Üçüncü Çağ).
#[derive(Component)]
pub struct AgeCard(usize);
/// Çağ yazısı: kart (Some) veya seçili çağın hedefi (None); ikinci alan satır.
#[derive(Component)]
pub struct AgeText(Option<usize>, u8);

fn age(s: &Setup) -> usize {
    match s.chapter {
        0 => 0,
        1..=3 => 1,
        _ => 2,
    }
}

fn set_age(s: &mut Setup, a: usize) {
    use crate::sim::orders::Mission::{Crown, Gate};
    (s.chapter, s.mission, s.front) = match a {
        0 => (0, Default::default(), s.front),
        1 => (1, Gate, Front::Garden),
        _ => (4, Crown, Front::Garden),
    };
}

fn age_text(a: usize, line: u8) -> String {
    let (era, title, leader, goal) = match a {
        0 => (
            lang::tr("I. Çağ", "First Age"),
            lang::tr("Göklerin İsyanı", "Rebellion in Heaven"),
            "Lucifer",
            lang::tr(
                "Göklerin hâkimiyeti için savaş. Cepheyi ve görevi aşağıdan seç.",
                "Fight for heaven. Choose the front and mission below.",
            ),
        ),
        1 => (
            lang::tr("II. Çağ", "Second Age"),
            lang::tr("Gözcüler", "The Watchers"),
            "Semyaza",
            lang::tr(
                "Batı kapısını sekiz tur tut. Ardından Nephilim ve Tufan gelir.",
                "Hold the western gate for eight rounds. Nephilim and the Flood follow.",
            ),
        ),
        _ => (
            lang::tr("III. Çağ", "Third Age"),
            lang::tr("Baal'in Komplosu", "Baal's Conspiracy"),
            "Baal",
            lang::tr(
                "Aram adına üç kentten ikisini tut. Sonuç sonraki bölümleri belirler.",
                "Hold two of three cities for Aram. The result shapes the next chapters.",
            ),
        ),
    };
    match line {
        0 => era.into(),
        1 => title.into(),
        2 => format!("Michael × {leader}"),
        _ => format!("Michael × {leader} · {goal}    1 · 2 · 3"),
    }
}

fn step(items: &[usize], current: usize, d: i32, saved: bool) -> usize {
    let mut next = current;
    loop {
        next = cycle(items, next, d);
        if saved || next != ROW_CONTINUE {
            return next;
        }
    }
}

#[test]
fn menu_navigation() {
    assert_eq!(step(HOME, QUIT, 1, false), ROW_CAMPAIGN);
    assert_eq!(step(HOME, ROW_CAMPAIGN, -1, true), ROW_CONTINUE);
    assert_eq!(step(PREP, 0, -1, false), BACK);
    assert_eq!(step(PREP, START, -1, false), 6);
}

/// `assets/ui/shattered-heaven.png` en/boy oranı (1672×941).
const ART_ASPECT: f32 = 1672.0 / 941.0;

fn mode_name(m: Mode) -> &'static str {
    match m {
        Mode::Play(Side::Heaven) => "Göksel Ordu (Michael)",
        Mode::Play(Side::Rebel) => "İsyan",
        Mode::HotSeat => "İki oyuncu, tek ekran",
        Mode::Watch => "İzle: yapay zekâ ile yapay zekâ",
    }
}

fn size_name(s: ArmySize) -> &'static str {
    match s {
        ArmySize::Small => "Küçük",
        ArmySize::Medium => "Orta",
        ArmySize::Large => "Büyük",
    }
}

fn onoff(b: bool) -> &'static str {
    if b { "Açık" } else { "Kapalı" }
}

fn row_text(m: &MenuState, i: usize) -> Option<String> {
    let s = &m.setup;
    if i >= SETTINGS {
        return Some(
            match i {
                ROW_CONTINUE if !crate::store::exists() => return None,
                ROW_CONTINUE => lang::tr("Devam et", "Resume"),
                ROW_CAMPAIGN => lang::tr("Sefer", "Campaign"),
                ROW_BATTLE => lang::tr("Tek savaş", "Battle"),
                DUEL => lang::tr("Düello", "Duel"),
                ROW_LORE => lang::tr("Kitap", "Chronicles"),
                OPTIONS => lang::tr("Ayarlar", "Settings"),
                ROW_DONATE => lang::tr("Destek ol", "Support"),
                QUIT => lang::tr("Çıkış", "Quit"),
                BACK => lang::tr("Geri", "Back"),
                START => {
                    return Some(format!(
                        "{}‹M · {}    T · {}",
                        lang::tr("Savaş başlat", "Fight"),
                        s.mission.label(lang::en()),
                        lang::tr("Ders", "Tutorial")
                    ));
                }
                _ => unreachable!(),
            }
            .into(),
        );
    }
    if lang::en() {
        let slot = crate::options::SLOT.load(std::sync::atomic::Ordering::Relaxed);
        return Some(match i {
            0 => format!("Side‹ {} ›", ["Heaven", "Rebellion", "Hot seat", "Watch AI"][m.mode]),
            1 => format!("Front‹ {} ›", lang::front(s.front).to_owned() + if s.fog { " · O Fog" } else { "" }),
            2 => format!(
                "Army‹ {} ›  Z · {}",
                ["Small", "Medium", "Large"][s.size.index()],
                ["Soldier", "Commander", "Archangel"][s.level as usize]
            ),
            3 => format!("Blood Moon‹ {} ›", if s.blood_moon { "On" } else { "Off" }),
            4 if s.mission != Default::default() => "Victory‹ Mission objective".into(),
            4 => format!("Leader defeat‹ {} ›", if s.leader_rule { "On" } else { "Off" }),
            5 => format!("Lords‹ {} ›", if s.lords == 0 { "Random".into() } else { lords_name(s.lords) }),
            6 => format!("Seed‹ {} ›  K · Slot {slot}   F2 · Settings", s.seed),
            _ => unreachable!(),
        });
    }
    Some(match i {
        0 => format!("Taraf‹ {} ›", mode_name(MODES[m.mode])),
        1 => format!("Cephe‹ {} ›", lang::front(s.front).to_owned() + if s.fog { " · O Sis" } else { "" }),
        2 => format!(
            "Ordu‹ {} ›  Z · {}",
            size_name(s.size),
            ["Er", "Komutan", "Başmelek"][s.level as usize]
        ),
        3 => format!("Kızıl Ay‹ {} ›", onoff(s.blood_moon)),
        4 if s.mission != Default::default() => "Zafer‹ Görev hedefi".into(),
        4 => format!("Komutan kuralı‹ {} ›  düşerse yenilgi", onoff(s.leader_rule)),
        5 => format!("Efendiler‹ {} ›", lords_name(s.lords)),
        6 => format!(
            "Tohum‹ {} ›  K · Yuva {}   F2 · Ayarlar",
            s.seed,
            crate::options::SLOT.load(std::sync::atomic::Ordering::Relaxed)
        ),
        _ => unreachable!(),
    })
}

pub fn setup(mut commands: Commands, f: Res<Fonts>, assets: Res<AssetServer>) {
    commands.spawn((
        EditorBar,
        Visibility::Hidden,
        GlobalZIndex(15),
        Text::new(""),
        font(&f.bold, 17.),
        TextColor(BONE),
        BackgroundColor(crate::hud::NIGHT),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(12.),
            left: Val::Px(12.),
            padding: UiRect::all(Val::Px(14.)),
            ..default()
        },
    ));
    let full = || Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.),
        height: Val::Percent(100.),
        ..default()
    };
    commands
        .spawn((full(), MenuRoot, GlobalZIndex(10), BackgroundColor(Color::srgb(0.07, 0.02, 0.02))))
        .with_children(|root| {
            root.spawn((
                ImageNode::new(assets.load("ui/shattered-heaven.png")),
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(0.),
                    bottom: Val::Px(0.),
                    height: Val::Percent(100.),
                    min_width: Val::Percent(100.),
                    aspect_ratio: Some(ART_ASPECT),
                    ..default()
                },
                MenuArt,
            ));
            root.spawn((
                full(),
                BackgroundGradient(vec![
                    LinearGradient::to_bottom(vec![
                        ColorStop::new(Color::NONE, Val::Percent(25.)),
                        ColorStop::new(Color::srgba(0.13, 0.025, 0.015, 0.45), Val::Percent(51.)),
                        ColorStop::new(Color::srgba(0.055, 0.018, 0.02, 0.94), Val::Percent(74.)),
                        ColorStop::new(Color::srgb(0.025, 0.012, 0.018), Val::Percent(100.)),
                    ])
                    .into(),
                ]),
            ));
            for prep in [false, true] {
                root.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: if prep { JustifyContent::Center } else { JustifyContent::End },
                        padding: UiRect::bottom(Val::Percent(if prep { 0. } else { 5. })),
                        ..full()
                    },
                    Page(prep),
                    BackgroundColor(if prep {
                        Color::srgba(0.035, 0.012, 0.015, 0.83)
                    } else {
                        Color::NONE
                    }),
                ))
                .with_children(|p| {
                    p.spawn((
                        Text::new(lang::TITLE),
                        font(&f.bold, 17.),
                        TextColor(HEAVEN_GOLD),
                        crate::hud::shadow(),
                    ));
                    if !prep {
                        p.spawn((
                            Text::new(lang::SUBTITLE),
                            font(&f.display, 72.),
                            TextColor(BONE),
                            crate::hud::shadow(),
                        ));
                    } else {
                        // Çağlar Galerisi: liderleri gör, kartı seç; savaş Başlat ile açılır.
                        p.spawn(Node {
                            column_gap: Val::Px(14.),
                            margin: UiRect::top(Val::Px(12.)),
                            ..default()
                        })
                        .with_children(|g| {
                            for (a, file) in ["lucifer", "semyaza", "baal"].into_iter().enumerate() {
                                g.spawn((
                                    Node {
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::Center,
                                        width: Val::Px(200.),
                                        padding: UiRect::all(Val::Px(8.)),
                                        border: UiRect::all(Val::Px(2.)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::NONE),
                                    BorderColor::all(Color::NONE),
                                    RelativeCursorPosition::default(),
                                    AgeCard(a),
                                ))
                                .with_children(|c| {
                                    c.spawn((Text::new(""), font(&f.bold, 14.), TextColor(DIM), AgeText(Some(a), 0)));
                                    c.spawn((
                                        ImageNode::new(assets.load(format!("ui/portrait_{file}.png"))),
                                        Node {
                                            width: Val::Px(92.),
                                            height: Val::Px(92.),
                                            margin: UiRect::vertical(Val::Px(4.)),
                                            ..default()
                                        },
                                    ));
                                    c.spawn((Text::new(""), font(&f.display, 22.), TextColor(BONE), TextLayout::justify(Justify::Center), AgeText(Some(a), 1)));
                                    c.spawn((Text::new(""), font(&f.regular, 15.), TextColor(HEAVEN_GOLD), AgeText(Some(a), 2)));
                                });
                            }
                        });
                        p.spawn((
                            Text::new(""),
                            font(&f.regular, 16.),
                            TextColor(BONE),
                            Node {
                                margin: UiRect::vertical(Val::Px(8.)),
                                ..default()
                            },
                            AgeText(None, 3),
                        ));
                    }
                    let groups: &[&[usize]] = if prep { &[PREP] } else { &[&HOME[..4], &HOME[4..]] };
                    for (g, items) in groups.iter().enumerate() {
                        p.spawn(Node {
                            flex_direction: if prep { FlexDirection::Column } else { FlexDirection::Row },
                            margin: UiRect::top(Val::Px(if g == 0 { 18. } else { 12. })),
                            column_gap: Val::Px(16.),
                            ..default()
                        })
                        .with_children(|line| {
                            for &i in *items {
                                line.spawn((
                                    Node {
                                        align_items: AlignItems::Center,
                                        padding: UiRect::axes(Val::Px(16.), Val::Px(7.)),
                                        border: if prep {
                                            UiRect::left(Val::Px(3.))
                                        } else {
                                            UiRect::bottom(Val::Px(2.))
                                        },
                                        ..default()
                                    },
                                    BackgroundColor(Color::NONE),
                                    BorderColor::all(Color::NONE),
                                    RelativeCursorPosition::default(),
                                    MenuRow(i),
                                ))
                                .with_children(|r| {
                                    let major = !prep && g == 0;
                                    r.spawn((
                                        Text::new(""),
                                        font(if major { &f.display } else { &f.bold }, if major { 29. } else { 18. }),
                                        TextColor(BONE),
                                        Node {
                                            min_width: if prep { Val::Px(185.) } else { Val::Auto },
                                            ..default()
                                        },
                                        MenuKey,
                                    ));
                                    if prep {
                                        r.spawn((
                                            Text::new(""),
                                            font(&f.regular, 18.),
                                            TextColor(BONE),
                                            Node {
                                                min_width: Val::Px(410.),
                                                ..default()
                                            },
                                            MenuValue,
                                        ));
                                    }
                                });
                            }
                        });
                    }
                });
            }
            root.spawn((Node {
                bottom: Val::Px(16.),
                height: Val::Auto,
                justify_content: JustifyContent::Center,
                ..full()
            },))
                .with_children(|p| {
                    p.spawn((Text::new(""), font(&f.regular, 16.), TextColor(DIM), MenuLore));
                });
        });
}

/// Adresi masaüstü tarayıcısında açar (Necrom'daki gibi).
pub fn open_url(url: &str) {
    #[cfg(target_os = "windows")]
    let result = std::process::Command::new("cmd").args(["/c", "start", "", url]).spawn();
    #[cfg(target_os = "macos")]
    let result = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let result = std::process::Command::new("xdg-open").arg(url).spawn();
    if let Err(err) = result {
        warn!("adres açılamadı: {err}");
    }
}

fn cycle<T: Copy + PartialEq>(all: &[T], now: T, d: i32) -> T {
    let i = all.iter().position(|x| *x == now).unwrap_or(0) as i32;
    all[(i + d).rem_euclid(all.len() as i32) as usize]
}

pub fn input(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut m: ResMut<MenuState>,
    mut game: ResMut<Game>,
    mut screen: ResMut<Screen>,
    mut banner: ResMut<Banner>,
    mut sfx: ResMut<Sfx>,
    rows: Query<(&MenuRow, &RelativeCursorPosition)>,
    cards: Query<(&AgeCard, &RelativeCursorPosition)>,
    mut exit: MessageWriter<AppExit>,
    mut options: ResMut<crate::options::Options>,
) {
    if keys.just_pressed(KeyCode::KeyI) || (m.editing && keys.any_just_pressed([KeyCode::Escape, KeyCode::Enter])) {
        m.editing = !m.editing;
        m.preparing = true;
        m.shop = false;
        m.cursor = START;
        if m.editing {
            game.reset(m.setup, MODES[m.mode]);
        }
        return;
    }
    if m.editing {
        if mouse.any_just_pressed([MouseButton::Left, MouseButton::Right])
            && let Some(h) = game.hover
            && game.battle.throne() != Some(h)
        {
            let (x, y) = h.to_offset();
            let tile = &mut m.setup.tiles[(y * 13 + x) as usize];
            *tile = if mouse.just_pressed(MouseButton::Right) {
                0
            } else {
                cycle(&[0, 1, 2, 4, 5, 6, 7], *tile, 1)
            };
            game.reset(m.setup, MODES[m.mode]);
        }
        return;
    }
    // 1–3 çağı seçer ve hazırlığı açar; savaşı yalnız Başlat açar.
    let picked = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3].iter().position(|k| keys.just_pressed(*k));
    let clicked = cards.iter().find(|(_, r)| r.cursor_over()).map(|(c, _)| c.0).filter(|_| m.preparing && mouse.just_pressed(MouseButton::Left));
    if let Some(a) = picked.filter(|_| !m.shop).or(clicked) {
        mouse.clear_just_pressed(MouseButton::Left);
        set_age(&mut m.setup, a);
        m.preparing = true;
        m.cursor = START;
        sfx.play(Cue::Select, 0.4, 1.0);
        game.reset(m.setup, MODES[m.mode]);
        return;
    }
    if keys.just_pressed(KeyCode::KeyP) {
        if crate::store::play(&mut game) {
            *screen = Screen::Battle;
        } else {
            banner.show(lang::tr("Tekrar bulunamadı", "No replay"), "", HEAVEN_GOLD, 1.5);
        }
        return;
    }
    if keys.just_pressed(KeyCode::KeyT) {
        game.reset(
            Setup {
                seed: 7,
                level: 0,
                size: ArmySize::Small,
                ..Setup::default()
            },
            Mode::Play(Side::Heaven),
        );
        game.lesson = Some(0);
        game.started = true;
        *screen = Screen::Battle;
        return;
    }
    let saved = crate::store::exists();
    if m.cursor == ROW_CONTINUE && !saved {
        m.cursor = ROW_BATTLE;
    }
    let items = if m.preparing { PREP } else { HOME };
    let mut d = keys.any_just_pressed([KeyCode::ArrowRight, KeyCode::KeyD]) as i32
        - keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::KeyA]) as i32;
    let vertical =
        keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::KeyS]) as i32 - keys.any_just_pressed([KeyCode::ArrowUp, KeyCode::KeyW]) as i32;
    if vertical != 0 || (!m.preparing && d != 0) {
        m.cursor = step(items, m.cursor, if vertical != 0 { vertical } else { d }, saved);
        d = 0;
    }
    let mut activate = false;
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
        activate = true;
    }
    if keys.just_pressed(KeyCode::Escape) {
        keys.clear_just_pressed(KeyCode::Escape);
        if m.preparing {
            m.preparing = false;
            m.shop = false;
            m.cursor = ROW_BATTLE;
            return;
        }
        if game.started && game.battle.winner.is_none() {
            *screen = Screen::Battle;
            return;
        }
        if game.campaign.is_some() && !game.started {
            *screen = Screen::Campaign;
            return;
        }
    }
    // fare: üstüne gelinen satır seçilir, tık değiştirir ya da onaylar
    let mut hover = None;
    for (row, cursor) in &rows {
        if cursor.cursor_over() && items.contains(&row.0) && (row.0 != ROW_CONTINUE || saved) {
            hover = Some(row.0);
            if hover != m.hover || mouse.any_just_pressed([MouseButton::Left, MouseButton::Right]) {
                m.cursor = row.0;
            }
            if mouse.just_pressed(MouseButton::Left) {
                if row.0 < SETTINGS {
                    d = 1;
                } else {
                    activate = true;
                }
            }
            if mouse.just_pressed(MouseButton::Right) && row.0 < SETTINGS {
                d = -1;
            }
        }
    }
    m.hover = hover;
    if !m.preparing
        && keys.any_just_pressed([
            KeyCode::KeyJ,
            KeyCode::KeyM,
            KeyCode::KeyY,
            KeyCode::KeyO,
            KeyCode::KeyZ,
            KeyCode::KeyR,
            KeyCode::F7,
        ])
    {
        m.preparing = true;
        m.cursor = START;
    }
    if keys.just_pressed(KeyCode::KeyB) {
        open_url(DONATE_URL);
    }
    let mut changed = false;
    if keys.just_pressed(KeyCode::KeyJ) {
        m.shop = !m.shop;
    }
    if keys.just_pressed(KeyCode::KeyO) {
        m.setup.fog = !m.setup.fog;
        changed = true;
    }
    if m.shop {
        for (i, key) in [
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
            KeyCode::Digit6,
            KeyCode::Digit7,
            KeyCode::Digit8,
        ]
        .into_iter()
        .enumerate()
        {
            if keys.just_pressed(key) {
                if keys.pressed(KeyCode::ShiftLeft) {
                    m.setup.draft[i] = m.setup.draft[i].saturating_sub(1);
                } else {
                    m.setup.draft[i] += 1;
                    if m.setup.budget(i / 4) < 0 {
                        m.setup.draft[i] -= 1;
                    }
                }
                changed = true;
            }
        }
    }
    if let Some(p) = crate::store::path().map(|p| p.with_extension("battle")) {
        if keys.just_pressed(KeyCode::F6) && !crate::store::disabled() {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Err(e) = std::fs::write(&p, crate::sim::save::setup_text(&m.setup)) {
                warn!("{e}");
            }
        }
        if keys.just_pressed(KeyCode::F7)
            && let Ok(s) = std::fs::read_to_string(p)
            && let Some(setup) = crate::sim::save::parse_setup(&s)
            && setup.carry == Default::default()
            && setup.region == 0
            && !setup.morale
            && setup.veterans == 0
            && setup.chapter == 0
            && setup.renown == [0; 2]
            && setup.rivals == [0; 2]
            && setup.schools.iter().chain(&setup.gear).all(|v| *v == 0)
            && setup.path == 0
            && setup.seed < 100000
            && setup.max_rounds == 20
        {
            m.setup = setup;
            changed = true;
        }
    }
    if keys.just_pressed(KeyCode::KeyM) {
        let list = crate::sim::orders::Mission::ALL;
        m.setup.mission = list[(m.setup.mission as usize + 1) % list.len()];
        changed = true;
    }
    if keys.just_pressed(KeyCode::KeyY) {
        let week = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            / 604800;
        m.setup = Setup {
            seed: week,
            mission: crate::sim::orders::Mission::ALL[1 + week as usize % 8],
            front: Front::ALL[week as usize % 4],
            ..Default::default()
        };
        changed = true;
    }
    if keys.just_pressed(KeyCode::KeyZ) {
        m.setup.level = (m.setup.level + 1) % 3;
        changed = true;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        m.setup.seed = (m.setup.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) >> 33) % 100_000;
        changed = true;
    }
    if d != 0 {
        let cursor = m.cursor;
        if cursor == 0 {
            m.mode = (m.mode as i32 + d).rem_euclid(MODES.len() as i32) as usize;
        }
        let s = &mut m.setup;
        match cursor {
            0 => changed = true,
            1 => {
                s.front = cycle(&Front::ALL, s.front, d);
                changed = true;
            }
            2 => {
                s.draft = [0; 8];
                s.size = cycle(&SIZES, s.size, d);
                changed = true;
            }
            3 => {
                s.blood_moon = !s.blood_moon;
                changed = true;
            }
            4 => {
                s.leader_rule = !s.leader_rule;
                changed = true;
            }
            5 => {
                s.lords = cycle(&lord_choices(), s.lords, d);
                changed = true;
            }
            6 => {
                s.seed = (s.seed as i64 + d as i64).rem_euclid(100_000) as u64;
                changed = true;
            }
            _ => {}
        }
    }
    if changed {
        sfx.play(Cue::Select, 0.35, 1.0);
        let mode = MODES[m.mode];
        game.reset(m.setup, mode);
    }
    if activate {
        // Aynı karede açılan savaş veya sefer onay girdisini tekrar işlemesin.
        keys.clear_just_pressed(KeyCode::Enter);
        keys.clear_just_pressed(KeyCode::NumpadEnter);
        mouse.clear_just_pressed(MouseButton::Left);
        match m.cursor {
            ROW_BATTLE | DUEL => {
                if m.cursor == DUEL {
                    m.mode = 2;
                } else if m.mode == 2 {
                    m.mode = 0;
                }
                m.preparing = true;
                m.cursor = START;
                sfx.play(Cue::Select, 0.5, 1.);
            }
            OPTIONS => options.request_open = true,
            BACK => {
                m.preparing = false;
                m.shop = false;
                m.cursor = ROW_BATTLE;
            }
            START => {
                m.preparing = false;
                m.shop = false;
                m.cursor = ROW_BATTLE;
                let mode = if m.setup.mission == crate::sim::orders::Mission::Oracle {
                    Mode::Watch
                } else {
                    MODES[m.mode]
                };
                game.reset(m.setup, mode);
                game.started = true;
                *screen = Screen::Battle;
                banner.show(
                    lang::front(m.setup.front).to_uppercase(),
                    lang::front_lore(m.setup.front),
                    HEAVEN_GOLD,
                    4.0,
                );
                sfx.play(Cue::Turn, 0.7, 1.0);
            }
            ROW_CAMPAIGN => {
                let mode = MODES[m.mode];
                let base = Setup {
                    mission: Default::default(),
                    tiles: [0; 117],
                    draft: [0; 8],
                    fog: false,
                    lords: 0,
                    ..m.setup
                };
                game.reset(base, mode);
                game.base = base;
                // her sefer yeni bir harita: tohum saatten (çekimde menünün tohumu)
                let seed = if std::env::var_os("EW_SHOT").is_some() {
                    base.seed
                } else {
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_nanos() as u64 % 100_000)
                        .unwrap_or(base.seed)
                };
                game.campaign = Some(Campaign::new(seed));
                crate::sefer::prepare(&mut game);
                crate::store::write(&game);
                *screen = Screen::Campaign;
                sfx.play(Cue::Turn, 0.7, 1.0);
            }
            ROW_CONTINUE => match crate::store::load(&mut game) {
                Some(true) => {
                    *screen = Screen::Battle;
                    banner.show(
                        lang::tr("KALDIĞIN YERDEN", "RESUME"),
                        lang::front(game.battle.setup.front),
                        HEAVEN_GOLD,
                        2.5,
                    );
                }
                Some(false) => *screen = Screen::Campaign,
                None => {
                    warn!("kayıt okunamadı");
                }
            },
            ROW_LORE => {
                *screen = Screen::Lore;
                sfx.play(Cue::Select, 0.5, 1.0);
            }
            ROW_DONATE => {
                open_url(DONATE_URL);
                sfx.play(Cue::Select, 0.5, 1.0);
            }
            QUIT => {
                exit.write(AppExit::Success);
            }
            _ => {}
        }
    }
}

pub fn editor(m: Res<MenuState>, screen: Res<Screen>, game: Res<Game>, mut bar: Query<(&mut Visibility, &mut Text), With<EditorBar>>) {
    let Ok((mut visibility, mut text)) = bar.single_mut() else { return };
    let on = m.editing && *screen == Screen::Menu;
    crate::hud::show(&mut visibility, on);
    if on {
        let terrain = game
            .hover
            .and_then(|h| game.battle.map.get(&h))
            .map(|t| lang::terrain(*t))
            .unwrap_or("—");
        let help = lang::tr(
            "Sol tık: zemin   Sağ tık: sıfırla   WASD / Q E: kamera   I: hazırlığa dön",
            "Left: terrain   Right: reset   WASD / Q E: camera   I: return to setup",
        );
        let line = format!("{}    ·    {terrain}    ·    {help}", m.setup.mission.label(lang::en()));
        if text.0 != line {
            text.0 = line;
        }
    }
}

pub fn show(
    time: Res<Time>,
    m: Res<MenuState>,
    mut pages: Query<(&Page, &mut Node), (Without<MenuRow>, Without<MenuArt>)>,
    screen: Res<Screen>,
    mut root: Query<&mut Visibility, With<MenuRoot>>,
    mut art: Query<&mut Node, (With<MenuArt>, Without<MenuRow>)>,
    mut rows: Query<(&MenuRow, &Children, &mut BackgroundColor, &mut BorderColor, &mut Node)>,
    mut texts: Query<(&mut Text, &mut TextColor, Has<MenuValue>), (Without<MenuLore>, Or<(With<MenuKey>, With<MenuValue>)>)>,
    mut lore: Query<&mut Text, With<MenuLore>>,
    mut cards: Query<(&AgeCard, &mut BackgroundColor, &mut BorderColor), Without<MenuRow>>,
    mut age_texts: Query<(&AgeText, &mut Text), (Without<MenuLore>, Without<MenuKey>, Without<MenuValue>)>,
) {
    let on = *screen == Screen::Menu && !m.editing;
    for mut v in &mut root {
        let want = if on { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
    if !on {
        return;
    }
    // Arka plan çok yavaş "nefes alır": %100 ↔ %104, sağ-alt köşeye sabit.
    let breath = 102.0 + 2.0 * (time.elapsed_secs() * 0.18).sin();
    for mut n in &mut art {
        n.height = Val::Percent(breath);
    }
    for (page, mut n) in &mut pages {
        n.display = if page.0 == m.preparing { Display::Flex } else { Display::None };
    }
    let chosen = age(&m.setup);
    for (card, mut bg, mut border) in &mut cards {
        let sel = card.0 == chosen;
        bg.0 = if sel { Color::srgba(0.5, 0.12, 0.06, 0.45) } else { Color::srgba(0.1, 0.04, 0.04, 0.6) };
        *border = BorderColor::all(if sel { HEAVEN_GOLD } else { Color::srgba(0.68, 0.55, 0.36, 0.35) });
    }
    for (a, mut t) in &mut age_texts {
        let s = age_text(a.0.unwrap_or(chosen), a.1);
        if t.0 != s {
            t.0 = s;
        }
    }
    for (row, children, mut bg, mut border, mut node) in &mut rows {
        let text = row_text(&m, row.0);
        let want_display = if text.is_some() { Display::Flex } else { Display::None };
        if node.display != want_display {
            node.display = want_display;
        }
        let sel = row.0 == m.cursor;
        bg.0 = if sel && m.preparing {
            Color::srgba(0.5, 0.12, 0.06, 0.35)
        } else {
            Color::NONE
        };
        *border = BorderColor::all(if sel { HEAVEN_GOLD } else { Color::NONE });
        for c in children.iter() {
            if let Ok((mut t, mut col, is_value)) = texts.get_mut(c) {
                let full = text.clone().unwrap_or_default();
                let (k, v) = match full.find('‹') {
                    Some(i) => (
                        full[..i].to_string(),
                        full[i..].trim_start_matches(|c| c == '‹' && row.0 >= ROW_BATTLE).to_string(),
                    ),
                    None => (full.clone(), String::new()),
                };
                let s = if is_value { v } else { k };
                if t.0 != s {
                    t.0 = s;
                }
                col.0 = if sel {
                    HEAVEN_GOLD
                } else if row.0 < SETTINGS && !is_value {
                    DIM
                } else {
                    BONE
                };
            }
        }
    }
    for mut t in &mut lore {
        let s = if !m.preparing {
            match m.cursor {
                DUEL => lang::tr("Aynı ekranda iki oyuncu", "Two players on one screen").into(),
                ROW_CAMPAIGN => lang::tr(
                    "Yeni sefer etkin kayıt yuvasının üzerine yazılır",
                    "New campaign replaces the active save",
                )
                .into(),
                ROW_DONATE => "buymeacoffee.com/padrosum".into(),
                _ => format!(
                    "K · {} {}       1–3 · {}       P · {}       T · {}",
                    lang::tr("Yuva", "Slot"),
                    crate::options::SLOT.load(std::sync::atomic::Ordering::Relaxed),
                    lang::tr("Çağ seç", "Choose age"),
                    lang::tr("Tekrar", "Replay"),
                    lang::tr("Ders", "Tutorial")
                ),
            }
        } else if m.shop {
            format!(
                "1–4 {:?} · {}   5–8 {:?} · {}",
                &m.setup.draft[..4],
                m.setup.budget(0),
                &m.setup.draft[4..],
                m.setup.budget(1)
            )
        } else if m.setup.mission != Default::default() {
            format!(
                "{} · {} · {}",
                m.setup.mission.label(lang::en()),
                lang::tr("Y haftalık", "Y weekly"),
                lang::tr("P tekrar", "P replay")
            )
        } else if crate::store::awards() != 0 {
            crate::store::award_text(crate::store::awards())
        } else {
            lang::tr(
                "M Görev   Y Haftalık   P Tekrar   J Ordu",
                "M Mission   Y Weekly   P Replay   J Army",
            )
            .to_string()
        };
        let s = if m.preparing && !m.shop {
            format!(
                "{s}    I · {}    F6 / F7 · {}",
                lang::tr("Editör", "Editor"),
                lang::tr("Yaz / Oku", "Save / Load")
            )
        } else {
            s
        };
        if t.0 != s {
            t.0 = s;
        }
    }
}
