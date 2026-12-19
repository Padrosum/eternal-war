//! Sefer ekranı: göklerin haritası (her seferde tohumdan yeniden üretilir,
//! `sim::campaign::WorldMap`) ve solda bilgi levhası. Saldıran taraf insan
//! ise haritada komşu düşman bölgesini tıklayarak (ya da ←/→) hedef seçer,
//! Enter ile savaşa girer; yapay zekâ saldırıyorsa hedefi kendisi seçer ve
//! oyuncu savunmaya geçer. Sefer bitince son levhada görünür.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::RelativeCursorPosition;

use crate::board::{side_text, HEAVEN_GOLD};
use crate::hud::{bg, font, hint_rows, shadow, Art, Fonts, BLOOD, BONE, DIM};
use crate::sim::campaign::{Campaign, Ending, MAX_STEPS};
use crate::sim::units::Side;
use crate::sound::{Cue, Sfx};
use crate::{harita, lang, store, Banner, Control, Game, Screen};

#[derive(Component)]
pub struct SeferRoot;
#[derive(Component)]
pub struct MapImage;
#[derive(Component)]
pub struct RegionLabel(usize);
#[derive(Component)]
pub struct RegionName;
#[derive(Component)]
pub struct RegionSub;
#[derive(Component)]
pub struct Info(u8);

/// Harita resmi ve hangi hâlin boyandığı.
#[derive(Resource)]
pub struct MapArt {
    image: Handle<Image>,
    key: Option<(u64, usize, Option<usize>, Option<usize>, String)>,
    labels_for: Option<u64>,
    pub hover: Option<usize>,
}

const INFO_TITLE: u8 = 0;
const INFO_SCORE: u8 = 1;
const INFO_TURN: u8 = 2;
const INFO_TARGET: u8 = 3;
const INFO_TARGET_BODY: u8 = 4;
const INFO_NOTES: u8 = 5;

