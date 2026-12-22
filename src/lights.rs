//! Dinamik ışıklar: uçan toplar, ölüm sütunları, gölge karolarının korları.
//! Sabit havuz (en çok 8 nokta ışığı), gölgesiz; seviyeler yumuşakça geçer.

use bevy::prelude::*;

use crate::board::{MainCamera, hex_pos};
use crate::fx::{Bolt, Pillar};
use crate::sim::units::Terrain;
use crate::{Game, Screen};

const BOLTS: usize = 3;
const PILLARS: usize = 2;
const EMBERS: usize = 3;
const TOTAL: usize = BOLTS + PILLARS + EMBERS;
/// Sütunun ömrü (fx::Pillar ile aynı).
const PILLAR_LIFE: f32 = 1.3;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Bolt,
    Pillar,
    Ember,
}

/// Havuzdaki bir ışığın durumu.
#[derive(Component)]
pub struct Slot {
    kind: Kind,
    /// Şu an izlenen varlık / karo.
    follow: Option<Entity>,
    tile: Option<Vec3>,
    /// Yumuşak seviye 0..1 ve hedefi.
    level: f32,
    want: f32,
    age: f32,
    /// Hedef konum (geçerken söndükten sonra değişir).
    pos: Vec3,
    color: Color,
    peak: f32,
    seed: f32,
}

fn lerp_to(v: f32, to: f32, rate: f32, dt: f32) -> f32 {
    v + (to - v) * (1.0 - (-rate * dt).exp())
}

