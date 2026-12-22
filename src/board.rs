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
    pub dying: Option<f32>,
    /// Bakış yönü (y ekseni etrafında); yürürken ve saldırırken döner.
    pub yaw: f32,
    phase: f32,
    /// Son darbenin geldiği yön (geri itilme ve ölümde devrilme).
    hit_dir: Vec3,
    /// Ölümde sabitlenen konum.
    home: Option<Vec3>,
    /// Kurallardan gelen gövde ölçeği (yumuşak geçiş).
    size: f32,
}

#[derive(Component)]
pub struct Ring;

#[derive(Component)]
pub struct Walk {
    path: Vec<Vec3>,
    at: usize,
    /// Kat edilen yol (adım ritmi ve hızlanma için).
    pub dist: f32,
    /// Anlık hız katsayısı 0..1 (öne eğilme).
    pub pace: f32,
}

/// Tur başı komutan sahnesi: kamera sıradaki tarafın liderine yaklaşır.
#[derive(Resource, Default)]
pub struct Focus {
    pub unit: Option<u32>,
    pub t: f32,
    /// Jestin efekti bir kez çıksın.
    done: bool,
}

/// Darbe alan birliğin geri itilmesi; değer darbeden beri geçen süre.
#[derive(Component)]
pub struct Shake(pub f32);

#[derive(Component)]
pub struct HexMark(pub Hex);