pub fn setup(mut commands: Commands, fonts: Res<Fonts>, art: Res<Art>, mut images: ResMut<Assets<Image>>) {
    let f = &*fonts;
    let mut img = Image::new_fill(
        Extent3d { width: harita::W as u32, height: harita::H as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[200, 180, 140, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::nearest();
    let image = images.add(img);
    let text = |i: u8, face: &Handle<Font>, px: f32, c: Color| (Text::new(""), font(face, px), TextColor(c), Info(i));
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
            Visibility::Hidden,
            SeferRoot,
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            root.spawn(bg(&art.card, 14.0));
            // bilgi levhası
            root.spawn(Node {
                width: Val::Px(390.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::new(Val::Px(30.0), Val::Px(18.0), Val::Px(30.0), Val::Px(24.0)),
                row_gap: Val::Px(8.0),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|p| {
                p.spawn((Text::new(lang::CAMPAIGN), font(&f.display, 28.0), TextColor(HEAVEN_GOLD), shadow()));
                p.spawn(text(INFO_SCORE, &f.bold, 15.0, DIM));
                p.spawn((text(INFO_TURN, &f.bold, 18.0, BONE), Node { margin: UiRect::top(Val::Px(10.0)), ..default() }));
                // hedef ya da son: parşömen fiş
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    padding: UiRect::new(Val::Px(18.0), Val::Px(18.0), Val::Px(14.0), Val::Px(16.0)),
                    margin: UiRect::top(Val::Px(6.0)),
                    ..default()
                })
                .with_children(|c| {
                    c.spawn(bg(&art.parchment, 14.0));
                    c.spawn(text(INFO_TITLE, &f.display, 24.0, crate::hud::INK));
                    c.spawn(text(INFO_TARGET, &f.bold, 14.0, crate::hud::INK));
                    c.spawn(text(INFO_TARGET_BODY, &f.regular, 14.0, crate::hud::INK));
                });
                p.spawn((text(INFO_NOTES, &f.regular, 14.0, BONE), Node { margin: UiRect::top(Val::Px(8.0)), ..default() }));
                p.spawn(Node { flex_grow: 1.0, ..default() });
                p.spawn(Node::default()).with_children(|h| {
                    hint_rows(
                        h,
                        &art,
                        f,
                        &[&[("Sol tık", "hedef seç"), ("Sol/Sağ", "hedef")], &[("Enter", "savaşa"), ("Esc", "menü")]],
                        AlignItems::Start,
                    );
                });
            });
            // harita
            root.spawn(Node {
                flex_grow: 1.0,
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(18.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|p| {
                p.spawn((
                    Node { width: Val::Percent(100.0), max_height: Val::Percent(100.0), aspect_ratio: Some(harita::W as f32 / harita::H as f32), ..default() },
                    ImageNode::new(image.clone()),
                    RelativeCursorPosition::default(),
                    MapImage,
                ));
            });
        });
    commands.insert_resource(MapArt { image, key: None, labels_for: None, hover: None });
}

/// Sıradaki savaşın önizlemesini kurar (savaş başlamamış).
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

/// Çekim için: yapay zekânın oynadığı birkaç savaşla dolu bir sefer.
pub fn demo(game: &mut Game, steps: usize) {
    let base = game.battle.setup;
    let mut c = Campaign::new(base.seed);
    for _ in 0..steps {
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

fn human_attacks(game: &Game, c: &Campaign) -> bool {
    game.control(c.turn) == Control::Human
}

pub fn input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut game: ResMut<Game>,
    mut screen: ResMut<Screen>,
    mut banner: ResMut<Banner>,
    mut sfx: ResMut<Sfx>,
    mut art: ResMut<MapArt>,
    map: Query<&RelativeCursorPosition, With<MapImage>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        *screen = Screen::Menu;
        return;
    }
    let Some(mut c) = game.campaign.clone() else {
        *screen = Screen::Menu;
        return;
    };
    // imlecin altındaki bölge
    art.hover = map
        .iter()
        .filter(|r| r.cursor_over())
        .find_map(|r| r.normalized)
        .and_then(|p| c.map.region_at(p.x + 0.5, p.y + 0.5));
    if c.ending().is_some() {
        if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
            // sefer bitti: kayıt silinir, menüye dönülür
            store::clear();
            game.campaign = None;
            *screen = Screen::Menu;
        }
        return;
    }
    if human_attacks(&game, &c) {
        let targets = c.map.targets(c.turn);
        let mut changed = false;
        if mouse.just_pressed(MouseButton::Left)
            && let Some(h) = art.hover
        {
            changed = c.choose(h);
        }
        let step = keys.just_pressed(KeyCode::ArrowRight) as i32 - keys.just_pressed(KeyCode::ArrowLeft) as i32;
        if step != 0 && !targets.is_empty() {
            let i = c.pending.and_then(|p| targets.iter().position(|t| *t == p)).unwrap_or(0) as i32;
            changed = c.choose(targets[(i + step).rem_euclid(targets.len() as i32) as usize]);
        }
        if changed {
            sfx.play(Cue::Select, 0.4, 1.0);
            game.campaign = Some(c.clone());
            store::write(&game);
        }
    }
    if !(keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) || keys.just_pressed(KeyCode::Space)) {
        return;
    }
    let Some(region) = c.pending else { return };
    if c.setup(game.base) != Some(game.battle.setup) || game.started {
        prepare(&mut game);
    }
    game.started = true;
    store::write(&game);
    *screen = Screen::Battle;
    let r = &c.map.regions[region];
    banner.show(
        r.name.to_uppercase(),
        format!("{} saldırıyor · {}\n{}", lang::side(c.turn), lang::front(r.front), lang::front_lore(r.front)),
        crate::board::side_color(c.turn),
        4.0,
    );
    sfx.play(Cue::Turn, 0.7, 1.0);
}

type TextQ<'w, 's, T> = Query<'w, 's, (&'static mut Text, &'static mut TextColor), With<T>>;

#[allow(clippy::too_many_arguments)]
pub fn show(
    mut commands: Commands,
    game: Res<Game>,
    screen: Res<Screen>,
    fonts: Res<Fonts>,
    hud_art: Res<Art>,
    mut art: ResMut<MapArt>,
    mut images: ResMut<Assets<Image>>,
    mut root: Query<&mut Visibility, With<SeferRoot>>,
    map_node: Query<Entity, With<MapImage>>,
    old_labels: Query<Entity, With<RegionLabel>>,
    labels: Query<(&RegionLabel, &Children)>,
    chips: Query<&Children, Without<RegionLabel>>,
    mut texts: ParamSet<(Query<(&Info, &mut Text, &mut TextColor)>, TextQ<RegionName>, TextQ<RegionSub>)>,
) {
    let on = *screen == Screen::Campaign;
    for mut v in &mut root {
        crate::hud::show(&mut v, on);
    }
    if !on {
        return;
    }
    let Some(c) = &game.campaign else { return };
    let human = human_attacks(&game, c);
    let targets = if c.ending().is_none() { c.map.targets(c.turn) } else { Vec::new() };

    // harita resmi: hâl değişince yeniden boyanır
    let key = (c.seed, c.results.len(), c.pending, art.hover, format!("{:?}", c.turn));
    if art.key.as_ref() != Some(&key) {
        let shown: Vec<usize> = if human { targets.clone() } else { c.pending.into_iter().collect() };
        let data = harita::paint(c, &shown, art.hover);
        if let Some(mut img) = images.get_mut(&art.image) {
            img.data = Some(data);
        }
        art.key = Some(key);
    }

    // bölge etiketleri: harita değişince yeniden
    if art.labels_for != Some(c.seed)
        && let Ok(node) = map_node.single()
    {
        for e in &old_labels {
            commands.entity(e).despawn();
        }
        for (i, r) in c.map.regions.iter().enumerate() {
            let label = commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(r.pos.0 * 100.0),
                        top: Val::Percent(r.pos.1 * 100.0),
                        width: Val::Px(200.0),
                        margin: UiRect::new(Val::Px(-100.0), Val::Px(0.0), Val::Px(-14.0), Val::Px(0.0)),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    RegionLabel(i),
                ))
                .with_children(|l| {
                    l.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::new(Val::Px(8.0), Val::Px(8.0), Val::Px(2.0), Val::Px(4.0)),
                        ..default()
                    })
                    .with_children(|chip| {
                        chip.spawn(bg(&hud_art.chip, 6.0));
                        chip.spawn((Text::new(""), font(&fonts.bold, 13.0), TextColor(BONE), RegionName));
                        chip.spawn((Text::new(""), font(&fonts.regular, 11.0), TextColor(DIM), RegionSub));
                    });
                })
                .id();
            commands.entity(node).add_child(label);
        }
        art.labels_for = Some(c.seed);
    }
    for (l, kids) in &labels {
        let r = &c.map.regions[l.0];
        let mut sub = lang::front(r.front).to_string();
        if r.capital.is_some() {
            sub = format!("BAŞKENT · {sub}");
        }
        if c.pending == Some(l.0) && c.ending().is_none() {
            sub = format!("HEDEF · {sub}");
        }
        let name_c = if c.pending == Some(l.0) && c.ending().is_none() { HEAVEN_GOLD.mix(&BONE, 0.2) } else { side_text(r.owner) };
        for chip in kids.iter() {
            let Ok(parts) = chips.get(chip) else { continue };
            for part in parts.iter() {
                if let Ok((mut t, mut col)) = texts.p1().get_mut(part) {
                    if t.0 != r.name {
                        t.0 = r.name.to_string();
                    }
                    col.0 = name_c;
                }
                if let Ok((mut t, _)) = texts.p2().get_mut(part)
                    && t.0 != sub
                {
                    t.0 = sub.clone();
                }
            }
        }
    }

    // bilgi levhası
    let you = |s: Side| match game.control(s) {
        Control::Human => "sen",
        Control::Ai => "yapay zekâ",
    };
    let score = format!(
        "Göksel Ordu {} · İsyan {} bölge\nSavaş {}/{} · harita tohumu {}",
        c.map.owned(Side::Heaven),
        c.map.owned(Side::Rebel),
        c.results.len(),
        MAX_STEPS,
        c.seed
    );
    let (turn, turn_c) = match c.ending() {
        Some(_) => ("Sefer bitti.".to_string(), BONE),
        None if human => (format!("{} saldırıyor ({}): haritadan bir hedef seç.", lang::side(c.turn), you(c.turn)), side_text(c.turn)),
        None => (
            format!("{} saldırıyor ({}). Savunmaya hazırlan.", lang::side(c.turn), you(c.turn)),
            side_text(c.turn),
        ),
    };
    let focus = art.hover.or(c.pending);
    let (title, title_c, sub, body) = match c.ending() {
        Some(e) => {
            let (t, b) = lang::ending(e);
            let col = match e {
                Ending::Fall => Color::srgb(0.40, 0.25, 0.02),
                Ending::Eternal => crate::hud::INK,
                Ending::Divided => Color::srgb(0.51, 0.086, 0.063),
            };
            (t.to_string(), col, String::new(), format!("{b}\n\nEnter: menüye dön"))
        }
        None => match focus {
            Some(i) => {
                let r = &c.map.regions[i];
                let owner = format!("{} toprağı{}", lang::side(r.owner), if r.capital.is_some() { " · başkent" } else { "" });
                let state = if c.pending == Some(i) {
                    "\n\nEnter: savaşa"
                } else if targets.contains(&i) && human {
                    "\n\nTıkla: hedef yap"
                } else {
                    ""
                };
                let ink = match r.owner {
                    Side::Heaven => Color::srgb(0.40, 0.25, 0.02),
                    Side::Rebel => Color::srgb(0.51, 0.086, 0.063),
                };
                (r.name.to_string(), ink, format!("{owner} · {}\nEfendisi: {}", lang::front(r.front), lang::kind(r.lord)), format!("{}{state}", lang::front_lore(r.front)))
            }
            None => (String::new(), crate::hud::INK, String::new(), String::new()),
        },
    };
    let notes = if c.results.is_empty() {
        lang::CAMPAIGN_INTRO.to_string()
    } else {
        let last = c.ending().is_some();
        c.notes
            .iter()
            .filter(|n| !last || !matches!(n, crate::sim::campaign::Note::Momentum(_)))
            .map(|n| lang::note(n, &c.map))
            .collect::<Vec<_>>()
            .join("\n")
    };
    for (i, mut t, mut col) in texts.p0().iter_mut() {
        let (s, color) = match i.0 {
            INFO_SCORE => (score.clone(), DIM),
            INFO_TURN => (turn.clone(), turn_c),
            INFO_TITLE => (title.clone(), title_c),
            INFO_TARGET => (sub.clone(), crate::hud::INK),
            INFO_TARGET_BODY => (body.clone(), crate::hud::INK),
            INFO_NOTES => (notes.clone(), BONE),
            _ => continue,
        };
        if t.0 != s {
            t.0 = s;
        }
        col.0 = color;
    }
    let _ = BLOOD;
}
