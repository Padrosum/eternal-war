//! Kurulum menüsü (sandbox): taraf, cephe, ordu, Kızıl Ay, komutan kuralı,
//! tohum. Arkada seçilen cephenin haritası yavaşça döner; her değişiklik
//! önizlemeyi yeniden kurar.

use bevy::prelude::*;
use bevy::ui::{BackgroundGradient, ColorStop, LinearGradient, RelativeCursorPosition};

use crate::board::HEAVEN_GOLD;
use crate::hud::{Art, BONE, DIM, Fonts, font, hint_rows};
use crate::lang;
use crate::sim::battle::{ArmySize, Front, Setup};
use crate::sim::campaign::Campaign;
use crate::sim::units::Side;
use crate::sound::{Cue, Sfx};
use crate::{Banner, Game, Mode, Screen};

const MODES: [Mode; 4] = [Mode::Play(Side::Heaven), Mode::Play(Side::Rebel), Mode::HotSeat, Mode::Watch];
const SIZES: [ArmySize; 3] = [ArmySize::Small, ArmySize::Medium, ArmySize::Large];
const ROWS: usize = 13;
/// Ayar satırları 0..SETTINGS; sonra eylemler.
const SETTINGS: usize = 7;
const ROW_BATTLE: usize = 7;
const ROW_CAMPAIGN: usize = 8;
const ROW_CONTINUE: usize = 9;
const ROW_LORE: usize = 10;
const ROW_DONATE: usize = 11;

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
    shop: bool,
    pub setup: Setup,
    pub mode: usize,
    pub cursor: usize,
}

