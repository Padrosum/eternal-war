//! Tahta: karolar, birlikler, kamera, fareyle seçim, işaretler, yürüyüş,
//! kanat/baş canlandırması, gök ışığı ve Kızıl Ay. Kurallar `sim`'de; bu
//! modül yalnız gösterir ve oyuncunun ya da yapay zekânın eylemini iletir.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::camera::Exposure;
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::light::GlobalAmbientLight;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::dice::DiceShow;
use crate::fx::{Fx, FxQueue};
use crate::lang;
use crate::ps2::{Canvas, Ps2Fx, camera_bundle};
use crate::sim::ai::{self, Action};
use crate::sim::battle::Event;
use crate::sim::hex::{Hex, SQRT3};
use crate::sim::units::{Kind, Side, Terrain};
use crate::sound::{Cue, Sfx};
use crate::{Banner, Control, Game, LastCombat, Screen};

pub const HEAVEN_GOLD: Color = Color::srgb(1.0, 0.8, 0.32);
pub const REBEL_RED: Color = Color::srgb(0.9, 0.12, 0.08);

/// Koyu levha üstünde okunan taraf rengi (yazılar için).
pub fn side_text(s: Side) -> Color {
    match s {
        Side::Heaven => HEAVEN_GOLD,
        Side::Rebel => Color::srgb(1.0, 0.45, 0.36),
    }
}

pub fn side_color(s: Side) -> Color {
    match s {
        Side::Heaven => HEAVEN_GOLD,
        Side::Rebel => REBEL_RED,
    }
}

#[derive(Component)]
pub struct MainCamera;

#[derive(Component)]
pub struct Sun;

/// Tahta yeniden kurulurken silinen her şey.
#[derive(Component)]
pub struct BoardItem;

#[derive(Component)]
pub struct UnitView {
    pub id: u32,
    pub side: Side,
    dying: Option<f32>,
    /// Bakış yönü (y ekseni etrafında); yürürken ve saldırırken döner.
    pub yaw: f32,
    phase: f32,
}

#[derive(Component)]
pub struct Ring;

#[derive(Component)]
pub struct Walk {
    path: Vec<Vec3>,
    at: usize,
}

/// Darbe alan birliğin kısa sarsılması.
#[derive(Component)]
pub struct Shake(pub f32);

#[derive(Component)]
pub struct HexMark(pub Hex);

#[derive(Resource)]
pub struct Kit {
    marks: [Handle<StandardMaterial>; 5],
    hex_mesh: Handle<Mesh>,
    ring_mesh: Handle<Mesh>,
    rings: [Handle<StandardMaterial>; 2],
}

#[derive(Resource)]
pub struct CamRig {
    pub target: Vec2,
    pub yaw: f32,
    yaw_now: f32,
    pub dist: f32,
    dist_now: f32,
}

impl Default for CamRig {
    fn default() -> Self {
        CamRig { target: Vec2::new(10.0, 6.0), yaw: 0.0, yaw_now: 0.0, dist: 13.5, dist_now: 13.5 }
    }
}

/// Gök ışığının Kızıl Ay'a geçişi (0 altın, 1 kan).
#[derive(Resource, Default)]
pub struct Weather {
    pub moon: f32,
}

pub fn hex_pos(h: Hex) -> Vec3 {
    let (x, z) = h.world();
    Vec3::new(x, 0.0, z)
}

fn scene(assets: &AssetServer, file: String) -> Handle<WorldAsset> {
    assets.load(GltfAssetLabel::Scene(0).from_asset(file))
}

fn model_scale(k: Kind) -> f32 {
    match k {
        Kind::Imp => 0.72,
        Kind::Michael | Kind::Lucifer => 0.6,
        Kind::EyeBeast | Kind::Hooded => 0.52,
        k if k.stats().hero => 0.55,
        _ => 0.5,
    }
}

fn hex_mesh(r: f32) -> Mesh {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};
    let mut pos = vec![[0.0, 0.0, 0.0]];
    for k in 0..6 {
        let a = (30.0 + 60.0 * k as f32).to_radians();
        pos.push([r * a.cos(), 0.0, r * a.sin()]);
    }
    let mut idx = Vec::new();
    for k in 0..6u32 {
        idx.extend([0, 1 + (k + 1) % 6, 1 + k]);
    }
    let n = pos.len();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; n])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; n])
        .with_inserted_indices(Indices::U32(idx))
}

