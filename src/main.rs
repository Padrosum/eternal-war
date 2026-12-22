// Sürüm derlemesinde Windows konsol penceresi açılmasın.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// Bevy sistemleri parametrelerini tek tek ister; sınır burada anlamsız.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

//! The Being One: Eternal War. Yeni Yaratılış'ın birinci çağında göklerdeki
//! isyan, cephe cephe: altıgen tahtada sıra tabanlı savaş, d6 zar havuzu.
//! Görüntü Infernal Till'in PS2 hattı ve modelleriyle.

macro_rules! localized {($tr:literal,$en:literal $(,$arg:expr)* $(,)?)=>{if crate::lang::en(){format!($en $(,$arg)*)}else{format!($tr $(,$arg)*)}};}
mod anim;
mod board;
mod dice;
mod duel;
mod league;
mod sky;
mod lights;
mod options;
// Blender'ın yazdığı yüz dönmeleri: 0.707107 gibi değerler sabit değil, ölçümdür.
#[allow(clippy::approx_constant)]
mod dice_faces;
mod fx;
mod harita;
mod hud;
mod kitap;
mod lake;
mod lang;
mod lore;
mod menu;
mod ps2;
mod rec;
mod sefer;
mod sim;
mod sound;
mod store;

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PresentMode, WindowResolution};

use sim::battle::{Battle, Combat, Setup};
use sim::units::Side;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Control {
    Human,
    Ai,
}

/// Kim oynuyor: tek taraf insan, iki oyuncu sıcak koltuk ya da izleme.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Play(Side),
    HotSeat,
    Watch,
}

impl Mode {
    pub fn control(self) -> [Control; 2] {
        match self {
            Mode::Play(Side::Heaven) => [Control::Human, Control::Ai],
            Mode::Play(Side::Rebel) => [Control::Ai, Control::Human],
            Mode::HotSeat => [Control::Human, Control::Human],
            Mode::Watch => [Control::Ai, Control::Ai],
        }
    }
}

#[derive(Resource)]
pub struct Game {
    pub officer: Option<usize>,
    pub duel: Option<duel::Client>,
    pub playback: Option<std::collections::VecDeque<sim::ai::Action>>,
    pub lesson: Option<usize>,
    pub battle: Battle,
    pub mode: Mode,
    pub selected: Option<u32>,
    pub hover: Option<sim::hex::Hex>,
    pub log: Vec<String>,
    /// Değişince tahta baştan kurulur.
    pub generation: u32,
    pub ai_wait: f32,
    /// Savaş başladı mı (menüde arka plandaki tahta yalnız önizleme).
    pub started: bool,
    /// Bu savaşta oynanan eylemler (kayıt bunları yeniden oynatır).
    pub actions: Vec<sim::ai::Action>,
    /// Menünün ayarları; seferde sonraki cephelerin temeli.
    pub base: Setup,
    pub campaign: Option<sim::campaign::Campaign>,
    /// Biten savaş sefere işlendi mi.
    pub recorded: bool,
}

impl Game {
    pub fn new(setup: Setup, mode: Mode) -> Game {
        Game {
            officer: None,
            duel: None,
            playback: None,
            lesson: None,
            battle: Battle::new(setup),
            mode,
            selected: None,
            hover: None,
            log: Vec::new(),
            generation: 1,
            ai_wait: 0.6,
            started: false,
            actions: Vec::new(),
            base: setup,
            campaign: None,
            recorded: false,
        }
    }

    pub fn reset(&mut self, setup: Setup, mode: Mode) {
        let generation = self.generation + 1;
        *self = Game::new(setup, mode);
        self.generation = generation;
    }

    pub fn control(&self, side: Side) -> Control {
        self.mode.control()[side.index()]
    }

    pub fn sees(&self, u: &sim::battle::Unit) -> bool {
        match self.mode {
            Mode::Play(side) => self.battle.visible(side, u),
            Mode::HotSeat => self.battle.visible(self.battle.active, u),
            Mode::Watch => true,
        }
    }
    pub fn human_turn(&self) -> bool {
        if let Some(client) = &self.duel {
            return self.started && self.battle.winner.is_none() && client.seat == Some(self.battle.active) && !client.pending;
        }
        self.started && self.battle.winner.is_none() && self.control(self.battle.active) == Control::Human
    }

