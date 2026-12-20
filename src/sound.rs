//! Ses: Infernal Till'in org müziği ve Kızıl Ay korosu, savaş efektleri
//! (`tools/sfx.py`). `EW_MUTE=1` ve çekim modu hepsini keser.

use bevy::audio::{AudioPlayer, PlaybackSettings, Volume};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    Voice(usize),
    Step,
    Select,
    Dice,
    Hit,
    Block,
    Death,
    Defect,
    Turn,
}

#[derive(Resource)]
pub struct Sfx {
    voices: [Handle<AudioSource>; 6],
    muted: bool,
    queue: Vec<(Cue, f32, f32)>,
    steps: Vec<Handle<AudioSource>>,
    dice: [Handle<AudioSource>; 2],
    select: Handle<AudioSource>,
    hit: Handle<AudioSource>,
    block: Handle<AudioSource>,
    death: Handle<AudioSource>,
    defect: Handle<AudioSource>,
    turn: Handle<AudioSource>,
    n: usize,
}

impl Sfx {
    pub fn play(&mut self, cue: Cue, volume: f32, speed: f32) {
        if !self.muted && volume > 0.01 {
            self.queue.push((cue, volume, speed));
        }
    }

    fn handle(&mut self, cue: Cue) -> Handle<AudioSource> {
        self.n = self.n.wrapping_add(1);
        match cue {
            Cue::Voice(i) => self.voices[i].clone(),
            Cue::Step => self.steps[self.n % self.steps.len()].clone(),
            Cue::Select => self.select.clone(),
            Cue::Dice => self.dice[self.n % 2].clone(),
            Cue::Hit => self.hit.clone(),
            Cue::Block => self.block.clone(),
            Cue::Death => self.death.clone(),
            Cue::Defect => self.defect.clone(),
            Cue::Turn => self.turn.clone(),
        }
    }
}

/// Müzik katmanları: org hep, koro Kızıl Ay'da.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Map,
    End,
    Music,
    Moon,
}

pub fn setup(mut commands: Commands, assets: Res<AssetServer>, shot: Res<crate::Shot>) {
    let muted = shot.active() || std::env::var("EW_MUTE").ok().as_deref() == Some("1");
    let load = |name: &str| assets.load::<AudioSource>(format!("sfx/{name}.wav"));
    if !muted {
        for (layer, file) in [
            (Layer::Map, "journey"),
            (Layer::End, "finale"),
            (Layer::Music, "music"),
            (Layer::Moon, "moon"),
        ] {
            commands.spawn((
                AudioPlayer::new(load(file)),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
                layer,
            ));
        }
    }
    commands.insert_resource(Sfx {
        voices: ["ew-oath", "ew-whisper", "ew-defection", "ew-flood", "ew-heaven", "ew-rebel"].map(load),
        muted,
        queue: Vec::new(),
        steps: (0..4).map(|k| load(&format!("step{k}"))).collect(),
        dice: [load("dice"), load("dice2")],
        select: load("select"),
        hit: load("hit"),
        block: load("block"),
        death: load("death"),
        defect: load("defect"),
        turn: load("day_end"),
        n: 0,
    });
}

pub fn play(
    opts: Res<crate::options::Options>,
    game: Res<crate::Game>,
    screen: Res<crate::Screen>,
    mut commands: Commands,
    time: Res<Time>,
    mut sfx: ResMut<Sfx>,
    weather: Res<crate::board::Weather>,
    mut sinks: Query<(&Layer, &mut AudioSink)>,
) {
    for (cue, volume, speed) in std::mem::take(&mut sfx.queue) {
        let handle = sfx.handle(cue);
        commands.spawn((
            AudioPlayer::new(handle),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(volume * opts.values[0] as f32 / 4.))
                .with_speed(speed),
        ));
    }
    let k = (time.delta_secs() * 1.5).min(1.0);
    for (layer, mut sink) in &mut sinks {
        let map = *screen == crate::Screen::Campaign;
        let end = if map {
            game.campaign.as_ref().is_some_and(|c| c.ending().is_some())
        } else {
            *screen == crate::Screen::Battle && game.battle.winner.is_some()
        };
        let want = opts.values[1] as f32 / 4.
            * match layer {
                Layer::End if end => 0.42,
                Layer::Map if map && !end => 0.38,
                _ if map || end => 0.,
                Layer::Map | Layer::End => 0.,
                Layer::Music => 0.3 * (1.0 - 0.5 * weather.moon),
                Layer::Moon => 0.35 * weather.moon,
            };
        let now = sink.volume().to_linear();
        if (want - now).abs() > 0.002 {
            sink.set_volume(Volume::Linear(now + (want - now) * k));
        }
    }
}