pub fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    canvas: Res<Canvas>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let glow = |c: Color, a: f32| StandardMaterial {
        base_color: c.with_alpha(a),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        ..default()
    };
    let kit = Kit {
        marks: [
            materials.add(glow(Color::srgb(0.55, 0.85, 1.0), 0.32)), // hareket
            materials.add(glow(Color::srgb(1.0, 0.15, 0.08), 0.45)), // saldırı
            materials.add(glow(Color::WHITE, 0.22)),                 // fare
            materials.add(glow(HEAVEN_GOLD, 0.55)),                  // seçili
            materials.add(glow(Color::srgb(0.9, 0.9, 0.9), 0.12)),   // hazır birlik
        ],
        hex_mesh: meshes.add(hex_mesh(0.9)),
        ring_mesh: meshes.add(Annulus::new(0.5, 0.62)),
        rings: [materials.add(glow(HEAVEN_GOLD, 0.9)), materials.add(glow(REBEL_RED, 0.9))],
    };
    commands.insert_resource(kit);

    commands.spawn((WorldAssetRoot(scene(&assets, "models/sky.glb".into())), Transform::from_xyz(9.0, 0.0, 6.0)));
    commands.insert_resource(GlobalAmbientLight { color: Color::srgb(1.0, 0.9, 0.75), brightness: 380.0, ..default() });
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.9, 0.72), illuminance: 3200.0, shadow_maps_enabled: false, ..default() },
        Transform::from_xyz(-6.0, 14.0, -4.0).looking_at(Vec3::ZERO, Vec3::Y),
        Sun,
    ));
    commands.spawn((
        Camera3d::default(),
        camera_bundle(&canvas),
        Projection::Perspective(PerspectiveProjection { fov: 42f32.to_radians(), near: 0.1, far: 400.0, ..default() }),
        Exposure::BLENDER,
        DistanceFog {
            color: Color::srgb(0.98, 0.84, 0.62),
            directional_light_color: Color::NONE,
            directional_light_exponent: 8.0,
            falloff: FogFalloff::Linear { start: 30.0, end: 170.0 },
        },
        Transform::from_xyz(10.0, 14.0, 18.0).looking_at(Vec3::new(10.0, 0.0, 6.0), Vec3::Y),
        MainCamera,
    ));
}

/// `Game.generation` değişince tahtayı (karolar, işaretler, birlikler) baştan kurar.
pub fn rebuild(
    mut commands: Commands,
    assets: Res<AssetServer>,
    game: Res<Game>,
    kit: Res<Kit>,
    old: Query<Entity, With<BoardItem>>,
    mut rig: ResMut<CamRig>,
    mut built: Local<u32>,
) {
    if *built == game.generation {
        return;
    }
    *built = game.generation;
    for e in &old {
        commands.entity(e).despawn();
    }
    let b = &game.battle;
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for (h, t) in &b.map {
        let p = hex_pos(*h);
        lo = lo.min(p.xz());
        hi = hi.max(p.xz());
        let variant = (h.q * 7 + h.r * 13).rem_euclid(2);
        let turn = (h.q * 3 + h.r * 5).rem_euclid(6) as f32 * PI / 3.0;
        // taht hep doğuya (isyana) bakar
        let turn = if *t == Terrain::Throne { -FRAC_PI_2 } else { turn };
        commands.spawn((
            WorldAssetRoot(scene(&assets, format!("models/tiles/{}_{variant}.glb", t.model()))),
            Transform::from_translation(p).with_rotation(Quat::from_rotation_y(turn)),
            BoardItem,
        ));
        commands.spawn((
            Mesh3d(kit.hex_mesh.clone()),
            MeshMaterial3d(kit.marks[2].clone()),
            Transform::from_translation(p + Vec3::Y * 0.04),
            Visibility::Hidden,
            HexMark(*h),
            BoardItem,
        ));
    }
    rig.target = (lo + hi) / 2.0;
    for u in &b.units {
        if !u.alive() {
            continue;
        }
        spawn_unit(&mut commands, &assets, &kit, u.id, u.kind, u.side, u.hex);
    }
}