    pub fn push_log(&mut self, line: String) {
        self.log.push(line);
        if self.log.len() > 40 {
            self.log.remove(0);
        }
    }

    pub fn unit_name(&self, id: u32) -> String {
        self.battle
            .units
            .iter()
            .find(|u| u.id == id)
            .map(|u| lang::unit_title(&self.battle, u.kind).to_string())
            .unwrap_or_default()
    }
}

#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Menu,
    Battle,
    /// Sefer haritası: cepheler, sonuçlar, taşınanlar, son.
    Campaign,
    /// Yeni Yaratılış: karakterler ve çağlar.
    Lore,
}

/// Ekranın ortasında kısa süre görünen büyük duyuru (tur başı, Kızıl Ay, ihanet).
#[derive(Resource, Default)]
pub struct Banner {
    pub text: String,
    pub sub: String,
    pub color: Color,
    pub ttl: f32,
}

impl Banner {
    pub fn show(&mut self, text: impl Into<String>, sub: impl Into<String>, color: Color, ttl: f32) {
        self.text = text.into();
        self.sub = sub.into();
        self.color = color;
        self.ttl = ttl;
    }
}

/// Son çarpışma (arayüzdeki zar dökümü için).
#[derive(Resource, Default)]
pub struct LastCombat(pub Option<Combat>);

/// `EW_SHOT=dosya.png`: kendi kendine oynar, ekran görüntüsü alır, kapanır.
#[derive(Resource)]
pub struct Shot {
    pub path: Option<String>,
    stage: u8,
}

impl Shot {
    pub fn active(&self) -> bool {
        self.path.is_some()
    }
}

pub fn env<T: std::str::FromStr>(key: &str) -> Option<T> {
    std::env::var(key).ok().and_then(|v| v.parse().ok())
}

