use super::*;
use bevy::window::{MonitorSelection, WindowMode};
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
pub static LINES: AtomicU8 = AtomicU8::new(1);
pub static SLOT: AtomicU8 = AtomicU8::new(1);
#[derive(Resource)]
pub struct Options {
    pub open: bool,
    pub values: [u8; 9],
    row: usize,
    pub cursor: Option<sim::hex::Hex>,
}
impl Default for Options {
    fn default() -> Self {
        Self { open: false, values: [4, 4, 0, 0, 1, 1, 0, 0, 0], row: 0, cursor: None }
    }
}
const LIMIT: [u8; 9] = [5, 5, 2, 3, 3, 4, 2, 3, 3];
const SIZE: [(u32, u32); 3] = [(1280, 720), (1600, 900), (1920, 1080)];
impl Options {
    pub fn skill(&self) -> KeyCode {
        [KeyCode::KeyF, KeyCode::KeyG, KeyCode::KeyR][self.values[7] as usize]
    }
    pub fn end(&self) -> KeyCode {
        [KeyCode::Space, KeyCode::KeyT, KeyCode::KeyN][self.values[8] as usize]
    }
    pub fn en(&self) -> bool {
        self.values[6] == 1
    }
    fn text(&self) -> String {
        let labels = if self.en() {
            ["Effects", "Music", "Fullscreen", "Window", "PS2 lines", "Speed", "Language", "Skill", "End turn"]
        } else {
            ["Efekt", "Müzik", "Tam ekran", "Pencere", "PS2 satır", "Hız", "Dil", "Yetenek", "Tur sonu"]
        };
        let mut s = if self.en() { "SETTINGS   ·   ↑ ↓   ‹ ›   F2\n\n" } else { "AYARLAR   ·   ↑ ↓   ‹ ›   F2\n\n" }.to_string();
        for (i, &v) in self.values.iter().enumerate() {
            let value = match i {
                0 | 1 => format!("{}%", v * 25),
                2 => ["−", "+"][v as usize].into(),
                3 => format!("{} × {}", SIZE[v as usize].0, SIZE[v as usize].1),
                4 => [240, 300, 540][v as usize].to_string(),
                5 => format!("{}×", 0.5 + 0.5 * v as f32),
                6 => ["Türkçe", "English"][v as usize].into(),
                7 => format!("{:?}", self.skill()).replace("Key", ""),
                _ => format!("{:?}", self.end()).replace("Key", ""),
            };
            s.push_str(&format!("{}   {}    ‹ {} ›\n", if i == self.row { "◆" } else { "  " }, labels[i], value));
        }
        s
    }
}
#[derive(Component)]
pub struct Panel;
pub fn spawn(mut commands: Commands, fonts: Res<hud::Fonts>) {
    commands.spawn((
        Panel,
        Text::new(""),
        hud::font(&fonts.bold, 23.),
        TextColor(hud::BONE),
        BackgroundColor(Color::srgb(0.08, 0.045, 0.035)),
        GlobalZIndex(80),
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(12.),
            left: Val::Percent(32.),
            width: Val::Px(460.),
            padding: UiRect::all(Val::Px(32.)),
            ..default()
        },
    ));
}
pub fn controls(
    mut o: ResMut<Options>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    screen: Res<Screen>,
    mut game: ResMut<Game>,
    mut windows: Query<&mut Window>,
    mut clock: ResMut<Time<Virtual>>,
    mut panel: Query<(&mut Text, &mut Visibility), With<Panel>>,
    mut init: Local<bool>,
) {
    use GamepadButton::*;
    use KeyCode::*;
    let path = store::path().map(|p| p.with_file_name("options.txt"));
    let first = !*init;
    *init = true;
    if first && let Some(t) = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok()) {
        for (i, v) in t.split_whitespace().take(9).enumerate() {
            if let Ok(n) = v.parse::<u8>()
                && n < LIMIT[i]
            {
                o.values[i] = n;
            }
        }
    }
    if mouse.just_pressed(MouseButton::Left) || mouse.just_pressed(MouseButton::Right) {
        o.cursor = None;
    }
    for pad in &pads {
        let tactical = *screen == Screen::Battle && !o.open && game.battle.winner.is_none();
        for (button, key) in [
            (Start, F2),
            (East, Escape),
            (North, o.skill()),
            (West, Tab),
            (RightTrigger, o.end()),
            (LeftTrigger, KeyV),
            (South, Enter),
            (DPadLeft, ArrowLeft),
            (DPadRight, ArrowRight),
            (DPadUp, ArrowUp),
            (DPadDown, ArrowDown),
        ] {
            if !pad.just_pressed(button) {
                continue;
            }
            if tactical && button == South {
                mouse.press(MouseButton::Left);
                mouse.release(MouseButton::Left);
                continue;
            }
            if tactical && matches!(button, DPadLeft | DPadRight | DPadDown | DPadUp) {
                let (x, y) = o.cursor.or(game.hover).unwrap_or(sim::hex::Hex::from_offset(6, 4)).to_offset();
                o.cursor = Some(sim::hex::Hex::from_offset(
                    (x + (button == DPadRight) as i32 - (button == DPadLeft) as i32).clamp(0, 12),
                    (y + (button == DPadDown) as i32 - (button == DPadUp) as i32).clamp(0, 8),
                ));
                continue;
            }
            keys.press(key);
            keys.release(key);
        }
    }
    let old = (o.open, o.row, o.values);
    if keys.just_pressed(F2) || (o.open && keys.just_pressed(Escape)) {
        o.open = !o.open;
        keys.clear_just_pressed(Escape);
    }
    if o.open && keys.any_just_pressed([ArrowLeft, ArrowRight, ArrowUp, ArrowDown]) {
        o.row = (o.row + 9 + keys.just_pressed(ArrowDown) as usize - keys.just_pressed(ArrowUp) as usize) % 9;
        let i = o.row;
        o.values[i] = (o.values[i] + LIMIT[i] + keys.just_pressed(ArrowRight) as u8 - keys.just_pressed(ArrowLeft) as u8) % LIMIT[i];
    }
    if first || old != (o.open, o.row, o.values) {
        if !first
            && old.2 != o.values
            && !store::disabled()
            && let Some(p) = path
        {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(p, o.values.map(|v| v.to_string()).join(" "));
        }
        if let Ok((mut t, mut vis)) = panel.single_mut() {
            *vis = if o.open { Visibility::Visible } else { Visibility::Hidden };
            t.0 = o.text();
        }
        if !store::disabled()
            && let Ok(mut w) = windows.single_mut()
        {
            let mode = if o.values[2] == 1 { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
            if w.mode != mode {
                w.mode = mode;
            }
            if o.values[2] == 0 && (first || o.open && o.row == 3) {
                let (a, b) = SIZE[o.values[3] as usize];
                w.resolution.set(a as f32, b as f32);
            }
        }
        LINES.store(o.values[4], Relaxed);
        lang::EN.store(o.en(), Relaxed);
        clock.set_relative_speed(0.5 + o.values[5] as f32 * 0.5);
    }
    if *screen != Screen::Battle && o.cursor.is_some() {
        o.cursor = None;
    }
    if !o.open && *screen == Screen::Menu && keys.just_pressed(KeyCode::KeyK) {
        SLOT.store(SLOT.load(Relaxed) % 3 + 1, Relaxed);
        store::init();
    }
    if *screen == Screen::Battle
        && let Some(h) = o.cursor
    {
        game.hover = Some(h);
    }
}
pub fn closed(o: Res<Options>) -> bool {
    !o.open
}
#[derive(Component)]
pub struct Hint(pub String);
pub fn hints(mut labels: Query<(&Hint, &mut Text)>) {
    for (hint, mut text) in &mut labels {
        let tr = hint.0.as_str();
        let s = if lang::en() {
            match tr {
                lang::AGE => "First Age · Rebellion in Heaven",
                lang::CAMPAIGN => "FIRST AGE CAMPAIGN",
                "Sol tık" => "Left click",
                "Sağ tık" => "Right click",
                "seç · yürü · saldır" => "select · move · attack",
                "bırak" => "cancel",
                "sıradaki" => "next",
                "kaydır" => "pan",
                "döndür" => "rotate",
                "Tekerlek" => "Wheel",
                "yakınlaş" => "zoom",
                "menü" => "menu",
                "Yukarı/Aşağı" => "Up/Down",
                "seç" => "select",
                "Sol/Sağ" => "Left/Right",
                "değiştir" => "change",
                "onayla" => "confirm",
                "bağış" => "donate",
                "hedef seç" => "pick target",
                "hedef" => "target",
                "savaşa" => "battle",
                _ => tr,
            }
        } else {
            tr
        };
        if text.0 != s {
            text.0 = s.into();
        }
    }
}