fn spawn_unit(commands: &mut Commands, assets: &AssetServer, kit: &Kit, id: u32, kind: Kind, side: Side, at: Hex) {
    let yaw = if side == Side::Heaven { FRAC_PI_2 } else { -FRAC_PI_2 };
    let s = model_scale(kind);
    commands
        .spawn((
            UnitView { id, side, dying: None, yaw, phase: id as f32 * 1.37 },
            Transform::from_translation(hex_pos(at)),
            Visibility::default(),
            BoardItem,
        ))
        .with_children(|p| {
            p.spawn((
                WorldAssetRoot(scene(assets, format!("models/{}.glb", kind.model()))),
                Transform::from_scale(Vec3::splat(s)).with_rotation(Quat::from_rotation_y(yaw)),
            ));
            p.spawn((
                Mesh3d(kit.ring_mesh.clone()),
                MeshMaterial3d(kit.rings[side.index()].clone()),
                Transform::from_xyz(0.0, 0.05, 0.0).with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
                Ring,
            ));
        });
}

// ------------------------------------------------------------ kamera ve fare

pub fn camera_control(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    scroll: Res<AccumulatedMouseScroll>,
    screen: Res<Screen>,
    mut rig: ResMut<CamRig>,
    mut cam: Query<&mut Transform, With<MainCamera>>,
    rec: Option<Res<crate::rec::Rec>>,
) {
    let dt = time.delta_secs();
    // fragman kaydı: betikli kamera yolu
    if let Some((target, yaw, dist, pitch)) = rec.as_ref().and_then(|r| r.camera(time.elapsed_secs()))
        && let Ok(mut t) = cam.single_mut()
    {
        let back = Quat::from_rotation_y(yaw) * Vec3::new(0.0, pitch.sin(), pitch.cos());
        *t = Transform::from_translation(target + back * dist).looking_at(target, Vec3::Y);
        return;
    }
    if *screen != Screen::Battle {
        rig.yaw += dt * 0.06;
    } else {
        let mut pan = Vec2::ZERO;
        if keys.any_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) {
            pan.y -= 1.0;
        }
        if keys.any_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) {
            pan.y += 1.0;
        }
        if keys.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]) {
            pan.x -= 1.0;
        }
        if keys.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]) {
            pan.x += 1.0;
        }
        let rot = Vec2::from_angle(-rig.yaw_now);
        let step = rot.rotate(pan) * dt * rig.dist_now * 0.9;
        rig.target += step;
        rig.target = rig.target.clamp(Vec2::new(-2.0, -2.0), Vec2::new(24.0, 14.0));
        if keys.just_pressed(KeyCode::KeyQ) {
            rig.yaw -= PI / 3.0;
        }
        if keys.just_pressed(KeyCode::KeyE) {
            rig.yaw += PI / 3.0;
        }
        rig.dist = (rig.dist - scroll.delta.y * 1.2).clamp(8.0, 26.0);
    }
    let k = (dt * 6.0).min(1.0);
    rig.yaw_now += (rig.yaw - rig.yaw_now) * k;
    rig.dist_now += (rig.dist - rig.dist_now) * k;
    let Ok(mut t) = cam.single_mut() else { return };
    let pitch = 52f32.to_radians();
    let target = Vec3::new(rig.target.x, 0.0, rig.target.y);
    let back = Quat::from_rotation_y(rig.yaw_now) * Vec3::new(0.0, pitch.sin(), pitch.cos());
    *t = Transform::from_translation(target + back * rig.dist_now).looking_at(target, Vec3::Y);
}

/// Pencere imleci → tuval pikseli (tuval pencereye oranı korunarak sığdırılır).
pub fn window_to_canvas(window: &Window, canvas: UVec2, p: Vec2) -> Vec2 {
    let c = canvas.as_vec2();
    let s = (window.width() / c.x).min(window.height() / c.y);
    let off = (Vec2::new(window.width(), window.height()) - c * s) / 2.0;
    (p - off) / s
}

pub fn canvas_to_window(window: &Window, canvas: UVec2, p: Vec2) -> Vec2 {
    let c = canvas.as_vec2();
    let s = (window.width() / c.x).min(window.height() / c.y);
    let off = (Vec2::new(window.width(), window.height()) - c * s) / 2.0;
    off + p * s
}

