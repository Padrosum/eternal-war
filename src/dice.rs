//! Zar tepsisi: çarpışmada zarlar kameranın önünde, ekranın alt yarısında
//! atılır. Saldıranın zarları solda, savunanınkiler sağda; Göksel Ordu altın
//! gözlü mermer, isyan kanlı kemik zar atar. Zarlar kuralların seçtiği yüze
//! oturur (Necrom'un yöntemi): dönme yalnız gösteridir, sonucu değiştirmez.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use crate::board::{MainCamera, Shake, UnitView};
use crate::dice_faces::{BLOOD, LIGHT};
use crate::sim::battle::{Combat, Exchange, Roll};
use crate::sim::units::Side;
use crate::sound::{Cue, Sfx};

/// Zarların düşüp oturma süresi; ardından sonuç okunur.
pub const TUMBLE: f32 = 1.0;
/// Bir aşamanın (vuruş ya da karşılık) toplam süresi.
pub const STAGE: f32 = 2.2;
const SCALE: f32 = 1.05;
const GAP: f32 = 0.24;
pub const DEPTH: f32 = 3.4;

#[derive(Resource, Default)]
pub struct DiceShow {
    combat: Option<Combat>,
    sides: [Side; 2],
    /// 0 vuruş, 1 karşılık
    pub stage: u8,
    pub t: f32,
    spawned: bool,
    settled: bool,
    /// Yapay zekânın zarları daha çabuk akar.
    pub speed: f32,
    /// Vuruş duraklaması: darbe karesinde zar saati kısa süre durur.
    freeze: f32,
}

impl DiceShow {
    pub fn start(&mut self, c: Combat, attacker: Side, defender: Side) {
        self.combat = Some(c);
        self.sides = [attacker, defender];
        self.stage = 0;
        self.t = 0.0;
        self.spawned = false;
        self.settled = false;
        self.speed = 1.0;
    }

    pub fn active(&self) -> bool {
        self.combat.is_some()
    }

    pub fn combat(&self) -> Option<&Combat> {
        self.combat.as_ref()
    }

    /// Şu anki aşamanın değişimi ve (saldıran, savunan) tarafları.
    pub fn exchange(&self) -> Option<(&Exchange, Side, Side)> {
        let c = self.combat.as_ref()?;
        if self.stage == 0 {
            Some((&c.strike, self.sides[0], self.sides[1]))
        } else {
            c.counter.as_ref().map(|k| (k, self.sides[1], self.sides[0]))
        }
    }

    pub fn settled(&self) -> bool {
        self.settled
    }

    /// Boşluk: zarları hemen oturt ve geç.
    pub fn skip(&mut self) {
        if self.active() {
            self.t = self.t.max(STAGE - 0.4).max(TUMBLE + 0.01);
        }
    }
}

#[derive(Resource)]
pub struct DiceKit {
    light: Handle<WorldAsset>,
    blood: Handle<WorldAsset>,
}

#[derive(Component)]
pub struct DieView {
    /// 0 saldırı, 1 savunma
    row: u8,
    index: usize,
    count: usize,
    face: u8,
    side: Side,
    hit: bool,
    spin: Vec3,
}

pub fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(DiceKit {
        light: assets.load(GltfAssetLabel::Scene(0).from_asset("models/d6-light.glb")),
        blood: assets.load(GltfAssetLabel::Scene(0).from_asset("models/d6-blood.glb")),
    });
}

fn face_quat(side: Side, face: u8) -> Quat {
    let table = if side == Side::Heaven { &LIGHT } else { &BLOOD };
    table[(face.clamp(1, 6) - 1) as usize]
}

/// Tepside kameraya göre yer: saldırı solda sağdan sola, savunma sağda.
/// Beşten fazlası ikinci sıraya geçer.
fn slot(row: u8, index: usize) -> Vec3 {
    let col = (index % 5) as f32;
    let line = (index / 5) as f32;
    let x = if row == 0 { -0.45 - col * GAP } else { 0.45 + col * GAP };
    Vec3::new(x, -0.78 + line * 0.26, -DEPTH)
}

fn spawn_roll(commands: &mut Commands, kit: &DiceKit, roll: &Roll, row: u8, side: Side, seed: u32) {
    for (i, face) in roll.dice.iter().enumerate() {
        let k = (seed as usize * 31 + i * 17 + row as usize * 7) as f32;
        commands.spawn((
            WorldAssetRoot(if side == Side::Heaven { kit.light.clone() } else { kit.blood.clone() }),
            Transform::from_scale(Vec3::splat(SCALE)),
            DieView {
                row,
                index: i,
                count: roll.dice.len(),
                face: *face,
                side,
                hit: *face >= roll.need,
                spin: Vec3::new(5.0 + (k * 1.3).sin() * 3.0, 4.0 + (k * 2.1).cos() * 3.0, 3.0 + (k * 0.7).sin() * 2.0),
            },
        ));
    }
}

