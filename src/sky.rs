//! Gökyüzü katmanları: tahtanın altında ve uzağında süzülen dev bulut kümeleri,
//! seyrek geçen melek siluetleri ve Kızıl Ay'da beliren büyük kızıl ay diski.
//! Kamera yukarıdan baktığı için gökyüzü tahtanın altında/ardında görünür; her şey
//! ışıksız, opak, düşük poligon. Yalnız savaş ekranında görünür; yavaş ve sakin.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::board::{CamRig, MainCamera, Weather};
use crate::Screen;

/// Bulutların tahta merkezi çevresinde dolaştığı yarıçap (x ekseninde).
const SPAN: f32 = 80.0;
const CLOUDS: usize = 14;
const MOON_DIST: f32 = 22.0;
const MOON_LIFT: f32 = -1.0;
const MOON_R: f32 = 7.0;

#[derive(Component)]
pub struct Cloud {
    speed: f32,
}

#[derive(Component)]
pub struct Angel {
    vel: f32,
    phase: f32,
    base_y: f32,
}

#[derive(Component)]
pub struct Wing(f32);

#[derive(Component)]
pub struct MoonDisc;

#[derive(Resource)]
pub struct SkyKit {
    blob: Handle<Mesh>,
    top: Handle<StandardMaterial>,
    shade: Handle<StandardMaterial>,
    dark: Handle<StandardMaterial>,
}

struct Rand(u32);

impl Rand {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

const TOP: Vec3 = Vec3::new(1.0, 0.98, 0.93);
const SHADE: Vec3 = Vec3::new(0.9, 0.87, 0.84);
const TOP_RED: Vec3 = Vec3::new(0.86, 0.5, 0.45);
const SHADE_RED: Vec3 = Vec3::new(0.64, 0.3, 0.3);

fn col(v: Vec3) -> Color {
    Color::srgb(v.x, v.y, v.z)
}

pub fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let mut flat = |c: Color| {
        mats.add(StandardMaterial {
            base_color: c,
            unlit: true,
            cull_mode: None,
            double_sided: true,
            fog_enabled: false,
            ..default()
        })
    };
    let kit = SkyKit {
        blob: meshes.add(Sphere::new(1.0).mesh().ico(1).expect("küre")),
        top: flat(col(TOP)),
        shade: flat(col(SHADE)),
        dark: flat(Color::srgb(0.09, 0.06, 0.08)),
    };
    let moon_mesh = meshes.add(Circle::new(1.0).mesh().resolution(28));
    let disc = flat(Color::srgb(1.0, 0.2, 0.1));
    let rim = flat(Color::srgb(0.72, 0.06, 0.07));

    // bulut kümeleri: tahtanın altında, uzakta; her biri birkaç yassı küre
    let mut r = Rand(0x9e37_79b1);
    for i in 0..CLOUDS {
        let a = i as f32 / CLOUDS as f32;
        let size = r.range(5.0, 11.0);
        let pos = Vec3::new(
            r.range(-SPAN, SPAN),
            -r.range(5.0, 6.4),
            // yarısı tahtanın arkasında, yarısı önünde
            if i % 2 == 0 { r.range(-50.0, -4.0) } else { r.range(14.0, 50.0) },
        );
        commands
            .spawn((
                Transform::from_translation(pos),
                Visibility::Hidden,
                Cloud { speed: r.range(0.25, 0.7) * (0.6 + a * 0.5) },
            ))
            .with_children(|c| {
                let n = 4 + (r.f() * 3.0) as usize;
                for k in 0..n {
                    let t = k as f32 / n as f32 - 0.5;
                    let s = size * r.range(0.45, 0.8) * (1.0 - t.abs());
                    let lift = r.range(0.0, 0.2) * size * (1.0 - t.abs() * 1.5);
                    let mat = if lift > 0.09 * size { &kit.top } else { &kit.shade };
                    c.spawn((
                        Mesh3d(kit.blob.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_xyz(t * size * 2.2, lift, r.range(-0.3, 0.3) * size)
                            .with_scale(Vec3::new(s * 1.3, s * 0.45, s)),
                    ));
                }
            });
    }

    // Kızıl Ay: kenar halkası + disk; belirirken büyür
    commands
        .spawn((Transform::from_scale(Vec3::ZERO), Visibility::Hidden, MoonDisc))
        .with_children(|c| {
            c.spawn((
                Mesh3d(moon_mesh.clone()),
                MeshMaterial3d(rim),
                Transform::from_xyz(0.0, 0.0, -0.1).with_scale(Vec3::splat(MOON_R * 1.18)),
            ));
            c.spawn((
                Mesh3d(moon_mesh),
                MeshMaterial3d(disc),
                Transform::from_scale(Vec3::splat(MOON_R)),
            ));
        });
    commands.insert_resource(kit);
}

fn spawn_angel(commands: &mut Commands, kit: &SkyKit, wing_mesh: &Handle<Mesh>, r: &mut Rand, at: Vec3, dir: f32) {
    let s = r.range(0.9, 1.4);
    commands
        .spawn((
            Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_y(if dir > 0.0 { 0.0 } else { PI }))
                .with_scale(Vec3::splat(s)),
            Visibility::default(),
            Angel { vel: dir * r.range(1.6, 2.6), phase: r.range(0.0, TAU), base_y: at.y },
        ))
        .with_children(|c| {
            c.spawn((
                Mesh3d(kit.blob.clone()),
                MeshMaterial3d(kit.dark.clone()),
                Transform::from_scale(Vec3::new(0.9, 0.22, 0.26)),
            ));
            c.spawn((
                Mesh3d(kit.blob.clone()),
                MeshMaterial3d(kit.dark.clone()),
                Transform::from_xyz(0.95, 0.0, 0.0).with_scale(Vec3::splat(0.22)),
            ));
            for side in [1.0f32, -1.0] {
                c.spawn((Transform::default(), Visibility::default(), Wing(side))).with_children(|w| {
                    w.spawn((
                        Mesh3d(wing_mesh.clone()),
                        MeshMaterial3d(kit.dark.clone()),
                        Transform::from_xyz(-0.1, 0.0, side * 1.05),
                    ));
                });
            }
        });
}