pub fn pick(
    opts: Res<crate::options::Options>,
    window: Query<&Window, With<PrimaryWindow>>,
    cam: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    canvas: Res<Canvas>,
    mut game: ResMut<Game>,
) {
    if opts.cursor.is_some() {
        return;
    }
    let hover = (|| {
        let window = window.single().ok()?;
        let cursor = window.cursor_position()?;
        let (camera, gt) = cam.single().ok()?;
        let p = window_to_canvas(window, canvas.size, cursor);
        let ray = camera.viewport_to_world(gt, p).ok()?;
        if ray.direction.y.abs() < 1e-4 {
            return None;
        }
        let t = -ray.origin.y / ray.direction.y;
        if t <= 0.0 {
            return None;
        }
        let hit = ray.origin + *ray.direction * t;
        let h = Hex::from_world(hit.x, hit.z);
        game.battle.map.contains_key(&h).then_some(h)
    })();
    if game.hover != hover {
        game.hover = hover;
    }
}

// ------------------------------------------------------------ eylemler

/// Yürüyüşü başlatır: birlik yolu karo karo izler.
fn start_walk(commands: &mut Commands, views: &Query<(Entity, &UnitView)>, id: u32, path: &[Hex]) {
    if let Some((e, _)) = views.iter().find(|(_, v)| v.id == id) {
        commands.entity(e).insert(Walk { path: path.iter().map(|h| hex_pos(*h)).collect(), at: 1 });
    }
}

fn do_action(
    action: Action,
    game: &mut Game,
    commands: &mut Commands,
    views: &Query<(Entity, &UnitView)>,
    dice: &mut DiceShow,
    last: &mut LastCombat,
    sfx: &mut Sfx,
    fx: &mut FxQueue,
) {
    match action {
        Action::Deploy { unit, to } => {
            if game.battle.deploy(unit, to) {
                game.actions.push(action);
                game.selected = None;
            }
        }
        Action::Skill { unit, to } => {
            if game.battle.cast(unit, to) {
                game.actions.push(action);
                let u = game.battle.unit(unit).unwrap();
                let line = format!("{} · {}", lang::kind(u.kind), lang::skill(u.kind).unwrap());
                game.push_log(line);
                game.selected = None;
                sfx.play(Cue::Turn, 0.6, 1.25);
            }
        }
        Action::Move { unit, to } => {
            if let Some(path) = game.battle.move_unit(unit, to) {
                game.actions.push(action);
                start_walk(commands, views, unit, &path);
                sfx.play(Cue::Step, 0.5, 1.0);
            }
        }
        Action::Attack { unit, target } => {
            if let Some(c) = game.battle.attack(unit, target) {
                game.actions.push(action);
                let a = game.battle.units.iter().find(|u| u.id == c.attacker).map(|u| u.side).unwrap_or(Side::Heaven);
                let d = game.battle.units.iter().find(|u| u.id == c.defender).map(|u| u.side).unwrap_or(Side::Rebel);
                let line = if lang::en() {
                    format!("{} » {} · {} damage", game.unit_name(c.attacker), game.unit_name(c.defender), c.strike.damage)
                } else {
                    format!(
                        "{} » {}: {} hasar{}",
                        game.unit_name(c.attacker),
                        game.unit_name(c.defender),
                        c.strike.damage,
                        c.counter.as_ref().map(|k| format!(", karşılık {}", k.damage)).unwrap_or_default()
                    )
                };
                game.push_log(line);
                if c.ranged {
                    let pos = |id: u32| game.battle.units.iter().find(|u| u.id == id).map(|u| hex_pos(u.hex) + Vec3::Y * 0.8);
                    if let (Some(from), Some(to)) = (pos(c.attacker), pos(c.defender)) {
                        fx.push(Fx::Bolt { from, to, side: a });
                    }
                }
                dice.start(c.clone(), a, d);
                if game.control(a) == Control::Ai {
                    dice.speed = 1.6;
                }
                last.0 = Some(c);
            }
        }
        Action::EndTurn => {
            game.selected = None;
            game.battle.end_turn();
            game.actions.push(action);
            crate::store::write(game);
        }
    }
}

pub fn busy(dice: &DiceShow, walkers: &Query<(), With<Walk>>) -> bool {
    dice.active() || !walkers.is_empty()
}