#[derive(Resource)]
pub struct Kit {
    marks: [Handle<StandardMaterial>; 6],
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
        CamRig {
            target: Vec2::new(10.0, 6.0),
            yaw: 0.0,
            yaw_now: 0.0,
            dist: 13.5,
            dist_now: 13.5,
        }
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

pub(crate) fn model_scale(k: Kind) -> f32 {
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
            materials.add(glow(Color::srgb(0.9, 0.9, 0.9), 0.12)),
            materials.add(glow(Color::srgb(0.04, 0.47, 0.94), 0.62)), // hazır birlik
        ],
        hex_mesh: meshes.add(hex_mesh(0.9)),
        ring_mesh: meshes.add(Annulus::new(0.5, 0.62)),
        rings: [materials.add(glow(HEAVEN_GOLD, 0.9)), materials.add(glow(REBEL_RED, 0.9))],
    };
    commands.insert_resource(kit);

    commands.spawn((
        WorldAssetRoot(scene(&assets, "models/sky.glb".into())),
        Transform::from_xyz(9.0, 0.0, 6.0),
    ));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(1.0, 0.9, 0.75),
        brightness: 380.0,
        ..default()
    });
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.9, 0.72),
            illuminance: 3200.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-6.0, 14.0, -4.0).looking_at(Vec3::ZERO, Vec3::Y),
        Sun,
    ));
    commands.spawn((
        Camera3d::default(),
        camera_bundle(&canvas),
        Projection::Perspective(PerspectiveProjection {
            fov: 42f32.to_radians(),
            near: 0.1,
            far: 400.0,
            ..default()
        }),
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
    menu: Res<crate::menu::MenuState>,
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
            WorldAssetRoot(scene(
                &assets,
                format!(
                    "models/tiles/{}_{variant}.glb",
                    if (b.setup.second_age()
                        || matches!(
                            b.setup.mission,
                            crate::sim::orders::Mission::Siege | crate::sim::orders::Mission::Crown
                        ))
                        && *t == Terrain::Pillars
                    {
                        "city"
                    } else {
                        t.model()
                    }
                ),
            )),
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
    if !menu.editing || *built == 1 {
        rig.target = (lo + hi) / 2.0;
    }
    for u in &b.units {
        if !u.alive() {
            continue;
        }
        spawn_unit(&mut commands, &assets, &kit, u.id, u.kind, u.side, u.hex, b.setup.second_age());
    }
}

fn spawn_unit(commands: &mut Commands, assets: &AssetServer, kit: &Kit, id: u32, kind: Kind, side: Side, at: Hex, age: bool) {
    let model = match (age, kind) {
        (true, Kind::Guard) => "human_guard",
        (true, Kind::Archer) => "human_archer",
        (true, Kind::RedDemon) => "nephilim",
        _ => kind.model(),
    };
    let yaw = if side == Side::Heaven { FRAC_PI_2 } else { -FRAC_PI_2 };
    let s = model_scale(kind);
    commands
        .spawn((
            UnitView {
                id,
                side,
                dying: None,
                yaw,
                phase: id as f32 * 1.37,
                hit_dir: Vec3::ZERO,
                home: None,
                size: 1.0,
            },
            Transform::from_translation(hex_pos(at)),
            Visibility::default(),
            BoardItem,
        ))
        .with_children(|p| {
            p.spawn((
                WorldAssetRoot(scene(assets, format!("models/{model}.glb"))),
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
    menu: Res<crate::menu::MenuState>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    scroll: Res<AccumulatedMouseScroll>,
    screen: Res<Screen>,
    mut rig: ResMut<CamRig>,
    mut cam: Query<&mut Transform, With<MainCamera>>,
    rec: Option<Res<crate::rec::Rec>>,
    game: Res<Game>,
    dice: Res<DiceShow>,
    mut cinema: Local<bool>,
    banner: Res<Banner>,
    (mut focus, mouse): (ResMut<Focus>, Res<ButtonInput<MouseButton>>),
) {
    let dt = time.delta_secs();
    // komutan sahnesi ilerler; herhangi bir girdi onu bitirir (girdi beklemez)
    if focus.unit.is_some() {
        focus.t += dt;
        let input = keys.get_just_pressed().next().is_some() || mouse.get_just_pressed().next().is_some() || scroll.delta.y != 0.0;
        if input || focus.t >= crate::anim::ROAR || *screen != Screen::Battle || dice.active() {
            focus.unit = None;
        }
    }
    // fragman kaydı: betikli kamera yolu
    if let Some((target, yaw, dist, pitch)) = rec.as_ref().and_then(|r| r.camera(time.elapsed_secs()))
        && let Ok(mut t) = cam.single_mut()
    {
        let back = Quat::from_rotation_y(yaw) * Vec3::new(0.0, pitch.sin(), pitch.cos());
        *t = Transform::from_translation(target + back * dist).looking_at(target, Vec3::Y);
        return;
    }
    if *screen != Screen::Battle && !menu.editing {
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
    if keys.just_pressed(KeyCode::KeyC) {
        *cinema = !*cinema;
    }
    if *cinema
        && *screen == Screen::Battle
        && let Some(c) = dice.combat()
    {
        let pos = |id| game.battle.units.iter().find(|u| u.id == id).map(|u| hex_pos(u.hex));
        if let (Some(a), Some(b)) = (pos(c.attacker), pos(c.defender)) {
            let mid = (a + b) * 0.5 + Vec3::Y * 0.6;
            let eye = mid + Vec3::Y * 3.6 + (a - b).cross(Vec3::Y).normalize_or_zero() * 6.;
            *t = Transform::from_translation(eye).looking_at(mid, Vec3::Y);
            return;
        }
    }
    if *screen == Screen::Battle && game.battle.setup.chapter > 0 && (game.actions.is_empty() || game.battle.winner.is_some()) && banner.ttl > 0. {
        let end = game.battle.winner.is_some();
        let f = if end { 0.55 } else { ((banner.ttl - 1.) / 3.).clamp(0., 1.) };
        let angle = rig.yaw_now + if end { time.elapsed_secs() * 0.2 } else { f * 0.45 };
        let pitch = (52. - f * 23.).to_radians();
        let mut target = Vec3::new(rig.target.x, 0., rig.target.y);
        if game.battle.setup.chapter >= 4 {
            let b = &game.battle;
            let focal = b
                .map
                .keys()
                .filter(|h| b.objective(**h))
                .min_by_key(|h| h.to_offset().1.abs_diff(4));
            if let Some(h) = focal {
                target = target.lerp(hex_pos(*h), f * 0.75);
            }
        }
        let back = Quat::from_rotation_y(angle) * Vec3::new(0., pitch.sin(), pitch.cos());
        *t = Transform::from_translation(target + back * rig.dist_now * (1. - f * 0.3)).looking_at(target, Vec3::Y);
        return;
    }
    let pitch = 52f32.to_radians();
    let target = Vec3::new(rig.target.x, 0.0, rig.target.y);
    let back = Quat::from_rotation_y(rig.yaw_now) * Vec3::new(0.0, pitch.sin(), pitch.cos());
    *t = Transform::from_translation(target + back * rig.dist_now).looking_at(target, Vec3::Y);
    if let Some(u) = focus.unit.and_then(|id| game.battle.unit(id)) {
        let w = crate::anim::roar_cam(focus.t);
        let at = hex_pos(u.hex) + Vec3::Y * 0.75;
        let pitch = 28f32.to_radians();
        let back = Quat::from_rotation_y(rig.yaw_now) * Vec3::new(0.0, pitch.sin(), pitch.cos());
        let close = Transform::from_translation(at + back * 5.2).looking_at(at, Vec3::Y);
        t.translation = t.translation.lerp(close.translation, w);
        t.rotation = t.rotation.slerp(close.rotation, w);
    }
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
        commands.entity(e).insert(Walk {
            path: path.iter().map(|h| hex_pos(*h)).collect(),
            at: 1,
            dist: 0.0,
            pace: 0.0,
        });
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
    if let Some(client) = game.duel.as_mut() {
        if crate::sim::save::apply(&mut game.battle.clone(), action) {
            client.submit(game.actions.len(), action);
        }
        return;
    }
    match action {
        Action::Bless(id) => {
            if game.battle.bless(id) {
                game.actions.push(action);
                sfx.play(Cue::Turn, 0.7, 1.3);
                game.push_log(format!("{} · {}", game.unit_name(id), lang::tr("Kutsandı", "Blessed")));
            }
        }
        Action::Command { unit, target } => {
            if game.battle.command(unit, target) {
                game.actions.push(action);
                game.selected = None;
                sfx.play(Cue::Turn, 0.7, 1.1);
                if unit != target && !lang::en() {
                    sfx.play(Cue::Voice(if game.battle.active == Side::Rebel { 1 } else { 0 }), 0.85, 1.);
                }
            }
        }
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
            let forts = [unit, target].map(|id| {
                game.battle
                    .unit(id)
                    .map(|u| u.hex)
                    .filter(|h| game.battle.map.get(h) == Some(&Terrain::Pillars))
            });
            if let Some(c) = game.battle.attack(unit, target) {
                game.actions.push(action);
                let a = game
                    .battle
                    .units
                    .iter()
                    .find(|u| u.id == c.attacker)
                    .map(|u| u.side)
                    .unwrap_or(Side::Heaven);
                let d = game
                    .battle
                    .units
                    .iter()
                    .find(|u| u.id == c.defender)
                    .map(|u| u.side)
                    .unwrap_or(Side::Rebel);
                let line = if lang::en() {
                    format!(
                        "{} » {} · {} damage",
                        game.unit_name(c.attacker),
                        game.unit_name(c.defender),
                        c.strike.damage
                    )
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
                for h in forts.into_iter().flatten() {
                    if game.battle.map.get(&h) == Some(&Terrain::Pillars) {
                        continue;
                    }
                    fx.push(Fx::Breach(hex_pos(h)));
                    game.push_log(lang::tr("Savunma hattı yıkıldı", "Defences breached").into());
                    sfx.play(Cue::Defect, 0.35, 0.6);
                    game.generation += 1;
                }
                dice.start(c.clone(), a, d);
                if c.strike.damage >= 4 || c.strike.killed {
                    dice.speed = 0.8;
                } else if game.control(a) == Control::Ai {
                    dice.speed = 1.6;
                }
                last.0 = Some(c);
            }
        }
        Action::EndTurn => {
            game.selected = None;
            let count = game.battle.units.len();
            game.battle.end_turn();
            if game.battle.units.len() != count {
                game.generation += 1;
            }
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
            game.duel = None;
            game.started = false;
            *screen = Screen::Menu;
        }
        return;
    }
    if game.battle.winner.is_some() {
        if keys.just_pressed(KeyCode::Enter) {
            if game.duel.is_none()
                && game.playback.is_none()
                && let Some(s) = game.battle.next_chapter()
            {
                let mode = game.mode;
                game.reset(s, mode);
                game.started = true;
                crate::store::write(&game);
                return;
            }
            game.duel = None;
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
    if game.battle.setup.mission == crate::sim::orders::Mission::Oracle
        && game.playback.is_none()
        && game.duel.is_none()
        && mouse.just_pressed(MouseButton::Left)
        && !busy(&dice, &walkers)
        && let Some(id) = game.hover.and_then(|h| game.battle.unit_at(h)).map(|u| u.id)
    {
        do_action(
            Action::Bless(id),
            &mut game,
            &mut commands,
            &views,
            &mut dice,
            &mut last,
            &mut sfx,
            &mut fx,
        );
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
            let i = game
                .selected
                .and_then(|s| ready.iter().position(|r| *r == s))
                .map(|i| (i + 1) % ready.len())
                .unwrap_or(0);
            game.selected = Some(ready[i]);
            sfx.play(Cue::Select, 0.4, 1.0);
        }
        return;
    }
    if keys.just_pressed(KeyCode::KeyV)
        && let Some(unit) = game.selected
    {
        let target = if game.battle.unit(unit).is_some_and(|u| game.battle.setup.is_leader(u.kind)) {
            game.hover.and_then(|h| game.battle.unit_at(h)).map_or(unit, |u| u.id)
        } else {
            unit
        };
        do_action(
            Action::Command { unit, target },
            &mut game,
            &mut commands,
            &views,
            &mut dice,
            &mut last,
            &mut sfx,
            &mut fx,
        );
        return;
    }
    if keys.just_pressed(opts.skill())
        && let (Some(unit), Some(to)) = (game.selected, game.hover)
    {
        do_action(
            Action::Skill { unit, to },
            &mut game,
            &mut commands,
            &views,
            &mut dice,
            &mut last,
            &mut sfx,
            &mut fx,
        );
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
            do_action(
                Action::Deploy { unit: sel, to: h },
                &mut game,
                &mut commands,
                &views,
                &mut dice,
                &mut last,
                &mut sfx,
                &mut fx,
            );
            return;
        }
        if let Some((target, s, _)) = at
            && s != side
            && game.battle.can_attack(sel, target)
        {
            do_action(
                Action::Attack { unit: sel, target },
                &mut game,
                &mut commands,
                &views,
                &mut dice,
                &mut last,
                &mut sfx,
                &mut fx,
            );
            game.selected = None;
            return;
        }
        if at.is_none() && game.battle.reachable(sel).contains_key(&h) {
            do_action(
                Action::Move { unit: sel, to: h },
                &mut game,
                &mut commands,
                &views,
                &mut dice,
                &mut last,
                &mut sfx,
                &mut fx,
            );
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
    if game.duel.is_some() {
        if busy(&dice, &walkers) || game.battle.winner.is_some() {
            return;
        }
        if let Some(action) = game.duel.as_mut().and_then(|c| c.receive()) {
            let mut client = game.duel.take().unwrap();
            client.pending = false;
            if action == Action::EndTurn {
                game.playback = Some(Default::default());
            }
            do_action(action, &mut game, &mut commands, &views, &mut dice, &mut last, &mut sfx, &mut fx);
            game.playback = None;
            game.duel = Some(client);
        }
        return;
    }
    if !game.started || game.battle.winner.is_some() || game.control(game.battle.active) != Control::Ai || busy(&dice, &walkers) {
        return;
    }
    game.ai_wait -= time.delta_secs();
    if game.ai_wait > 0.0 {
        return;
    }
    let action = if let Some(queue) = game.playback.as_mut() {
        let Some(a) = queue.pop_front() else { return };
        a
    } else {
        ai::next_action(&game.battle)
    };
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
pub fn pump_events(
    mut game: ResMut<Game>,
    dice: Res<DiceShow>,
    mut banner: ResMut<Banner>,
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<FxQueue>,
    mut focus: ResMut<Focus>,
) {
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
                if *round == 1 && game.started && !lang::en() {
                    let voice = if game.battle.setup.mission == crate::sim::orders::Mission::Flood && *side == Side::Heaven {
                        3
                    } else {
                        4 + side.index()
                    };
                    sfx.play(Cue::Voice(voice), 0.85, 1.);
                }
                let who = if game.mode == crate::Mode::Play(*side) || game.mode == crate::Mode::HotSeat {
                    lang::tr("Senin sıran", "Your turn")
                } else {
                    lang::tr("Karşı taraf", "Opponent")
                };
                banner.show(
                    localized!("TUR {round} · {}", "ROUND {round} · {}", lang::side(*side).to_uppercase()),
                    who,
                    side_color(*side),
                    1.6,
                );
                if *round == 1 && *side == Side::Heaven && game.battle.setup.chapter != 0 {
                    let (name, story) = lang::chapter(game.battle.setup.chapter, game.battle.setup.mission);
                    banner.show(name, story, HEAVEN_GOLD, 4.0);
                }
                sfx.play(Cue::Turn, 0.5, if *side == Side::Heaven { 1.0 } else { 0.8 });
                // komutan sahnesi (ilk turun açılış kamerası hariç; ayardan kapanır)
                if crate::anim::scene_on() && game.started && !(*round == 1 && *side == Side::Heaven) {
                    let b = &game.battle;
                    let leader = b.alive(*side).find(|u| b.setup.is_leader(u.kind) && game.sees(u)).map(|u| u.id);
                    if leader.is_some() {
                        *focus = Focus { unit: leader, t: 0.0, done: false };
                    }
                }
            }
            Event::BloodMoon => {
                banner.show(
                    lang::tr("KIZIL AY", "BLOOD MOON"),
                    lang::tr(
                        "Gökler kan yağmuruyla sulanıyor. İsyan +1 saldırı zarı.",
                        "Blood rains down. Rebels gain one attack die.",
                    ),
                    REBEL_RED,
                    2.6,
                );
                sfx.play(Cue::Defect, 0.4, 1.3);
            }
            Event::Doubt { unit, level: 3 } => banner.show(
                game.unit_name(*unit),
                lang::tr("Şüphe 3/4 · V ile diren", "Doubt 3/4 · V to resist"),
                REBEL_RED,
                2.2,
            ),
            Event::Defected { unit } => {
                if !lang::en() {
                    sfx.play(Cue::Voice(2), 0.85, 1.);
                }
                let name = game.unit_name(*unit);
                banner.show(
                    localized!("{} SAF DEĞİŞTİRDİ", "{} DEFECTED", name.to_uppercase()),
                    if game.battle.units.iter().any(|u| u.id == *unit && u.kind == Kind::Azazel) {
                        lang::tr("Michael, artık emirlerini duymayacağım.", "Michael, I will hear your orders no more.")
                    } else {
                        lang::tr("Kardeşlerim, beni bağışlayın.", "Forgive me, brothers.")
                    },
                    REBEL_RED,
                    3.0,
                );
                sfx.play(Cue::Defect, 0.8, 1.0);
                fx.push(Fx::Defect { unit: *unit });
            }
            Event::Victory { side, reason } => {
                banner.show(
                    localized!("{} KAZANDI", "{} WON", lang::side(*side).to_uppercase()),
                    match game.battle.setup.chapter {
                        1..=5 if game.playback.is_none() => lang::tr("Enter · Sonraki bölüm", "Enter · Next chapter"),
                        6 if *side == Side::Heaven => lang::tr(
                            "İki krallık kılıçlarını gömdü. Irmağın iki yakasında da pazar kuruldu.",
                            "The kingdoms buried their swords. Markets opened on both banks.",
                        ),
                        6 => lang::tr(
                            "Taç eritildi. Üç kent artık devlere haraç veriyor.",
                            "The crown was melted down. Three cities now pay tribute to the giants.",
                        ),
                        3 if *side == Side::Heaven => lang::tr(
                            "Tufan çekildi. Tepedeki insanlar yeni bir şehir kurdu.",
                            "The flood receded. The survivors founded a city.",
                        ),
                        3 => lang::tr(
                            "Sular çekildiğinde tepede yalnız devler kaldı.",
                            "Only giants remained when the waters receded.",
                        ),
                        _ => lang::reason(*reason),
                    },
                    side_color(*side),
                    9999.0,
                );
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
    mut fx: ResMut<FxQueue>,
) {
    // yapay zekânın birlikleri daha çabuk yürür; Boşluk yürüyüşü bitirir
    let ai = game.control(game.battle.active) == Control::Ai;
    let skip = keys.just_pressed(KeyCode::Space);
    for (e, mut w, mut t, mut v) in &mut q {
        let fly = game.battle.unit(v.id).is_some_and(|u| game.battle.flies(u));
        let lift = if fly { 0.6 } else { 0.0 };
        if skip {
            w.at = w.path.len();
            if let Some(last) = w.path.last() {
                t.translation = *last + Vec3::Y * lift;
            }
        }
        let Some(goal) = w.path.get(w.at).copied() else {
            commands.entity(e).remove::<Walk>();
            continue;
        };
        // kalan yol: bu karoya ve sonraki karolara
        let here = t.translation.with_y(0.0);
        let left = (goal - here).length() + w.path.windows(2).skip(w.at).map(|p| (p[1] - p[0]).length()).sum::<f32>();
        w.pace = crate::anim::gait(w.dist, left);
        let d = goal - here;
        let step = time.delta_secs() * w.pace * if ai { 9.0 } else { 5.0 };
        let before = w.dist;
        if d.length() > 1e-3 {
            v.yaw = d.x.atan2(d.z);
        }
        if d.length() <= step {
            t.translation = goal;
            w.dist += d.length();
            w.at += 1;
            if !ai && !fly {
                sfx.play(Cue::Step, 0.25, 1.1);
            }
        } else {
            t.translation += d.normalize() * step;
            w.dist += step;
        }
        // ayak basışında toz/kor/kan; uçan ara ara tüy döker
        let stride = if fly { 0.9 } else { 0.42 };
        if (w.dist / stride) as u32 != (before / stride) as u32 {
            let p = t.translation.with_y(0.0);
            if fly {
                fx.push(Fx::Feather(p + Vec3::Y * (lift + 0.6)));
            } else {
                let terrain = game.battle.map.get(&Hex::from_world(p.x, p.z)).copied().unwrap_or(Terrain::Marble);
                fx.push(Fx::Step { at: p, terrain });
            }
        }
        // yerdekiler adım adım basar, uçanlar süzülür
        t.translation.y = if fly {
            lift + 0.08 * (w.dist * 2.4).sin()
        } else {
            crate::anim::step_bob(w.dist) * 0.07 * w.pace
        };
    }
}

/// Konum, yön, ölüm ve taraf rengi kurallarla eşlenir.
pub fn sync_units(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    dice: Res<DiceShow>,
    kit: Res<Kit>,
    mut visibility: Query<&mut Visibility, With<UnitView>>,
    mut views: Query<(Entity, &mut UnitView, &mut Transform, &Children, Option<&Walk>, Option<&mut Shake>)>,
    mut models: Query<&mut Transform, (Without<UnitView>, Without<Ring>)>,
    mut rings: Query<(&mut MeshMaterial3d<StandardMaterial>, &mut Transform), (With<Ring>, Without<UnitView>)>,
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<FxQueue>,
    mut focus: ResMut<Focus>,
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
                fx.push(Fx::Death {
                    at: t.translation,
                    side: v.side,
                });
            }
            let k = v.dying.get_or_insert_with(|| {
                sfx.play(Cue::Death, 0.7, 1.0);
                0.0
            });
            *k += dt;
            let age = *k;
            // bakış yönünün tersine sendeler ve sırtüstü devrilir
            let back = -Vec3::new(v.yaw.sin(), 0.0, v.yaw.cos());
            let (stagger, fall, sink) = crate::anim::death(age);
            let base = v.home.get_or_insert(t.translation.with_y(0.0));
            t.translation = *base + back * stagger + Vec3::Y * (0.05 * sink);
            let axis = Vec3::Y.cross(back).normalize_or(Vec3::X);
            t.rotation = Quat::from_axis_angle(axis, fall * PI / 2.);
            t.scale = Vec3::splat(1.0 - 0.48 * sink);
            if age > 1.1 {
                commands.entity(e).remove::<UnitView>().insert(crate::fx::Corpse(0.0));
            }
            continue;
        }
        let u = unit.expect("birlik");
        if let Ok(mut vis) = visibility.get_mut(e) {
            *vis = if game.sees(u) { Visibility::Inherited } else { Visibility::Hidden };
        }
        if walking.is_none() {
            let goal = hex_pos(u.hex) + Vec3::Y * if game.battle.flies(u) { 0.6 + 0.1 * (t_now * 2.).sin() } else { 0. };
            // saldırı hamlesi: vuran hedefe doğru atılıp geri çekilir (menzilli
            // olan hafifçe geri teper); zarlar havadayken
            let mut lunge = Vec3::ZERO;
            if let Some(c) = dice.combat() {
                let striker = if dice.stage == 0 { c.attacker } else { c.defender };
                let victim = if dice.stage == 0 { c.defender } else { c.attacker };
                if striker == v.id
                    && let Some(o) = game.battle.units.iter().find(|x| x.id == victim)
                {
                    let dir = (hex_pos(o.hex).with_y(0.0) - goal.with_y(0.0)).normalize_or_zero();
                    let k = crate::anim::strike(dice.t);
                    let reach = if c.ranged {
                        // atıcı: geri çekilip atar, atışta hafifçe geri teper
                        -0.14
                    } else if u.kind == Kind::Azrael {
                        0.86
                    } else {
                        0.48
                    };
                    lunge = dir * reach * if c.ranged { k.abs() } else { k };
                    // kılıç savuranlar yay çizerek gelir
                    if matches!(u.kind, Kind::Gabriel | Kind::Azazel) && k > 0.0 {
                        let arc = (k.min(1.0) * PI).sin();
                        lunge += Vec3::Y.cross(dir) * arc * if u.kind == Kind::Gabriel { 0.32 } else { -0.32 };
                    }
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
        let mut flinch = 0.0;
        if let Some(mut s) = shake {
            s.0 += dt;
            // darbenin geldiği yön: zardaki vurucudan bana
            let from = dice
                .combat()
                .map(|c| if dice.stage == 0 { c.attacker } else { c.defender })
                .and_then(|id| game.battle.unit(id))
                .map(|o| (hex_pos(u.hex) - hex_pos(o.hex)).with_y(0.0).normalize_or_zero());
            if let Some(dir) = from {
                v.hit_dir = dir;
            }
            flinch = crate::anim::recoil(s.0);
            t.translation += v.hit_dir * flinch;
            if s.0 > 0.6 {
                commands.entity(e).remove::<Shake>();
            }
        }
        // model dönüşü (çocuk 0) yumuşakça bakış yönüne
        for c in children.iter() {
            if let Ok(mut m) = models.get_mut(c) {
                let want = Quat::from_rotation_y(v.yaw);
                m.rotation = m.rotation.slerp(want, (dt * 8.0).min(1.0));
            }
            if let Ok((mut r, mut rt)) = rings.get_mut(c) {
                let side = if u.doubt >= 3 && (t_now * 5.).sin() > 0. { Side::Rebel } else { u.side };
                if r.0 != kit.rings[side.index()] {
                    r.0 = kit.rings[side.index()].clone();
                }
                // seçili birimin halkası nabız gibi atar
                let want = if game.selected == Some(v.id) { 1.0 + 0.08 * (t_now * 4.5).sin() } else { 1.0 };
                let cur = rt.scale.x;
                rt.scale = Vec3::splat(cur + (want - cur) * (dt * 10.0).min(1.0));
            }
        }
        if v.side != u.side {
            v.side = u.side;
        }
        // tur başında yön tazelemesi yok; bitmiş birlik biraz çöker
        let done = u.attacked && game.battle.active == u.side;
        let mut want = if done { 0.92 } else { 1.0 };
        if game.battle.setup.second_age() && u.kind == Kind::RedDemon {
            want *= 1.6;
        }
        let striking = dice.combat().is_some_and(|c| c.attacker == v.id && dice.stage == 0 || c.defender == v.id && dice.stage == 1);
        if game.battle.setup.is_leader(u.kind) && striking {
            // lider havalanır ve vuruş anında iner (melek yüksek süzülür, iblis sıçrar)
            t.translation.y += crate::anim::leap(dice.t) * if u.side == Side::Heaven { 0.85 } else { 0.4 };
        }
        // komutan sahnesi: melek yükselir, iblis yere vurur
        if focus.unit == Some(v.id) && walking.is_none() {
            let heaven = u.side == Side::Heaven;
            t.translation.y += crate::anim::roar(focus.t, heaven).0;
            let at = if heaven { 0.5 } else { crate::anim::STOMP };
            if !focus.done && focus.t >= at {
                focus.done = true;
                fx.push(Fx::Roar { at: hex_pos(u.hex), side: u.side });
                sfx.play(if heaven { Cue::Turn } else { Cue::Hit }, 0.35, if heaven { 1.3 } else { 0.6 });
            }
        }
        // geri itilirken gövde darbenin tersine eğilir; yürürken öne eğilir
        let lean = walking.map_or(0.0, |w| w.pace * 0.09);
        let fwd = Vec3::new(v.yaw.sin(), 0.0, v.yaw.cos());
        let tilt = Vec3::Y.cross(fwd) * lean + Vec3::Y.cross(v.hit_dir) * flinch * 0.9;
        t.rotation = if tilt.length() > 1e-4 {
            Quat::from_axis_angle(tilt.normalize(), tilt.length())
        } else {
            Quat::IDENTITY
        };
        v.size += (want - v.size) * (dt * 6.0).min(1.0);
        // vuruş karesinde gövde ezilip uzar (hacim korunur)
        let q = if striking { crate::anim::squash(dice.t) } else { 1.0 };
        t.scale = v.size * Vec3::new(1.0 / q.sqrt(), q, 1.0 / q.sqrt());
    }
}

/// Seçim, hareket ve saldırı işaretleri; imlecin altındaki karo.
pub fn marks(
    menu: Res<crate::menu::MenuState>,
    game: Res<Game>,
    kit: Res<Kit>,
    dice: Res<DiceShow>,
    walkers: Query<(), With<Walk>>,
    time: Res<Time>,
    mut wave: Local<(Option<u32>, f32)>,
    mut q: Query<(&HexMark, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>, &mut Transform)>,
) {
    use bevy::curve::{Curve, EaseFunction};
    let b = &game.battle;
    let show = game.human_turn() && !busy(&dice, &walkers);
    let reach = game.selected.filter(|_| show).map(|s| b.reachable(s)).unwrap_or_default();
    // menzil dalgası: seçimden sonra karolar hareket bedeline göre sırayla açılır
    let now = time.elapsed_secs();
    let sel = game.selected.filter(|_| show);
    if wave.0 != sel {
        *wave = (sel, now);
    }
    let since = now - wave.1;
    let far = reach.values().map(|(c, _)| *c).max().unwrap_or(0) as f32;
    let targets: Vec<Hex> = game
        .selected
        .filter(|_| show)
        .map(|s| b.targets(s).iter().filter_map(|t| b.unit(*t).map(|u| u.hex)).collect())
        .unwrap_or_default();
    let sel_hex = game.selected.and_then(|s| b.unit(s)).map(|u| u.hex);
    for (m, mut vis, mut mat, mut tr) in &mut q {
        let h = m.0;
        let pick = if Some(h) == sel_hex && show {
            Some(3)
        } else if targets.contains(&h) {
            Some(1)
        } else if game.started && b.objective(h) {
            Some(3)
        } else if b.flooded(h) {
            Some(5)
        } else if b.unit_at(h).is_some_and(|u| game.sees(u) && b.evacuate.contains(&u.id)) {
            Some(2)
        } else if reach.contains_key(&h) {
            Some(0)
        } else if game.hover == Some(h) && (game.started || menu.editing) {
            Some(2)
        } else if show && game.selected.is_none() && b.unit_at(h).is_some_and(|u| u.side == b.active && !u.attacked) {
            Some(4)
        } else {
            None
        };
        // menzil karosu bedeline, hedef karo menzilin sonuna göre gecikir
        const STEP: f32 = 0.07;
        let delay = match pick {
            Some(0) => reach.get(&h).map_or(0.0, |(c, _)| *c as f32 * STEP),
            Some(1) => (far + 1.0) * STEP,
            _ => -1.0,
        };
        let pick = pick.filter(|_| delay < 0.0 || since >= delay);
        let pop = if delay < 0.0 { 1.0 } else { EaseFunction::BackOut.sample_clamped((since - delay) / 0.18) };
        let s = 0.55 + 0.45 * pop;
        if (tr.scale.x - s).abs() > 1e-3 {
            tr.scale = Vec3::new(s, 1.0, s);
        }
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
            "ArmL" => 3,
            "ArmR" => 4,
            "Jaw" => 5,
            _ => continue,
        };
        if let Some(owner) = parents.iter_ancestors(e).find(|a| owners.contains(*a)) {
            commands.entity(e).insert(Joint {
                part,
                rest: t.rotation,
                owner,
            });
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn animate_joints(
    time: Res<Time>,
    focus: Res<Focus>,
    dice: Res<DiceShow>,
    owners: Query<(&UnitView, Option<&Walk>, Option<&Shake>)>,
    mut q: Query<(&Joint, &mut Transform)>,
) {
    use crate::anim;
    let t = time.elapsed_secs();
    for (j, mut tr) in &mut q {
        let Ok((v, walk, shake)) = owners.get(j.owner) else {
            // ölü: kollar yukarı savrulmuş, çene açık kalır
            continue;
        };
        let (phase, pace) = (v.phase, walk.map_or(0.0, |w| w.pace));
        let id = v.id;
        // komutan sahnesinde kanatlar sonuna dek açılır, kollar kalkar
        let spread = if focus.unit == Some(id) { anim::roar(focus.t, v.side == Side::Heaven).1 } else { 0.0 };
        // zardaki rolü: vuran (ve menzilli mi) ya da darbe alan
        let striking = dice
            .combat()
            .filter(|c| (c.attacker == id && dice.stage == 0) || (c.defender == id && dice.stage == 1))
            .map(|c| c.ranged);
        let flinch = shake.map_or(0.0, |s| anim::recoil(s.0));
        let dying = v.dying.unwrap_or(0.0);
        let r = match j.part {
            // kanatlar: glTF'te +Y yukarı; dikey eksen etrafında arkaya katlanıp açılır
            0 | 1 => {
                let beat = anim::flap(t * (0.35 + 0.55 * pace + 0.6 * spread) + phase);
                let open = 0.05 + 0.55 * spread;
                let amp = 0.14 + 0.3 * pace + 0.1 * spread;
                let a = beat * amp + open;
                Quat::from_rotation_y(if j.part == 0 { -a } else { a })
            }
            2 => Quat::from_rotation_x((t * 0.9 + phase).sin() * 0.06 - flinch * 0.8) * Quat::from_rotation_y((t * 0.4 + phase).sin() * 0.15),
            3 | 4 => {
                let left = j.part == 3;
                // dururken hafif salınım; yürürken adımla karşılıklı sallanma
                let step = walk.map_or(0.0, |w| (w.dist / 0.42 * PI).sin()) * 0.45 * pace;
                let mut x = (t * 1.1 + phase + if left { 0.0 } else { 1.3 }).sin() * 0.04 + if left { step } else { -step };
                let mut z = 0.0;
                match striking {
                    // sağ kol silahı savurur, sol kol dengeler
                    Some(false) => x += if left { -0.3 * anim::arm_strike(dice.t) / 2.75 } else { anim::arm_strike(dice.t) },
                    // sol kol yayı tutar, sağ kol çeker
                    Some(true) => {
                        let (front, pull) = anim::arm_draw(dice.t);
                        x += if left { front } else { pull };
                    }
                    None => {}
                }
                // darbe: kollar geri savrulur; ölüm: kollar havaya kalkar
                x += flinch * 1.6 + anim::death(dying).1 * 1.4 * (dying > 0.0) as u8 as f32;
                // komutan sahnesi: melek kollarını yana açar, iblis kaldırıp indirir
                z += spread * 1.1;
                Quat::from_rotation_x(x) * Quat::from_rotation_z(if left { -z } else { z })
            }
            _ => {
                // çene: vuruşta haykırır, darbede ve ölümde açılır
                let open = striking.map_or(0.0, |_| anim::shout(dice.t)).max(flinch * 3.0).max(spread).max((dying * 3.0).min(1.0));
                Quat::from_rotation_x(open.min(1.0) * 0.45)
            }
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
        let storm = game.battle.setup.mission == crate::sim::orders::Mission::Flood;
        let lightning = if storm {
            (1. - time.elapsed_secs().rem_euclid(7.3) * 4.).max(0.) * 0.35
        } else {
            0.
        };
        fx.flash = lightning + 0.12 * m * (0.6 + 0.4 * (time.elapsed_secs() * 1.3).sin());
    }
    clear.0 = mixc(Vec3::new(0.95, 0.8, 0.6), Vec3::new(0.45, 0.05, 0.04));
    let _ = (TAU, SQRT3);
}
