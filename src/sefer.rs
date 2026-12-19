//! Sefer ekranı: dört cephe, sonuçları, son savaştan taşınanlar ve sıradaki
//! cephenin anlatısı; sefer bitince son. Arkada sıradaki cephenin haritası döner.

use bevy::prelude::*;

use crate::board::{side_text, HEAVEN_GOLD};
use crate::hud::{bg, font, hint_rows, shadow, Art, Fonts, BLOOD, BONE, DIM};
use crate::lang;
use crate::sim::battle::Front;
use crate::sim::campaign::Campaign;
use crate::sim::units::Side;
use crate::sound::{Cue, Sfx};
use crate::{store, Banner, Game, Screen};

#[derive(Component)]
pub struct SeferRoot;
#[derive(Component)]
pub struct SeferFront(usize);
#[derive(Component)]
pub struct SeferNotes;
#[derive(Component)]
pub struct SeferTitle;
#[derive(Component)]
pub struct SeferBody;
#[derive(Component)]
pub struct SeferScore;

pub fn setup(mut commands: Commands, fonts: Res<Fonts>, art: Res<Art>) {
    let f = &*fonts;
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
            Visibility::Hidden,
            SeferRoot,
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: Val::Px(620.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                padding: UiRect::axes(Val::Px(48.0), Val::Px(32.0)),
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|p| {
                p.spawn(bg(&art.card, 14.0));
                p.spawn((Text::new(lang::CAMPAIGN), font(&f.display, 36.0), TextColor(HEAVEN_GOLD), shadow()));
                p.spawn((Text::new(""), font(&f.bold, 17.0), TextColor(DIM), SeferScore, Node { margin: UiRect::bottom(Val::Px(14.0)), ..default() }));
                for i in 0..4 {
                    p.spawn((Text::new(""), font(&f.bold, 19.0), TextColor(BONE), SeferFront(i)));
                }
                p.spawn((
                    Text::new(""),
                    font(&f.regular, 15.0),
                    TextColor(BONE),
                    Node { margin: UiRect::top(Val::Px(16.0)), max_width: Val::Px(520.0), ..default() },
                    SeferNotes,
                ));
                p.spawn((Text::new(""), font(&f.display, 28.0), TextColor(BONE), Node { margin: UiRect::top(Val::Px(18.0)), ..default() }, SeferTitle));
                p.spawn((Text::new(""), font(&f.regular, 16.0), TextColor(BONE.with_alpha(0.9)), Node { max_width: Val::Px(520.0), ..default() }, SeferBody));
                p.spawn(Node { margin: UiRect::top(Val::Px(18.0)), ..default() }).with_children(|h| {
                    hint_rows(h, &art, f, &[&[("Enter", "devam"), ("Esc", "menü")]], AlignItems::Start);
                });
            });
        });
}

/// Sıradaki cephenin önizlemesini kurar (savaş başlamamış).
pub fn prepare(game: &mut Game) {
    let Some(c) = game.campaign.clone() else { return };
    let base = game.base;
    let mode = game.mode;
    if let Some(setup) = c.setup(base) {
        game.reset(setup, mode);
    }
    game.campaign = Some(c);
    game.base = base;
}

/// Çekim için: yapay zekânın oynadığı birkaç cepheyle dolu bir sefer.
pub fn demo(game: &mut Game, fronts: usize) {
    let mut c = Campaign::new(game.battle.setup.seed);
    let base = game.battle.setup;
    for _ in 0..fronts.min(4) {
        let Some(setup) = c.setup(base) else { break };
        let mut b = crate::sim::battle::Battle::new(setup);
        for _ in 0..400 {
            if b.winner.is_some() {
                break;
            }
            crate::sim::ai::play_turn(&mut b);
        }
        c.record(&b);
    }
    game.base = base;
    game.campaign = Some(c);
    prepare(game);
}

/// Biten savaşı sefere işler ve kaydeder; tek savaşta kaydı siler.
pub fn after_battle(mut game: ResMut<Game>) {
    if !game.started || game.recorded || game.battle.winner.is_none() {
        return;
    }
    game.recorded = true;
    let battle = game.battle.clone();
    if let Some(c) = game.campaign.as_mut() {
        c.record(&battle);
        store::write(&game);
    } else {
        store::clear();
    }
}