pub fn input(
    opts: Res<crate::options::Options>,
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<Game>,
    mut screen: ResMut<Screen>,
    views: Query<(Entity, &UnitView)>,
    walkers: Query<(), With<Walk>>,
    mut dice: ResMut<DiceShow>,
    mut last: ResMut<LastCombat>,
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<FxQueue>,
    end_button: Query<&bevy::ui::RelativeCursorPosition, With<crate::hud::EndTurnButton>>,
) {
    if keys.just_pressed(KeyCode::KeyH)
        && let Some(i) = game.lesson
    {
        game.lesson = if i < 3 { Some(i + 1) } else { Some(4) };
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        if game.selected.is_some() {
            game.selected = None;
        } else {
            crate::store::write(&game);
            *screen = Screen::Menu;
        }
        return;
    }
    if game.battle.winner.is_some() {
        if keys.just_pressed(KeyCode::Enter) {
            // seferde sefer ekranına, tek savaşta menüye
            if game.campaign.is_some() {
                crate::sefer::prepare(&mut game);
                *screen = Screen::Campaign;
            } else {
                *screen = Screen::Menu;
            }
        }
        return;
    }
    if !game.human_turn() || busy(&dice, &walkers) {
        if keys.just_pressed(KeyCode::Space) {
            dice.skip();
        }
        return;
    }
    let over_button = end_button.iter().any(|r| r.cursor_over());
    if keys.just_pressed(opts.end()) || keys.just_pressed(KeyCode::Enter) || (over_button && mouse.just_pressed(MouseButton::Left)) {
        do_action(Action::EndTurn, &mut game, &mut commands, &views, &mut dice, &mut last, &mut sfx, &mut fx);
        return;
    }
    if mouse.just_pressed(MouseButton::Right) {
        game.selected = None;
        return;
    }
    if keys.just_pressed(KeyCode::Tab) {
        // sıradaki hazır birlik
        let side = game.battle.active;
        let ready: Vec<u32> = game.battle.alive(side).filter(|u| !u.attacked).map(|u| u.id).collect();
        if !ready.is_empty() {
            let i = game.selected.and_then(|s| ready.iter().position(|r| *r == s)).map(|i| (i + 1) % ready.len()).unwrap_or(0);
            game.selected = Some(ready[i]);
            sfx.play(Cue::Select, 0.4, 1.0);
        }
        return;
    }
    if keys.just_pressed(opts.skill())
        && let (Some(unit), Some(to)) = (game.selected, game.hover)
    {
        do_action(Action::Skill { unit, to }, &mut game, &mut commands, &views, &mut dice, &mut last, &mut sfx, &mut fx);
        return;
    }
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(h) = game.hover else { return };
    let side = game.battle.active;
    let at = game.battle.unit_at(h).map(|u| (u.id, u.side, u.attacked));
    if let Some(sel) = game.selected {
        if keys.pressed(KeyCode::ShiftLeft) && game.battle.deploying() {
            do_action(Action::Deploy { unit: sel, to: h }, &mut game, &mut commands, &views, &mut dice, &mut last, &mut sfx, &mut fx);
            return;
        }
        if let Some((target, s, _)) = at
            && s != side
            && game.battle.can_attack(sel, target)
        {
            do_action(Action::Attack { unit: sel, target }, &mut game, &mut commands, &views, &mut dice, &mut last, &mut sfx, &mut fx);
            game.selected = None;
            return;
        }
        if at.is_none() && game.battle.reachable(sel).contains_key(&h) {
            do_action(Action::Move { unit: sel, to: h }, &mut game, &mut commands, &views, &mut dice, &mut last, &mut sfx, &mut fx);
            // saldıracak kimse yoksa seçim kalkar
            if game.battle.targets(sel).is_empty() && (game.battle.used || !game.battle.map.keys().any(|h| game.battle.valid_skill(sel, *h))) {
                game.selected = None;
            }
            return;
        }
    }
    match at {
        Some((id, s, done)) if s == side && !done => {
            game.selected = Some(id);
            sfx.play(Cue::Select, 0.4, 1.0);
        }
        _ => game.selected = None,
    }
}

pub fn ai_drive(
    mut commands: Commands,
    time: Res<Time>,
    mut game: ResMut<Game>,
    views: Query<(Entity, &UnitView)>,
    walkers: Query<(), With<Walk>>,
    mut dice: ResMut<DiceShow>,
    mut last: ResMut<LastCombat>,
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<FxQueue>,
    shot: Res<crate::Shot>,
) {
    if !game.started || game.battle.winner.is_some() || game.control(game.battle.active) != Control::Ai || busy(&dice, &walkers) {
        return;
    }
    game.ai_wait -= time.delta_secs();
    if game.ai_wait > 0.0 {
        return;
    }
    let action = ai::next_action(&game.battle);
    if std::env::var_os("EW_TRACE").is_some() {
        info!("YZ: {action:?}");
    }
    game.ai_wait = match action {
        Action::EndTurn => 0.8,
        _ => {
            if shot.active() {
                0.05
            } else {
                0.15
            }
        }
    };
    do_action(action, &mut game, &mut commands, &views, &mut dice, &mut last, &mut sfx, &mut fx);
}