impl MenuState {
    pub fn new(setup: Setup) -> Self {
        MenuState {
            shop: false,
            setup,
            mode: 0,
            cursor: ROW_BATTLE,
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
pub struct MenuArt;

/// `assets/ui/shattered-heaven.png` en/boy oranı (1672×941).
const ART_ASPECT: f32 = 1672.0 / 941.0;

fn mode_name(m: Mode) -> &'static str {
    match m {
        Mode::Play(Side::Heaven) => "Göksel Ordu (Michael)",
        Mode::Play(Side::Rebel) => "İsyan (Lucifer)",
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

fn row_text(m: &MenuState, i: usize, _game: &Game) -> Option<String> {
    let s = &m.setup;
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
            7 => format!("BATTLE‹   M · {}   T · Tutorial", s.mission.label(true)),
            8 => "CAMPAIGN".into(),
            9 if crate::store::exists() => "Resume".into(),
            9 => return None,
            10 => "New Creation‹Chronicles (Turkish)".into(),
            11 => "Buy me a coffee".into(),
            _ => "Quit".into(),
        });
    }
    Some(match i {
        0 => format!("Taraf‹ {} ›", mode_name(MODES[m.mode])),
        1 => format!("Cephe‹ {} ›", lang::front(s.front).to_owned() + if s.fog { " · O Sis" } else { "" }),
        2 => format!("Ordu‹ {} ›  Z · {}", size_name(s.size), ["Er", "Komutan", "Başmelek"][s.level as usize]),
        3 => format!("Kızıl Ay‹ {} ›", onoff(s.blood_moon)),
        4 if s.mission != Default::default() => "Zafer‹ Görev hedefi".into(),
        4 => format!("Komutan kuralı‹ {} ›  düşerse yenilgi", onoff(s.leader_rule)),
        5 => format!("Efendiler‹ {} ›", lords_name(s.lords)),
        6 => format!(
            "Tohum‹ {} ›  K · Yuva {}   F2 · Ayarlar",
            s.seed,
            crate::options::SLOT.load(std::sync::atomic::Ordering::Relaxed)
        ),
        7 => format!("TEK SAVAŞ‹   M · {}   T · Ders", s.mission.label(false)),
        8 => "SEFERE BAŞLA‹her seferde yeni bir gök haritası".into(),
        9 if crate::store::exists() => "Kaldığın yerden sürdür".into(),
        9 => return None,
        10 => "Yeni Yaratılış‹karakterler ve çağlar".into(),
        11 => "Bir kahve ısmarla‹buymeacoffee.com/padrosum".into(),
        _ => "Çık".into(),
    })
}

pub fn setup(mut commands: Commands, fonts: Res<Fonts>, art: Res<Art>, assets: Res<AssetServer>) {
    let f = &*fonts;
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            MenuRoot,
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            // Arka plan: yüksekliğe göre ölçeklenir, sağa yaslanır; pencere oranı
            // değişince esnemez, yalnız sol (karanlık) kenardan kırpılır.
            root.spawn((
                ImageNode::new(assets.load("ui/shattered-heaven.png")),
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    height: Val::Percent(100.0),
                    aspect_ratio: Some(ART_ASPECT),
                    ..default()
                },
                MenuArt,
            ));
            // Menü sütununun arkasında soldan sağa solan koyu perde: metin
            // meleğin kanadı üstüne gelse de okunur.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    width: Val::Px(700.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundGradient(vec![
                    LinearGradient::to_right(vec![
                        ColorStop::new(Color::srgba(0.02, 0.015, 0.02, 0.94), Val::Px(0.0)),
                        ColorStop::new(Color::srgba(0.02, 0.015, 0.02, 0.86), Val::Px(420.0)),
                        ColorStop::new(Color::srgba(0.02, 0.015, 0.02, 0.0), Val::Px(700.0)),
                    ])
                    .into(),
                ]),
            ));
            root.spawn((Node {
                width: Val::Px(540.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                padding: UiRect::axes(Val::Px(48.0), Val::Px(32.0)),
                row_gap: Val::Px(3.0),
                ..default()
            },))
                .with_children(|p| {

                    p.spawn((Text::new(lang::TITLE), font(&f.display, 34.0), TextColor(BONE), crate::hud::shadow()));
                    p.spawn((
                        Text::new(lang::SUBTITLE),
                        font(&f.display, 54.0),
                        TextColor(HEAVEN_GOLD),
                        crate::hud::shadow(),
                    ));
                    p.spawn((
                        Text::new(lang::AGE),
                        crate::options::Hint(lang::AGE.into()),
                        font(&f.regular, 17.0),
                        TextColor(DIM),
                        Node {
                            margin: UiRect::bottom(Val::Px(22.0)),
                            ..default()
                        },
                    ));
                    for i in 0..ROWS {
                        let big = i == ROW_BATTLE || i == ROW_CAMPAIGN;
                        p.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(12.0), Val::Px(if big { 10.0 } else { 5.0 })),
                                margin: UiRect::top(Val::Px(if i == ROW_BATTLE { 14.0 } else { 0.0 })),
                                border: UiRect::left(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            BorderColor::all(Color::NONE),
                            RelativeCursorPosition::default(),
                            MenuRow(i),
                        ))
                        .with_children(|r| {
                            r.spawn((
                                Text::new(""),
                                font(if big { &f.display } else { &f.bold }, if big { 24.0 } else { 18.0 }),
                                TextColor(BONE),
                                Node {
                                    min_width: if i < SETTINGS { Val::Px(150.0) } else { Val::Auto },
                                    ..default()
                                },
                                TextLayout {
                                    linebreak: LineBreak::NoWrap,
                                    ..default()
                                },
                                MenuKey,
                            ));
                            r.spawn((
                                Text::new(""),
                                font(
                                    if i >= ROW_CAMPAIGN { &f.regular } else { &f.bold },
                                    if i >= ROW_CAMPAIGN { 15.0 } else { 18.0 },
                                ),
                                TextColor(BONE),
                                TextLayout {
                                    linebreak: LineBreak::NoWrap,
                                    ..default()
                                },
                                Node {
                                    margin: UiRect::left(Val::Px(if i >= ROW_CAMPAIGN { 14.0 } else { 0.0 })),
                                    ..default()
                                },
                                MenuValue,
                            ));
                        });
                    }
                    p.spawn((
                        Text::new(""),
                        font(&f.regular, 16.0),
                        TextColor(BONE.with_alpha(0.85)),
                        Node {
                            margin: UiRect::top(Val::Px(22.0)),
                            max_width: Val::Px(460.0),
                            ..default()
                        },
                        MenuLore,
                    ));
                    p.spawn(Node {
                        margin: UiRect::top(Val::Px(18.0)),
                        ..default()
                    })
                    .with_children(|h| {
                        hint_rows(
                            h,
                            &art,
                            f,
                            &[&[("Yukarı/Aşağı", "seç"), ("Sol/Sağ", "değiştir"), ("Enter", "onayla"), ("2", "İkinci Çağ")]],
                            AlignItems::Start,
                        );
                    });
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
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut m: ResMut<MenuState>,
    mut game: ResMut<Game>,
    mut screen: ResMut<Screen>,
    mut banner: ResMut<Banner>,
    mut sfx: ResMut<Sfx>,
    rows: Query<(&MenuRow, &RelativeCursorPosition)>,
    mut exit: MessageWriter<AppExit>,
) {
    if keys.just_pressed(KeyCode::Digit2) && !m.shop {
        let s = Setup {
            chapter: 1,
            mission: crate::sim::orders::Mission::Gate,
            front: Front::Garden,
            ..m.setup
        };
        game.reset(s, MODES[m.mode]);
        game.started = true;
        *screen = Screen::Battle;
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
    let visible = |i: usize, _g: &Game| i != ROW_CONTINUE || crate::store::exists();
    let mut d = 0;
    let mut activate = false;
    if keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::KeyS) {
        let mut c = m.cursor;
        loop {
            c = (c + 1) % ROWS;
            if visible(c, &game) {
                break;
            }
        }
        m.cursor = c;
    }
    if keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::KeyW) {
        let mut c = m.cursor;
        loop {
            c = (c + ROWS - 1) % ROWS;
            if visible(c, &game) {
                break;
            }
        }
        m.cursor = c;
    }
    if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD) {
        d = 1;
    }
    if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA) {
        d = -1;
    }
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
        activate = true;
    }
    if keys.just_pressed(KeyCode::Escape) {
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
    for (row, cursor) in &rows {
        if cursor.cursor_over() && visible(row.0, &game) {
            m.cursor = row.0;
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
    if keys.just_pressed(KeyCode::KeyI)
        && let Some(h) = game.hover
    {
        let (x, y) = h.to_offset();
        let i = (y * 13 + x) as usize;
        if game.battle.throne() != Some(h) {
            m.setup.tiles[i] = match m.setup.tiles[i] {
                0 => 1,
                1 => 2,
                2 => 4,
                7 => 0,
                t => t + 1,
            };
            changed = true;
        }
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
        match m.cursor {
            ROW_BATTLE => {
                let mode = MODES[m.mode];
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
            12 => {
                exit.write(AppExit::Success);
            }
            _ => {}
        }
    }
}

pub fn show(
    time: Res<Time>,
    m: Res<MenuState>,
    game: Res<Game>,
    screen: Res<Screen>,
    mut root: Query<&mut Visibility, With<MenuRoot>>,
    mut art: Query<&mut Node, (With<MenuArt>, Without<MenuRow>)>,
    mut rows: Query<(&MenuRow, &Children, &mut BackgroundColor, &mut BorderColor, &mut Node)>,
    mut texts: Query<(&mut Text, &mut TextColor, Has<MenuValue>), (Without<MenuLore>, Or<(With<MenuKey>, With<MenuValue>)>)>,
    mut lore: Query<&mut Text, With<MenuLore>>,
) {
    let on = *screen == Screen::Menu;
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
    for (row, children, mut bg, mut border, mut node) in &mut rows {
        let text = row_text(&m, row.0, &game);
        let want_display = if text.is_some() { Display::Flex } else { Display::None };
        if node.display != want_display {
            node.display = want_display;
        }
        let sel = row.0 == m.cursor;
        bg.0 = if sel { Color::srgba(0.35, 0.20, 0.04, 0.32 + 0.10 * (time.elapsed_secs() * 2.2).sin()) } else { Color::NONE };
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
                col.0 = match row.0 {
                    0..SETTINGS if !is_value => DIM,
                    ROW_BATTLE | ROW_CAMPAIGN if !is_value => HEAVEN_GOLD,
                    ROW_CAMPAIGN | ROW_LORE | ROW_DONATE if is_value => DIM,
                    5 if is_value => crate::board::side_text(crate::sim::units::Side::Rebel),
                    ROW_DONATE => HEAVEN_GOLD,
                    12 => DIM,
                    0 if m.mode == 1 => crate::board::side_text(crate::sim::units::Side::Rebel),
                    _ => BONE,
                };
            }
        }
    }
    for mut t in &mut lore {
        let s = if m.shop {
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
                "M Görev   Y Haftalık   P Tekrar   J Ordu   I Harita",
                "M Mission   Y Weekly   P Replay   J Army   I Map",
            )
            .to_string()
        };
        if t.0 != s {
            t.0 = s;
        }
    }
}