pub fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut show: ResMut<DiceShow>,
    kit: Res<DiceKit>,
    cam: Query<&Transform, (With<MainCamera>, Without<DieView>)>,
    mut dice: Query<(Entity, &DieView, &mut Transform), Without<MainCamera>>,
    views: Query<(Entity, &UnitView)>,
    mut sfx: ResMut<Sfx>,
    mut fx: ResMut<crate::fx::FxQueue>,
) {
    if !show.active() {
        return;
    }
    let Ok(cam) = cam.single() else { return };
    if !show.spawned {
        for (e, _, _) in &dice {
            commands.entity(e).despawn();
        }
        let seed = (time.elapsed_secs() * 10.0) as u32;
        if let Some((ex, a, d)) = show.exchange() {
            let (atk, def) = (ex.attack.clone(), ex.defense.clone());
            spawn_roll(&mut commands, &kit, &atk, 0, a, seed);
            spawn_roll(&mut commands, &kit, &def, 1, d, seed + 3);
        }
        show.spawned = true;
        show.settled = false;
        sfx.play(Cue::Dice, 0.7, 1.0);
    }
    if show.freeze > 0.0 {
        show.freeze -= time.delta_secs();
    } else {
        show.t += time.delta_secs() * show.speed.max(0.1);
    }
    let t = show.t;
    if !show.settled && t >= TUMBLE {
        show.settled = true;
        if let Some((ex, _, _)) = show.exchange() {
            let (damage, killed) = (ex.damage, ex.killed);
            sfx.play(if damage > 0 { Cue::Hit } else { Cue::Block }, 0.8, 1.0);
            // darbe alan sarsılır
            let c = show.combat().expect("çarpışma");
            let (ranged, attacker, defender) = (c.ranged, c.attacker, c.defender);
            let victim = if show.stage == 0 { defender } else { attacker };
            if damage > 0
                && let Some((e, _)) = views.iter().find(|(_, v)| v.id == victim)
            {
                commands.entity(e).insert(Shake(0.0));
            }
            if damage > 0 {
                fx.push(crate::fx::Fx::Hit {
                    unit: victim,
                    amount: damage,
                });
                // vuruş duraklaması: ağır darbe biraz daha uzun durur
                show.freeze = (0.05 + 0.02 * damage.min(3) as f32) * crate::anim::juice();
            }
            if !ranged {
                let striker = if show.stage == 0 { attacker } else { defender };
                fx.push(crate::fx::Fx::Slash { striker, victim });
            }
            // isabet eden zarlardan kıvılcım
            for (_, d, tr) in &dice {
                if d.hit {
                    fx.push(crate::fx::Fx::Sparks(tr.translation));
                }
            }
            let _ = killed;
        }
    }
    let u = (t / TUMBLE).clamp(0.0, 1.0);
    let settle = u * u * (3.0 - 2.0 * u);
    // tepsinin "yukarısı" kameraya bakar: dünya +Y'yi kameranın +Z'sine çevir
    let to_cam = cam.rotation * Quat::from_rotation_x(FRAC_PI_2);
    for (_, d, mut tr) in &mut dice {
        let rest = slot(d.row, d.index);
        let lead = (d.index as f32 / d.count.max(1) as f32) * 0.15;
        let k = ((u - lead) / (1.0 - lead)).clamp(0.0, 1.0);
        // Serbest düşüş ve her temasta azalan sekme hızı.
        let height = if k < 0.48 {
            1.4 * (1. - (k / 0.48).powi(2))
        } else {
            let (start, duration) = if k < 0.80 {
                (0.48, 0.32)
            } else if k < 0.94 {
                (0.80, 0.14)
            } else {
                (0.94, 0.06)
            };
            let t = k - start;
            6.08 * t * (duration - t)
        };
        let local = rest + Vec3::new((1. - k).powi(2) * 0.28, height.max(0.), 0.);
        let face = face_quat(d.side, d.face);
        let spin = Quat::from_euler(EulerRot::XYZ, d.spin.x * (1.0 - k), d.spin.y * (1.0 - k), d.spin.z * (1.0 - k));
        let mut rot = to_cam * Quat::IDENTITY.slerp(spin, 1.0 - settle) * face;
        let mut scale = SCALE;
        let mut pos = local;
        if show.settled {
            if d.hit {
                // isabet eden zar nabız gibi atar ve öne çıkar
                scale *= 1.0 + 0.1 * ((t - TUMBLE) * 9.0).sin().abs();
                pos.z += 0.12;
            } else {
                scale *= 0.78;
                pos.y -= 0.05;
            }
            rot = to_cam * face;
        }
        tr.translation = cam.translation + cam.rotation * pos;
        tr.rotation = rot;
        tr.scale = Vec3::splat(scale);
    }
    if t >= STAGE {
        let has_counter = show.combat().is_some_and(|c| c.counter.is_some());
        if show.stage == 0 && has_counter {
            show.stage = 1;
            show.t = 0.0;
            show.spawned = false;
        } else {
            show.combat = None;
            for (e, _, _) in &dice {
                commands.entity(e).despawn();
            }
        }
    }
}