/// Kurallardaki olayları günlüğe, sese ve duyuruya çevirir. Zar dönerken
/// bekler: ölüm haberi zar düşmeden gelmesin.
pub fn pump_events(mut game: ResMut<Game>, dice: Res<DiceShow>, mut banner: ResMut<Banner>, mut sfx: ResMut<Sfx>, mut fx: ResMut<FxQueue>) {
    if dice.active() || game.battle.events.is_empty() {
        return;
    }
    let events = game.battle.drain_events();
    for e in &events {
        let line = {
            let g = &*game;
            lang::event(e, |id| g.unit_name(id))
        };
        if let Some(line) = line {
            game.push_log(line);
        }
        match e {
            Event::TurnStart { side, round } => {
                let who = if game.mode == crate::Mode::Play(*side) || game.mode == crate::Mode::HotSeat {
                    lang::tr("Senin sıran", "Your turn")
                } else {
                    lang::tr("Karşı taraf", "Opponent")
                };
                banner.show(localized!("TUR {round} · {}", "ROUND {round} · {}", lang::side(*side).to_uppercase()), who, side_color(*side), 1.6);
                sfx.play(Cue::Turn, 0.5, if *side == Side::Heaven { 1.0 } else { 0.8 });
            }
            Event::BloodMoon => {
                banner.show(
                    lang::tr("KIZIL AY", "BLOOD MOON"),
                    lang::tr("Gökler kan yağmuruyla sulanıyor. İsyan +1 saldırı zarı.", "Blood rains down. Rebels gain one attack die."),
                    REBEL_RED,
                    2.6,
                );
                sfx.play(Cue::Defect, 0.4, 1.3);
            }
            Event::Defected { unit } => {
                let name = game.unit_name(*unit);
                banner.show(
                    localized!("{} SAF DEĞİŞTİRDİ", "{} DEFECTED", name.to_uppercase()),
                    lang::tr("Şüphe galip geldi.", "A change of allegiance."),
                    REBEL_RED,
                    3.0,
                );
                sfx.play(Cue::Defect, 0.8, 1.0);
                fx.push(Fx::Defect { unit: *unit });
            }
            Event::Victory { side, reason } => {
                banner.show(localized!("{} KAZANDI", "{} WON", lang::side(*side).to_uppercase()), lang::reason(*reason), side_color(*side), 9999.0);
            }
            _ => {}
        }
    }
}

// ------------------------------------------------------------ görünüm

pub fn walk(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<Game>,
    mut q: Query<(Entity, &mut Walk, &mut Transform, &mut UnitView)>,
    mut sfx: ResMut<Sfx>,
) {
    // yapay zekânın birlikleri daha çabuk yürür; Boşluk yürüyüşü bitirir
    let ai = game.control(game.battle.active) == Control::Ai;
    let skip = keys.just_pressed(KeyCode::Space);
    for (e, mut w, mut t, mut v) in &mut q {
        if skip {
            w.at = w.path.len();
            if let Some(last) = w.path.last() {
                t.translation = *last;
            }
        }
        let Some(goal) = w.path.get(w.at).copied() else {
            commands.entity(e).remove::<Walk>();
            continue;
        };
        let d = goal - t.translation.with_y(0.0);
        let step = time.delta_secs() * if ai { 9.0 } else { 5.0 };
        if d.length() > 1e-3 {
            v.yaw = d.x.atan2(d.z);
        }
        if d.length() <= step {
            t.translation = goal;
            w.at += 1;
            if !ai {
                sfx.play(Cue::Step, 0.25, 1.1);
            }
        } else {
            t.translation += d.normalize() * step;
        }
        // yürürken hafif süzülme
        let hop = (time.elapsed_secs() * 9.0 + v.phase).sin().abs() * 0.06;
        t.translation.y = hop;
    }
}