pub fn input(
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<Game>,
    mut screen: ResMut<Screen>,
    mut banner: ResMut<Banner>,
    mut sfx: ResMut<Sfx>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        *screen = Screen::Menu;
        return;
    }
    if !(keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) || keys.just_pressed(KeyCode::Space)) {
        return;
    }
    let Some(c) = game.campaign.clone() else {
        *screen = Screen::Menu;
        return;
    };
    if c.ending().is_some() {
        // sefer bitti: kayıt silinir, menüye dönülür
        store::clear();
        game.campaign = None;
        *screen = Screen::Menu;
        return;
    }
    if c.setup(game.base) != Some(game.battle.setup) || game.started {
        prepare(&mut game);
    }
    let front = game.battle.setup.front;
    game.started = true;
    store::write(&game);
    *screen = Screen::Battle;
    banner.show(lang::front(front).to_uppercase(), lang::front_lore(front), HEAVEN_GOLD, 4.0);
    sfx.play(Cue::Turn, 0.7, 1.0);
}

type TextQ<'w, 's, T> = Query<'w, 's, (&'static mut Text, &'static mut TextColor), With<T>>;

pub fn show(
    game: Res<Game>,
    screen: Res<Screen>,
    mut root: Query<&mut Visibility, With<SeferRoot>>,
    mut texts: ParamSet<(
        Query<(&SeferFront, &mut Text, &mut TextColor)>,
        TextQ<SeferNotes>,
        TextQ<SeferTitle>,
        TextQ<SeferBody>,
        TextQ<SeferScore>,
    )>,
) {
    let on = *screen == Screen::Campaign;
    for mut v in &mut root {
        crate::hud::show(&mut v, on);
    }
    if !on {
        return;
    }
    let Some(c) = &game.campaign else { return };
    let next = c.next_front();
    for (fr, mut t, mut col) in texts.p0().iter_mut() {
        let front = Front::ALL[fr.0];
        let (s, color) = match c.results.get(fr.0) {
            Some((_, side, reason)) => (format!("{}. {}: {} kazandı · {}", fr.0 + 1, lang::front(front), lang::side(*side), lang::reason(*reason)), side_text(*side)),
            None if Some(front) == next => (format!("» {}. {}: sıradaki cephe", fr.0 + 1, lang::front(front)), BONE),
            None => (format!("{}. {}", fr.0 + 1, lang::front(front)), DIM),
        };
        if t.0 != s {
            t.0 = s;
        }
        col.0 = color;
    }
    let notes = if c.results.is_empty() {
        lang::CAMPAIGN_INTRO.to_string()
    } else {
        // sefer bittiyse "sonraki cephe" notları anlamsız: yalnız düşenler ve dönenler
        let last = c.ending().is_some();
        c.notes
            .iter()
            .filter(|n| !last || matches!(n, crate::sim::campaign::Note::Defected(_)))
            .map(lang::note)
            .collect::<Vec<_>>()
            .join("\n")
    };
    for (mut t, _) in texts.p1().iter_mut() {
        if t.0 != notes {
            t.0 = notes.clone();
        }
    }
    let (title, body, title_c) = match c.ending() {
        Some(e) => {
            let (t, b) = lang::ending(e);
            let col = match e {
                crate::sim::campaign::Ending::Fall => HEAVEN_GOLD,
                crate::sim::campaign::Ending::Eternal => BONE,
                crate::sim::campaign::Ending::Divided => BLOOD,
            };
            (t.to_string(), format!("{b}\n\nEnter: menüye dön"), col)
        }
        None => {
            let f = next.unwrap_or(Front::Council);
            (lang::front(f).to_uppercase(), format!("{}\n\nEnter: savaşa", lang::front_lore(f)), HEAVEN_GOLD)
        }
    };
    for (mut t, mut col) in texts.p2().iter_mut() {
        if t.0 != title {
            t.0 = title.clone();
        }
        col.0 = title_c;
    }
    for (mut t, _) in texts.p3().iter_mut() {
        if t.0 != body {
            t.0 = body.clone();
        }
    }
    let score = format!(
        "Göksel Ordu {} · İsyan {} · {}",
        c.wins(Side::Heaven),
        c.wins(Side::Rebel),
        match game.mode {
            crate::Mode::Play(s) => format!("sen: {}", lang::side(s)),
            crate::Mode::HotSeat => "iki oyuncu".into(),
            crate::Mode::Watch => "izleniyor".into(),
        }
    );
    for (mut t, _) in texts.p4().iter_mut() {
        if t.0 != score {
            t.0 = score.clone();
        }
    }
}