pub fn drive(
    mut commands: Commands,
    time: Res<Time>,
    screen: Res<Screen>,
    game: Res<Game>,
    mats: Res<Assets<StandardMaterial>>,
    cam: Query<&GlobalTransform, With<MainCamera>>,
    bolts: Query<(Entity, &Transform, &MeshMaterial3d<StandardMaterial>), With<Bolt>>,
    pillars: Query<(Entity, &Transform), With<Pillar>>,
    mut slots: Query<
        (&mut Slot, &mut PointLight, &mut Transform, &mut Visibility),
        (Without<Bolt>, Without<Pillar>),
    >,
    mut made: Local<bool>,
) {
    if !*made {
        *made = true;
        for i in 0..TOTAL {
            let (kind, color, peak, range) = if i < BOLTS {
                (Kind::Bolt, Color::WHITE, 90_000.0, 5.0)
            } else if i < BOLTS + PILLARS {
                (Kind::Pillar, Color::srgb(1.0, 0.82, 0.35), 160_000.0, 7.0)
            } else {
                (Kind::Ember, Color::srgb(1.0, 0.36, 0.1), 45_000.0, 4.0)
            };
            commands.spawn((
                PointLight {
                    color,
                    intensity: 0.0,
                    range,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::default(),
                Visibility::Hidden,
                Slot {
                    kind,
                    follow: None,
                    tile: None,
                    level: 0.0,
                    want: 0.0,
                    age: 0.0,
                    pos: Vec3::ZERO,
                    color,
                    peak,
                    seed: i as f32 * 1.7,
                },
            ));
        }
        return;
    }
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let battle = *screen == Screen::Battle;

    // Kameranın yere baktığı nokta: kor ışıkları buraya en yakın karolara verilir.
    let focus = cam.single().map(|c| {
        let f = c.forward().as_vec3();
        let p = c.translation();
        if f.y < -0.05 { p + f * (p.y / -f.y) } else { p }
    });
    let mut embers: Vec<Vec3> = Vec::new();
    if battle && let Ok(f) = focus {
        let mut all: Vec<Vec3> = game
            .battle
            .map
            .iter()
            .filter(|(_, t)| **t == Terrain::Shadow)
            .map(|(h, _)| hex_pos(*h))
            .collect();
        all.sort_by(|a, b| a.distance_squared(f).total_cmp(&b.distance_squared(f)));
        embers = all.into_iter().take(EMBERS).collect();
    }
    let live_bolts: Vec<(Entity, Vec3, bool)> = if battle {
        bolts
            .iter()
            .map(|(e, tf, m)| {
                // melek topu açık sarı (yeşil kanalı yüksek), iblis topu kor rengi
                let gold = mats
                    .get(&m.0)
                    .map(|m| m.base_color.to_srgba().green > 0.7)
                    .unwrap_or(true);
                (e, tf.translation, gold)
            })
            .collect()
    } else {
        Vec::new()
    };
    let live_pillars: Vec<(Entity, Vec3)> = if battle {
        pillars.iter().map(|(e, tf)| (e, tf.translation)).collect()
    } else {
        Vec::new()
    };

    let (mut bi, mut pi, mut ei) = (0, 0, 0);
    for (mut s, mut light, mut tf, mut vis) in &mut slots {
        match s.kind {
            Kind::Bolt => {
                // aynı topu izlemeye devam et, yoksa sıradakini al
                let cur = s
                    .follow
                    .and_then(|e| live_bolts.iter().find(|b| b.0 == e).copied());
                let b = cur.or_else(|| live_bolts.get(bi).copied());
                bi += 1;
                match b {
                    Some((e, p, gold)) => {
                        if s.follow != Some(e) {
                            s.follow = Some(e);
                            s.level = 0.0;
                        }
                        s.pos = p;
                        s.color = if gold {
                            Color::srgb(1.0, 0.85, 0.4)
                        } else {
                            Color::srgb(1.0, 0.4, 0.12)
                        };
                        s.want = 1.0;
                    }
                    None => {
                        s.want = 0.0;
                        if s.level < 0.01 {
                            s.follow = None;
                        }
                    }
                }
                s.level = lerp_to(s.level, s.want, 14.0, dt);
            }
            Kind::Pillar => {
                let cur = s
                    .follow
                    .and_then(|e| live_pillars.iter().find(|b| b.0 == e).copied());
                let p = cur.or_else(|| live_pillars.get(pi).copied());
                pi += 1;
                match p {
                    Some((e, p)) => {
                        if s.follow != Some(e) {
                            s.follow = Some(e);
                            s.age = 0.0;
                            s.level = 0.0;
                        }
                        s.age += dt;
                        s.pos = p + Vec3::Y * 1.5;
                        // hızlı yüksel, sütunla birlikte yavaşça sön
                        let k = (s.age / PILLAR_LIFE).clamp(0.0, 1.0);
                        s.want = (k * 8.0).min(1.0) * (1.0 - k * k);
                    }
                    None => {
                        s.want = 0.0;
                        if s.level < 0.01 {
                            s.follow = None;
                        }
                    }
                }
                s.level = lerp_to(s.level, s.want, 12.0, dt);
            }
            Kind::Ember => {
                let want = embers.get(ei).copied();
                ei += 1;
                // karo değişecekse önce söner, sonra yeni karoya geçer
                match (s.tile, want) {
                    (Some(a), Some(b)) if a.distance_squared(b) < 0.01 => s.want = 1.0,
                    (Some(_), _) => {
                        s.want = 0.0;
                        if s.level < 0.02 {
                            s.tile = want;
                        }
                    }
                    (None, Some(b)) => {
                        s.tile = Some(b);
                        s.want = 1.0;
                    }
                    (None, None) => s.want = 0.0,
                }
                if let Some(a) = s.tile {
                    s.pos = a + Vec3::Y * 0.7;
                }
                s.level = lerp_to(s.level, s.want, 1.5, dt);
            }
        }
        // yumuşak titreme: yavaş (~0.4-0.8 Hz) iki sinüs, en çok %12
        let flick = match s.kind {
            Kind::Ember => 1.0 + 0.12 * (t * 3.1 + s.seed).sin() * (t * 1.3 + s.seed * 2.0).cos(),
            Kind::Bolt => 1.0 + 0.06 * (t * 4.0 + s.seed).sin(),
            Kind::Pillar => 1.0,
        };
        light.intensity = s.peak * s.level * flick;
        light.color = s.color;
        tf.translation = s.pos;
        *vis = if s.level > 0.005 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}