pub fn update(
    mut commands: Commands,
    time: Res<Time>,
    screen: Res<Screen>,
    rig: Res<CamRig>,
    weather: Res<Weather>,
    kit: Res<SkyKit>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    cam: Query<&Transform, (With<MainCamera>, Without<Cloud>, Without<Angel>, Without<MoonDisc>)>,
    mut clouds: Query<(&Cloud, &mut Transform, &mut Visibility), (Without<Angel>, Without<MoonDisc>)>,
    mut angels: Query<(Entity, &Angel, &mut Transform, &mut Visibility), (Without<Cloud>, Without<MoonDisc>)>,
    mut wings: Query<(&Wing, &ChildOf, &mut Transform), (Without<Cloud>, Without<Angel>, Without<MoonDisc>, Without<MainCamera>)>,
    mut moon: Query<(&mut Transform, &mut Visibility), (With<MoonDisc>, Without<Cloud>, Without<Angel>)>,
    mut wing_mesh: Local<Option<Handle<Mesh>>>,
    mut next: Local<f32>,
    mut tint: Local<f32>,
) {
    let dt = time.delta_secs();
    let now = time.elapsed_secs();
    let battle = *screen == Screen::Battle;
    let vis = if battle { Visibility::Inherited } else { Visibility::Hidden };
    let c = Vec3::new(rig.target.x, 0.0, rig.target.y);

    // Kızıl Ay'da bulutlar kana boyanır (yalnız renk değişince)
    if (*tint - weather.moon).abs() > 0.004 {
        *tint = weather.moon;
        if let Some(mut m) = mats.get_mut(&kit.top) {
            m.base_color = col(TOP.lerp(TOP_RED, weather.moon));
        }
        if let Some(mut m) = mats.get_mut(&kit.shade) {
            m.base_color = col(SHADE.lerp(SHADE_RED, weather.moon));
        }
    }

    for (cl, mut t, mut v) in &mut clouds {
        *v = vis;
        t.translation.x += cl.speed * dt;
        let dx = t.translation.x - c.x;
        if dx > SPAN {
            t.translation.x -= 2.0 * SPAN;
        } else if dx < -SPAN {
            t.translation.x += 2.0 * SPAN;
        }
        // uçlarda küçülerek belir/sön: birden pop etmesin
        let edge = ((SPAN - dx.abs()) / 14.0).clamp(0.0, 1.0);
        t.scale = Vec3::splat(edge * edge * (3.0 - 2.0 * edge));
    }

    // melekler: seyrek (en çok 3), ufuktan ufka yavaşça geçer
    let wm = wing_mesh.get_or_insert_with(|| meshes.add(Cuboid::new(0.55, 0.05, 1.5))).clone();
    let mut count = 0;
    for (e, a, mut t, mut v) in &mut angels {
        *v = vis;
        t.translation.x += a.vel * dt;
        t.translation.y = a.base_y + (now * 0.5 + a.phase).sin() * 0.4;
        if (t.translation.x - c.x).abs() > 48.0 {
            commands.entity(e).despawn();
        } else {
            count += 1;
        }
    }
    for (w, p, mut t) in &mut wings {
        let phase = angels.get(p.parent()).map(|a| a.1.phase).unwrap_or(0.0);
        // yavaş çırpış: arada süzülme payı
        let flap = (now * 1.8 + phase).sin() * 0.45;
        t.rotation = Quat::from_rotation_x(flap * w.0);
    }
    if battle {
        *next -= dt;
        if *next <= 0.0 {
            *next = 9.0 + ((now * 7.3).sin().abs()) * 12.0;
            if count < 3 {
                let mut r = Rand((now * 977.0) as u32 | 1);
                let dir = if r.f() < 0.5 { 1.0 } else { -1.0 };
                let at = Vec3::new(c.x - dir * 44.0, -r.range(2.6, 4.6), c.z + r.range(-16.0, 12.0));
                spawn_angel(&mut commands, &kit, &wm, &mut r, at, dir);
            }
        }
    }

    // Kızıl Ay: kameraya göre sabit uzak yön; moon ile birlikte belirir
    if let (Ok(cam), Ok((mut t, mut v))) = (cam.single(), moon.single_mut()) {
        let m = weather.moon;
        let s = m * m * (3.0 - 2.0 * m);
        // bulut denizinin ufkundan yükselir: alt yarısı denizin altında kalır
        let at = c + Vec3::new(-7.0, MOON_LIFT, -MOON_DIST);
        *t = Transform::from_translation(at).looking_at(cam.translation, Vec3::Y).with_scale(Vec3::splat(s.max(0.001)));
        *v = if battle && m > 0.02 { Visibility::Inherited } else { Visibility::Hidden };
    }
}