fn main() {
    let shot_path = std::env::var("EW_SHOT").ok().filter(|s| !s.is_empty());
    let recording = rec::Rec::from_env();
    let shot_mode = shot_path.is_some() || recording.is_some();
    let rec_mode = recording.is_some();
    let seed = if shot_mode {
        env("EW_SEED").unwrap_or(4)
    } else {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64 % 100_000)
            .unwrap_or(7)
    };
    let mut setup = Setup { seed, ..Setup::default() };
    if shot_mode && let Some(n @ 4..=6) = env::<u8>("EW_SHOT_CHAPTER") {
        setup.chapter = n;
        setup.mission = sim::orders::Mission::Crown;
    }
    if let Some(f) = env::<usize>("EW_FRONT") {
        setup.front = sim::battle::Front::ALL[f.min(3)];
    }
    if let Some(m) = env::<usize>("EW_MISSION").and_then(|i| sim::orders::Mission::ALL.get(i)) {
        setup.mission = *m;
    }
    if let Ok(addr) = std::env::var("EW_LISTEN") {
        if let Err(e) = duel::serve(addr, setup) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    store::init();
    let shot_screen = std::env::var("EW_SHOT_SCREEN").ok();
    let mut screen = match (shot_mode, shot_screen.as_deref()) {
        (true, Some("menu" | "setup" | "editor")) | (false, _) => Screen::Menu,
        (true, Some("sefer")) => Screen::Campaign,
        (true, Some("kitap")) => Screen::Lore,
        _ => Screen::Battle,
    };
    let mut game = Game::new(setup, if shot_mode { Mode::Watch } else { Mode::Play(Side::Heaven) });
    if let Ok(addr) = std::env::var("EW_CONNECT") {
        let Some((client, initial)) = duel::Client::join(&addr, std::env::var("EW_INVITE").unwrap_or_default()) else {
            eprintln!("Bağlantı veya davet kodu geçersiz.");
            std::process::exit(1);
        };
        setup = initial;
        game.reset(setup, client.seat.map_or(Mode::Watch, Mode::Play));
        game.duel = Some(client);
        screen = Screen::Battle;
    }
    game.started = screen == Screen::Battle;
    // çekimde Kızıl Ay'ı zorla (kan yağmuru denemesi)
    if env::<u8>("EW_SHOT_MOON").is_some() {
        game.battle.blood_moon = true;
    }
    if screen == Screen::Campaign {
        sefer::demo(&mut game, env("EW_SHOT_FRONTS").unwrap_or(2));
    }

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    name: Some("eternal-war".into()),
                    title: "The Being One: Eternal War".into(),
                    resolution: if rec_mode {
                        WindowResolution::new(1920, 1080)
                    } else if shot_mode {
                        WindowResolution::new(1600, 900)
                    } else {
                        WindowResolution::new(1280, 720)
                    },
                    resizable: !shot_mode,
                    present_mode: if shot_mode { PresentMode::AutoNoVsync } else { PresentMode::AutoVsync },
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                file_path: resolve_assets_path(),
                ..default()
            }),
    )
    .add_plugins(ps2::Ps2Plugin)
    .insert_resource(ClearColor(Color::srgb(0.95, 0.8, 0.6)))
    .insert_resource(game)
    .insert_resource(screen)
    .insert_resource(menu::MenuState::new(setup))
    .insert_resource(Shot { path: shot_path, stage: 0 })
    .init_resource::<options::Options>()
    .add_systems(Startup, options::spawn.after(hud::setup))
    .add_systems(PreUpdate, options::controls.after(bevy::input::InputSystems))
    .init_resource::<Banner>()
    .init_resource::<LastCombat>()
    .init_resource::<dice::DiceShow>()
    .init_resource::<board::CamRig>()
    .init_resource::<board::Focus>()
    .init_resource::<board::Weather>()
    .init_resource::<fx::FxQueue>()
    .add_systems(
        Startup,
        (
            board::setup,
            dice::setup,
            hud::setup,
            menu::setup,
            sefer::setup,
            kitap::setup,
            fx::setup,
            lake::setup,
            sound::setup,
        )
            .chain(),
    )
    .add_systems(
        Update,
        (
            (
                board::rebuild,
                board::camera_control,
                board::pick,
                menu::input.run_if(in_menu),
                kitap::input,
                sefer::input.run_if(in_campaign),
                board::input.run_if(in_battle),
                board::ai_drive.run_if(in_battle),
                board::pump_events,
                sefer::after_battle,
                board::walk,
                board::sync_units,
                board::marks,
                lake::spawn,
                lake::animate,
            )
                .chain()
                .run_if(options::closed),
            (
                board::find_joints,
                board::animate_joints,
                board::weather,
                dice::run,
                hud::update,
                hud::banner,
                hud::verdict,
                hud::labels,
                menu::show,
                menu::editor,
                sefer::show,
                kitap::show,
                (
                    fx::spawn,
                    fx::particles,
                    fx::shapes,
                    fx::ambient,
                    fx::kick_camera,
                    fx::halos,
                    fx::threats,
                    fx::captures,
                    fx::blood_rain,
                )
                    .chain(),
                lights::drive,
                sound::play,
            )
                .chain(),
        )
            .chain(),
    )
    .add_systems(Startup, sky::setup)
    .add_systems(Update, sky::update)
    .add_systems(Update, (shot_capture, tick_banner, options::hints));
    if let Some(r) = recording {
        rec::install(&mut app, r);
    }
    app.run();
}

fn in_menu(screen: Res<Screen>) -> bool {
    *screen == Screen::Menu
}

fn in_campaign(screen: Res<Screen>) -> bool {
    *screen == Screen::Campaign
}

fn in_battle(screen: Res<Screen>) -> bool {
    *screen == Screen::Battle
}

fn tick_banner(time: Res<Time>, mut banner: ResMut<Banner>) {
    if banner.ttl > 0.0 {
        banner.ttl -= time.delta_secs();
    }
}

fn shot_capture(mut commands: Commands, time: Res<Time>, mut shot: ResMut<Shot>) {
    let Some(path) = shot.path.clone() else { return };
    let t = time.elapsed_secs();
    let at: f32 = env("EW_SHOT_TIME").unwrap_or(8.0);
    if shot.stage == 0 && t > at {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        shot.stage = 1;
    } else if shot.stage == 1 && t > at + 1.5 {
        commands.write_message(AppExit::Success);
        shot.stage = 2;
    }
}

fn resolve_assets_path() -> String {
    let exe_assets = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|dir| dir.join("assets")));
    let candidates = [
        Some(Path::new("assets").to_path_buf()),
        exe_assets,
        Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")),
    ];
    for candidate in candidates.into_iter().flatten() {
        if let Ok(path) = candidate.canonicalize()
            && path.is_dir()
        {
            return path.to_string_lossy().into_owned();
        }
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").to_string_lossy().into_owned()
}