/// Konum, yön, ölüm ve taraf rengi kurallarla eşlenir.
pub fn sync_units(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    dice: Res<DiceShow>,
    kit: Res<Kit>,
    mut views: Query<(Entity, &mut UnitView, &mut Transform, &Children, Option<&Walk>, Option<&mut Shake>)>,
    mut models: Query<&mut Transform, (Without<UnitView>, Without<Ring>)>,
    mut rings: Query<&mut MeshMaterial3d<StandardMaterial>, With<Ring>>,
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<FxQueue>,
) {
    let dt = time.delta_secs();
    let t_now = time.elapsed_secs();
    for (e, mut v, mut t, children, walking, shake) in &mut views {
        let unit = game.battle.units.iter().find(|u| u.id == v.id);
        let alive = unit.is_some_and(|u| u.alive());
        if !alive {
            if dice.active() {
                continue;
            }
            if v.dying.is_none() {
                fx.push(Fx::Death { at: t.translation, side: v.side });
            }
            let k = v.dying.get_or_insert_with(|| {
                sfx.play(Cue::Death, 0.7, 1.0);
                0.0
            });
            *k += dt;
            let k = *k;
            t.translation.y = -k * 1.6;
            t.scale = Vec3::splat((1.0 - k * 1.1).max(0.05));
            t.rotate_y(dt * 6.0);
            if k > 0.9 {
                commands.entity(e).despawn();
            }
            continue;
        }
        let u = unit.expect("birlik");
        if walking.is_none() {
            let goal = hex_pos(u.hex);
            // saldırı hamlesi: vuran hedefe doğru atılıp geri çekilir (menzilli
            // olan hafifçe geri teper); zarlar havadayken
            let mut lunge = Vec3::ZERO;
            if let Some(c) = dice.combat() {
                let striker = if dice.stage == 0 { c.attacker } else { c.defender };
                let victim = if dice.stage == 0 { c.defender } else { c.attacker };
                if striker == v.id
                    && let Some(o) = game.battle.units.iter().find(|x| x.id == victim)
                {
                    let dir = (hex_pos(o.hex) - goal).normalize_or_zero();
                    let k = (dice.t / 0.5).clamp(0.0, 1.0);
                    let reach = if c.ranged { -0.12 } else { 0.48 };
                    lunge = dir * reach * (k * PI).sin();
                }
            }
            let want = goal + lunge;
            if (t.translation.xz() - want.xz()).length() > 0.005 {
                t.translation.x = want.x;
                t.translation.z = want.z;
            }
            // nefes: hafif aşağı yukarı
            t.translation.y = (t_now * 1.6 + v.phase).sin() * 0.03 + 0.03;
            // saldırırken hedefe dön
            if let Some(c) = dice.combat()
                && (c.attacker == v.id || c.defender == v.id)
            {
                let other = if c.attacker == v.id { c.defender } else { c.attacker };
                if let Some(o) = game.battle.units.iter().find(|x| x.id == other) {
                    let d = hex_pos(o.hex) - hex_pos(u.hex);
                    v.yaw = d.x.atan2(d.z);
                }
            }
        }
        if let Some(mut s) = shake {
            s.0 -= dt;
            let k = s.0.max(0.0);
            t.translation.x += (t_now * 70.0).sin() * 0.08 * k * 3.0;
            if s.0 <= 0.0 {
                commands.entity(e).remove::<Shake>();
            }
        }
        // model dönüşü (çocuk 0) yumuşakça bakış yönüne
        for c in children.iter() {
            if let Ok(mut m) = models.get_mut(c) {
                let want = Quat::from_rotation_y(v.yaw);
                m.rotation = m.rotation.slerp(want, (dt * 8.0).min(1.0));
            }
            if let Ok(mut r) = rings.get_mut(c)
                && v.side != u.side
            {
                r.0 = kit.rings[u.side.index()].clone();
            }
        }
        if v.side != u.side {
            v.side = u.side;
        }
        // tur başında yön tazelemesi yok; bitmiş birlik biraz çöker
        let done = u.attacked && game.battle.active == u.side;
        let want = if done { 0.92 } else { 1.0 };
        t.scale = t.scale.lerp(Vec3::splat(want), (dt * 6.0).min(1.0));
    }
}

