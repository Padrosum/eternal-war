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

use crate::board::{HEAVEN_GOLD, side_text};
use crate::hud::{Art, BLOOD, BONE, DIM, Fonts, bg, font, hint_rows, shadow};
use crate::sim::campaign::{Campaign, Ending, MAX_STEPS};
use crate::sim::units::Side;
use crate::sound::{Cue, Sfx};
use crate::{Banner, Control, Game, Screen, harita, lang, store};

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
        Extent3d {
            width: harita::W as u32,
            height: harita::H as u32,
            depth_or_array_layers: 1,
        },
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
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            Visibility::Hidden,
            SeferRoot,
            BackgroundColor(crate::hud::NIGHT.with_alpha(1.)),
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            // bilgi levhası
            root.spawn((Node {
                border: UiRect::right(Val::Px(2.)),
                width: Val::Px(390.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::new(Val::Px(30.0), Val::Px(18.0), Val::Px(30.0), Val::Px(24.0)),
                row_gap: Val::Px(8.0),
                flex_shrink: 0.0,
                ..default()
            }, BorderColor::all(crate::hud::RIM), BackgroundColor(Color::srgb(0.095,0.033,0.029))))
            .with_children(|p| {
                p.spawn((
                    Text::new(lang::CAMPAIGN),
                    crate::options::Hint(lang::CAMPAIGN.into()),
                    font(&f.display, 30.0),
                    TextColor(HEAVEN_GOLD),
                    shadow(),
                ));
                p.spawn(text(INFO_SCORE, &f.bold, 15.0, DIM));
                p.spawn((
                    text(INFO_TURN, &f.bold, 18.0, BONE),
                    Node {
                        margin: UiRect::top(Val::Px(10.0)),
                        ..default()
                    },
                ));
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
                p.spawn((
                    text(INFO_NOTES, &f.regular, 14.0, BONE),
                    Node {
                        margin: UiRect::top(Val::Px(8.0)),
                        ..default()
                    },
                ));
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
                    Node {
                        width: Val::Percent(100.0),
                        max_height: Val::Percent(100.0),
                        aspect_ratio: Some(harita::W as f32 / harita::H as f32),
                        ..default()
                    },
                    ImageNode::new(image.clone()),
                    RelativeCursorPosition::default(),
                    MapImage,
                ));
            });
        });
    commands.insert_resource(MapArt {
        image,
        key: None,
        labels_for: None,
        hover: None,
    });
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
    if game.duel.is_some() || game.playback.is_some() {
        return;
    }
    crate::store::archive(&game);
    let battle = game.battle.clone();
    if let Some(c) = game.campaign.as_mut() {
        c.record(&battle);
        let award = c.achievement();
        if (award == 1 && game.control(Side::Heaven) == Control::Human) || (award == 2 && game.control(Side::Rebel) == Control::Human) {
            store::unlock(award);
        }
        store::write(&game);
    } else if let Some(s) = battle.next_chapter() {
        let mut next = Game::new(s, game.mode);
        next.started = true;
        store::write(&next);
    } else if game.lesson.is_none() {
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
    if c.ending().is_some() && keys.just_pressed(KeyCode::Digit2) {
        let mut setup = game.base;
        setup.chapter = 1;
        setup.mission = crate::sim::orders::Mission::Gate;
        (setup.renown, setup.rivals) = c.council();
        setup.front = crate::sim::battle::Front::Garden;
        setup.seed = c.seed;
        setup.veterans = c.veterans;
        setup.carry = c.carry;
        setup.carry.absent = 0;
        let mode = game.mode;
        game.reset(setup, mode);
        game.started = true;
        *screen = Screen::Battle;
        return;
    }
    if c.ending().is_none() {
        let side = if matches!(game.mode, crate::Mode::Play(Side::Rebel)) {
            Side::Rebel
        } else {
            Side::Heaven
        };
        let side = if matches!(game.mode, crate::Mode::HotSeat) { c.turn } else { side };
        if game.officer.is_none() && keys.any_just_pressed([KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::KeyD]) {
            if keys.just_pressed(KeyCode::KeyD) {
                c.truce = !c.truce;
            } else {
                let building = if keys.just_pressed(KeyCode::Digit1) {
                    1
                } else if keys.just_pressed(KeyCode::Digit2) {
                    2
                } else {
                    4
                };
                if !c.build(side, building) {
                    return;
                }
            }
            game.campaign = Some(c);
            store::write(&game);
            sfx.play(Cue::Select, 0.4, 1.);
            return;
        }
        if keys.just_pressed(KeyCode::Tab) {
            let start = game.officer.map_or(0, |i| i + 1);
            game.officer = crate::sim::units::Kind::ALL
                .iter()
                .enumerate()
                .skip(start)
                .find(|(_, k)| {
                    k.stats().hero
                        && if crate::sim::battle::Carry::has(c.carry.fallen, **k) {
                            side == Side::Rebel
                        } else {
                            k.native_side() == side
                        }
                })
                .map(|(i, _)| i);
            return;
        }
        if let Some(i) = game.officer {
            if keys.just_pressed(KeyCode::KeyU) {
                game.base.schools[i] = (game.base.schools[i] + 1) % 4;
            } else if keys.just_pressed(KeyCode::KeyI) {
                let available = match c.council().0[side.index()] {
                    0 => 0,
                    1 => 1,
                    _ => 3,
                };
                game.base.gear[i] = (game.base.gear[i] + 1) % (available + 1);
            } else if keys.just_pressed(KeyCode::Backspace) {
                game.officer = None;
                return;
            } else if keys.just_pressed(KeyCode::Enter) {
                game.officer = None;
            } else {
                return;
            }
            store::write(&game);
            return;
        }
    }
    if c.ending().is_none() && keys.just_pressed(KeyCode::KeyU) {
        let side = if matches!(game.mode, crate::Mode::Play(Side::Rebel)) { 1 } else { 0 };
        game.base.path = 1 + game.base.path % 3 + side * 3;
        prepare(&mut game);
        store::write(&game);
        return;
    }
    if c.ending().is_none() && keys.just_pressed(KeyCode::KeyV) {
        c.choice = !c.choice;
        game.campaign = Some(c.clone());
        store::write(&game);
    }
    if c.ending().is_some() && keys.just_pressed(KeyCode::KeyH) {
        c.page = (c.page + 1) % (1 + c.history.len().div_ceil(6));
        game.campaign = Some(c.clone());
    }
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
        localized!(
            "{} saldırıyor · {}\n{}",
            "{} attacks · {}\n{}",
            lang::side(c.turn),
            lang::front(r.front),
            lang::front_lore(r.front)
        ),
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
            sub = localized!("BAŞKENT · {sub}", "CAPITAL · {sub}");
        }
        if c.pending == Some(l.0) && c.ending().is_none() {
            sub = localized!("HEDEF · {sub}", "TARGET · {sub}");
        }
        let name_c = if c.pending == Some(l.0) && c.ending().is_none() {
            HEAVEN_GOLD.mix(&BONE, 0.2)
        } else {
            side_text(r.owner)
        };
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
        Control::Human => lang::tr("sen", "you"),
        Control::Ai => lang::tr("yapay zekâ", "AI"),
    };
    let score = localized!(
        "Göksel Ordu {} · İsyan {} bölge\nSavaş {}/{} · harita tohumu {}",
        "Heaven {} · Rebels {} regions\nBattle {}/{} · Seed {}",
        c.map.owned(Side::Heaven),
        c.map.owned(Side::Rebel),
        c.results.len(),
        MAX_STEPS,
        c.seed
    );
    let school = match game.base.path {
        1 | 4 => lang::tr("Muhafız", "Guardian"),
        2 | 5 => lang::tr("Yargıç", "Judge"),
        3 | 6 => lang::tr("Başkomutan", "Marshal"),
        _ => lang::tr("Yol seç", "Choose path"),
    };
    let seat = if matches!(game.mode, crate::Mode::HotSeat) {
        c.turn.index()
    } else {
        usize::from(matches!(game.mode, crate::Mode::Play(Side::Rebel)))
    };
    let xp = c.council().0[seat];
    let score = if c.ending().is_some() {
        format!("{score}\n2 · {}", lang::tr("İkinci Çağ — Tufan", "Second Age — Flood"))
    } else {
        let mark = |bit: u8| if c.buildings[seat] & bit != 0 { "+" } else { "" };
        let deal = if c.truce {
            lang::tr("Ateşkes: iyileşme, takviye yok", "Truce: heal, no reserves")
        } else {
            lang::tr("Ateşkes öner", "Offer truce")
        };
        localized!(
            "{score}\nU · {school} · XP {xp} · Tab\n{} altın · Yapı 3 · D {deal}\n1 Tapınak{}   2 Kışla{}   3 Sur{}",
            "{score}\nU · {school} · XP {xp} · Tab\n{} gold · Cost 3 · D {deal}\n1 Temple{}   2 Barracks{}   3 Wall{}",
            c.treasury[seat],
            mark(1),
            mark(2),
            mark(4)
        )
    };
    let (turn, turn_c) = match c.ending() {
        Some(_) => (lang::tr("Sefer bitti.", "Campaign ended.").to_string(), BONE),
        None if human => (
            localized!(
                "{} saldırıyor ({}): haritadan bir hedef seç.",
                "{} attacks ({}). Select a target.",
                lang::side(c.turn),
                you(c.turn)
            ),
            side_text(c.turn),
        ),
        None => (
            localized!(
                "{} saldırıyor ({}). Savunmaya hazırlan.",
                "{} attacks ({}). Prepare to defend.",
                lang::side(c.turn),
                you(c.turn)
            ),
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
            (
                t.to_string(),
                col,
                String::new(),
                localized!(
                    "{b}\n\nH · Tarihçe  {}/{}\nEnter: menüye dön",
                    "{b}\n\nH · History {}/{}\nEnter · menu",
                    c.page,
                    c.history.len().div_ceil(6)
                ),
            )
        }
        None => match focus {
            Some(i) => {
                let r = &c.map.regions[i];
                let owner = localized!(
                    "{} toprağı{}",
                    "{} territory{}",
                    lang::side(r.owner),
                    if r.capital.is_some() {
                        lang::tr(" · başkent", " · capital")
                    } else {
                        ""
                    }
                );
                let state = if c.pending == Some(i) {
                    lang::tr("\n\nEnter: savaşa", "\n\nEnter · fight")
                } else if targets.contains(&i) && human {
                    lang::tr("\n\nTıkla: hedef yap", "\n\nClick to target")
                } else {
                    ""
                };
                let ink = match r.owner {
                    Side::Heaven => Color::srgb(0.40, 0.25, 0.02),
                    Side::Rebel => Color::srgb(0.51, 0.086, 0.063),
                };
                (
                    r.name.to_string(),
                    ink,
                    localized!(
                        "{owner} · {}\nEfendisi: {}",
                        "{owner} · {}\nLord · {}",
                        lang::front(r.front),
                        lang::kind(r.lord)
                    ),
                    format!(
                        "{}\n{}\nV · {}{}",
                        [
                            lang::tr("Kutsal pınar · her tur +1 can", "Spring · heal 1 per turn"),
                            lang::tr("Kale · savunana +1 zar", "Fort · defenders gain one die"),
                            lang::tr("Geçit · fetihle ek saldırı", "Pass · bonus attack on conquest")
                        ][c.feature(i) as usize],
                        [
                            lang::tr("Haberci kapıda. Takviye istiyor.", "The messenger offers reinforcements."),
                            lang::tr(
                                "İhanet söylentisi yayıldı. Yaralıları topla.",
                                "Rumours of betrayal. Tend the wounded?"
                            ),
                            lang::tr("Ay kızarıyor. Gece yürüyelim mi?", "The moon turns red. March at night?"),
                            lang::tr(
                                "Mülteciler sığınak arıyor. Savunana yardım?",
                                "Refugees seek shelter. Aid the defenders?"
                            ),
                            lang::tr("Kıtlık başladı. Erzak depolarını aç?", "Famine strikes. Open the granaries?"),
                        ][c.event()],
                        if c.choice {
                            [
                                lang::tr("Takviye çağır", "Call reinforcements"),
                                lang::tr("Yaraları sar", "Heal the wounded"),
                                lang::tr("Kızıl Ay açık", "Blood Moon on"),
                                lang::tr("Savunana iki asker", "Two defenders"),
                                lang::tr("Her iki orduya bir asker", "One soldier per army"),
                            ][c.event()]
                        } else {
                            lang::tr("Reddet", "Decline")
                        },
                        state
                    ),
                )
            }
            None => (String::new(), crate::hud::INK, String::new(), String::new()),
        },
    };
    let notes = if let Some(i) = game.officer.filter(|_| c.ending().is_none()) {
        let k = crate::sim::units::Kind::ALL[i];
        let path = [
            lang::tr("Ordu yolu", "Army path"),
            lang::tr("Muhafız", "Guardian"),
            lang::tr("Yargıç", "Judge"),
            lang::tr("Başkomutan", "Marshal"),
        ][game.base.schools[i] as usize];
        let gear = [
            lang::tr("Boş", "Empty"),
            lang::tr("Kutsal kılıç +1", "Holy blade +1"),
            lang::tr("Lanetli balta +2 / -1", "Cursed axe +2 / -1"),
            lang::tr("Protez · yaralı +2", "Prosthesis · wounded +2"),
        ][game.base.gear[i] as usize];
        let rank = 1 + u8::from(crate::sim::battle::Carry::has(c.veterans, k)) + u8::from(xp >= 5);
        let rivals = c.council().1[seat];
        let nemesis = c
            .history
            .iter()
            .rev()
            .find_map(|line| {
                let mut fields = line.strip_prefix("x ")?.split_whitespace().skip(1);
                let killer = fields.next()?.parse::<usize>().ok()?;
                let victim = fields.next()?.parse::<usize>().ok()?;
                (victim == i).then(|| crate::sim::units::Kind::ALL.get(killer).copied()).flatten()
            })
            .map(lang::kind)
            .unwrap_or("—");
        let names = crate::sim::units::Kind::ALL
            .iter()
            .filter(|o| crate::sim::battle::Carry::has(rivals, **o))
            .take(2)
            .map(|o| lang::kind(*o))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "Tab · {} · {rank}/3\nU · {path}\nI · {gear} (1/2 XP)\n{} · {}\n{} · {names}\n{} · {nemesis}\nEnter · {}",
            lang::kind(k),
            lang::tr("Yara", "Wounds"),
            c.carry.wounds[i],
            lang::tr("Rövanş", "Rivals"),
            lang::tr("Son düşüren", "Last defeated by"),
            lang::tr("Kapat", "Close")
        )
    } else if c.ending().is_some() && c.page > 0 {
        c.history
            .iter()
            .skip((c.page - 1) * 6)
            .take(6)
            .filter_map(|line| {
                let h = line.starts_with("x ");
                let v = line
                    .trim_start_matches("x ")
                    .split_whitespace()
                    .map(str::parse::<usize>)
                    .collect::<Result<Vec<_>, _>>()
                    .ok()?;
                let [a, b, d] = v[..] else { return None };
                if !h {
                    return Some(format!(
                        "{}. {} · {}",
                        d,
                        c.map.regions.get(a)?.name,
                        lang::side(if b == 0 { Side::Heaven } else { Side::Rebel })
                    ));
                }
                let who = lang::kind(*crate::sim::units::Kind::ALL.get(b)?);
                Some(if d == 99 {
                    localized!("T{a} · {who} saf değiştirdi", "R{a} · {who} defected")
                } else {
                    format!("T{a} · {who} → {}", lang::kind(*crate::sim::units::Kind::ALL.get(d)?))
                })
            })
            .collect::<Vec<_>>()
            .join("\n")
    } else if c.results.is_empty() {
        lang::tr(
            lang::CAMPAIGN_INTRO,
            "Attack adjacent territory. A victory grants two reinforcements. Fallen officers miss one battle. Hold your capital.",
        )
        .to_string()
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