/// Seçim, hareket ve saldırı işaretleri; imlecin altındaki karo.
pub fn marks(
    game: Res<Game>,
    kit: Res<Kit>,
    dice: Res<DiceShow>,
    walkers: Query<(), With<Walk>>,
    mut q: Query<(&HexMark, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let b = &game.battle;
    let show = game.human_turn() && !busy(&dice, &walkers);
    let reach = game.selected.filter(|_| show).map(|s| b.reachable(s)).unwrap_or_default();
    let targets: Vec<Hex> =
        game.selected.filter(|_| show).map(|s| b.targets(s).iter().filter_map(|t| b.unit(*t).map(|u| u.hex)).collect()).unwrap_or_default();
    let sel_hex = game.selected.and_then(|s| b.unit(s)).map(|u| u.hex);
    for (m, mut vis, mut mat) in &mut q {
        let h = m.0;
        let pick = if Some(h) == sel_hex && show {
            Some(3)
        } else if targets.contains(&h) {
            Some(1)
        } else if reach.contains_key(&h) {
            Some(0)
        } else if game.hover == Some(h) && game.started {
            Some(2)
        } else if show && game.selected.is_none() && b.unit_at(h).is_some_and(|u| u.side == b.active && !u.attacked) {
            Some(4)
        } else {
            None
        };
        let want_vis = if pick.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want_vis {
            *vis = want_vis;
        }
        if let Some(i) = pick
            && mat.0 != kit.marks[i]
        {
            mat.0 = kit.marks[i].clone();
        }
    }
}

// ------------------------------------------------------------ canlandırma

#[derive(Component)]
pub struct Joint {
    part: u8,
    rest: Quat,
    owner: Entity,
}

pub fn find_joints(
    mut commands: Commands,
    names: Query<(Entity, &Name, &Transform), Added<Name>>,
    parents: Query<&ChildOf>,
    owners: Query<(), With<UnitView>>,
) {
    for (e, name, t) in &names {
        let part = match name.as_str() {
            "WingL" => 0,
            "WingR" => 1,
            "Head" => 2,
            _ => continue,
        };
        if let Some(owner) = parents.iter_ancestors(e).find(|a| owners.contains(*a)) {
            commands.entity(e).insert(Joint { part, rest: t.rotation, owner });
        }
    }
}

pub fn animate_joints(time: Res<Time>, owners: Query<&UnitView>, mut q: Query<(&Joint, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (j, mut tr) in &mut q {
        let phase = owners.get(j.owner).map(|v| v.phase).unwrap_or(0.0);
        let r = match j.part {
            // kanatlar: glTF'te +Y yukarı; dikey eksen etrafında arkaya katlanıp açılır
            0 => Quat::from_rotation_y(-(t * 2.2 + phase).sin() * 0.18 - 0.05),
            1 => Quat::from_rotation_y((t * 2.2 + phase).sin() * 0.18 + 0.05),
            _ => Quat::from_rotation_x((t * 0.9 + phase).sin() * 0.06) * Quat::from_rotation_y((t * 0.4 + phase).sin() * 0.15),
        };
        tr.rotation = j.rest * r;
    }
}

/// Altın gök ışığı ile Kızıl Ay arasında geçiş.
pub fn weather(
    time: Res<Time>,
    game: Res<Game>,
    mut w: ResMut<Weather>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun: Query<&mut DirectionalLight, With<Sun>>,
    mut cam: Query<(&mut DistanceFog, &mut Ps2Fx), With<MainCamera>>,
    mut clear: ResMut<ClearColor>,
) {
    let want = if game.battle.blood_moon { 1.0 } else { 0.0 };
    let k = (time.delta_secs() * 1.2).min(1.0);
    w.moon += (want - w.moon) * k;
    let m = w.moon;
    let mixc = |a: Vec3, b: Vec3| {
        let c = a.lerp(b, m);
        Color::srgb(c.x, c.y, c.z)
    };
    ambient.color = mixc(Vec3::new(1.0, 0.9, 0.75), Vec3::new(1.0, 0.35, 0.3));
    ambient.brightness = 380.0 - 120.0 * m;
    if let Ok(mut s) = sun.single_mut() {
        s.color = mixc(Vec3::new(1.0, 0.9, 0.72), Vec3::new(1.0, 0.3, 0.2));
    }
    if let Ok((mut fog, mut fx)) = cam.single_mut() {
        fog.color = mixc(Vec3::new(0.98, 0.84, 0.62), Vec3::new(0.55, 0.08, 0.05));
        fx.flash = 0.12 * m * (0.6 + 0.4 * (time.elapsed_secs() * 1.3).sin());
    }
    clear.0 = mixc(Vec3::new(0.95, 0.8, 0.6), Vec3::new(0.45, 0.05, 0.04));
    let _ = (TAU, SQRT3);
}
