//! Kızıl Ufuk: tur ve hedef üstte, birlik, günlük ve emirler alt şeritte.
//! Görseller `assets/ui/` (tools/ui.py üretir).

use std::collections::HashMap;

use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;
use bevy::sprite::{BorderRect, SliceScaleMode, TextureSlicer};
use bevy::ui::RelativeCursorPosition;
use bevy::ui::widget::NodeImageMode;
use bevy::window::PrimaryWindow;

use crate::board::{HEAVEN_GOLD, MainCamera, canvas_to_window, side_text};
use crate::dice::DiceShow;
use crate::lang;
use crate::ps2::Canvas;
use crate::sim::battle::Roll;
use crate::sim::units::{Kind, Side};
use crate::{Banner, Game, Screen};

/// Koyu zemin üstündeki bütün yazı.
pub const BONE: Color = Color::srgb(0.925, 0.863, 0.737);
/// Parşömen üstündeki yazı.
pub const INK: Color = Color::srgb(0.165, 0.09, 0.063);
pub const DIM: Color = Color::srgb(0.70, 0.64, 0.55);
/// Tehdit, kömür zeminde.
pub const BLOOD: Color = Color::srgb(1.0, 0.353, 0.235);
pub const NIGHT: Color = Color::srgba(0.055, 0.022, 0.025, 0.95);
pub const RIM: Color = Color::srgb(0.65, 0.29, 0.15);
pub const SHADOW: Color = Color::srgba(0.0, 0.0, 0.0, 0.75);

#[derive(Resource)]
pub struct Fonts {
    pub display: Handle<Font>,
    pub bold: Handle<Font>,
    pub regular: Handle<Font>,
}

/// Arayüz dokuları ve portreler.
#[derive(Resource)]
pub struct Art {
    pub card: Handle<Image>,
    pub chip: Handle<Image>,
    pub parchment: Handle<Image>,
    pub keycap: Handle<Image>,
    pub ember: Handle<Image>,
    portraits: HashMap<&'static str, Handle<Image>>,
}

impl Art {
    pub fn portrait(&self, k: Kind) -> Handle<Image> {
        self.portraits.get(k.model()).cloned().unwrap_or_default()
    }
}

pub fn font(face: &Handle<Font>, px: f32) -> TextFont {
    TextFont {
        font: face.clone().into(),
        font_size: FontSize::Px(px),
        ..default()
    }
}

pub fn shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::splat(2.0),
        color: SHADOW,
    }
}

pub fn sliced(image: &Handle<Image>, border: f32) -> ImageNode {
    ImageNode::new(image.clone()).with_mode(NodeImageMode::Sliced(TextureSlicer {
        border: BorderRect::all(border),
        center_scale_mode: SliceScaleMode::Stretch,
        sides_scale_mode: SliceScaleMode::Stretch,
        max_corner_scale: 2.0,
    }))
}

/// 9 dilimli zemin, kutunun ilk çocuğu olarak arkada. Görsel kutunun kendisine
/// konsa Bevy kutuyu resmin boyunda ölçer, dolgu ve içerik yok sayılır.
pub fn bg(image: &Handle<Image>, border: f32) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            top: Val::Px(0.0),
            bottom: Val::Px(0.0),
            ..default()
        },
        sliced(image, border),
    )
}

/// Kemik tuş başlığı.
pub fn keycap(art: &Art, fonts: &Fonts, label: &str) -> impl Bundle {
    (
        Node {
            min_width: Val::Px(24.0),
            min_height: Val::Px(24.0),
            padding: UiRect::new(Val::Px(7.0), Val::Px(7.0), Val::Px(1.0), Val::Px(5.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        children![
            bg(&art.keycap, 6.0),
            (
                Text::new(label.to_string()),
                crate::options::Hint(label.to_string()),
                font(&fonts.bold, 13.0),
                TextColor(INK)
            )
        ],
    )
}

pub fn row(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: Val::Px(gap),
        ..default()
    }
}

/// Tuş ipuçları: her satırda [tuş] fiil çiftleri, sağa yaslı.
pub fn hint_rows(p: &mut ChildSpawnerCommands, art: &Art, f: &Fonts, lines: &[&[(&str, &str)]], align: AlignItems) {
    p.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: align,
        row_gap: Val::Px(6.0),
        ..default()
    })
    .with_children(|col| {
        for line in lines {
            col.spawn(row(12.0)).with_children(|r| {
                for (key, verb) in line.iter() {
                    r.spawn(row(6.0)).with_children(|k| {
                        k.spawn(keycap(art, f, key));
                        k.spawn((
                            Text::new(*verb),
                            crate::options::Hint(verb.to_string()),
                            font(&f.regular, 15.0),
                            TextColor(BONE),
                            shadow(),
                        ));
                    });
                }
            });
        }
    });
}

#[derive(Component)]
pub struct HudRoot;
#[derive(Component)]
pub struct BannerShade;
#[derive(Component)]
pub struct TopRound;
#[derive(Component)]
pub struct TopSide;
#[derive(Component)]
pub struct TopFront;
#[derive(Component)]
pub struct TopMoon;
#[derive(Component)]
pub struct CardTitle;
#[derive(Component)]
pub struct CardSub;
#[derive(Component)]
pub struct CardBody;
#[derive(Component)]
pub struct CardBox;
#[derive(Component)]
pub struct CardPortrait;
#[derive(Component)]
pub struct LogText;
#[derive(Component)]
pub struct EndTurnButton;
#[derive(Component)]
pub struct EndTurnText;
#[derive(Component)]
pub struct DiceLabel(u8);
#[derive(Component)]
pub struct DiceLabelText(u8);
#[derive(Component)]
pub struct DiceVerdict;
#[derive(Component)]
pub struct BannerText;
#[derive(Component)]
pub struct BannerSub;
#[derive(Component)]
pub struct LabelLayer;
#[derive(Component)]
pub struct UnitLabel(u32);
#[derive(Component)]
pub struct LabelName;
#[derive(Component)]
pub struct LabelHp;
#[derive(Component)]
pub struct LabelReady;

pub fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    let img = |path: &str| -> Handle<Image> {
        assets
            .load_builder()
            .with_settings(|s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest())
            .load(format!("ui/{path}.png"))
    };
    let fonts = Fonts {
        display: assets.load("fonts/NotoSerifDisplay-Black.ttf"),
        bold: assets.load("fonts/NotoSans-Bold.ttf"),
        regular: assets.load("fonts/NotoSans-Regular.ttf"),
    };
    let art = Art {
        card: img("card"),
        chip: img("chip"),
        parchment: img("parchment"),
        keycap: img("keycap"),
        ember: img("ember"),
        portraits: Kind::ALL
            .iter()
            .map(|k| (k.model(), img(&format!("portrait_{}", k.model()))))
            .collect(),
    };
    let f = &fonts;
    let abs = |l: Option<f32>, r: Option<f32>, t: Option<f32>, b: Option<f32>| Node {
        position_type: PositionType::Absolute,
        left: l.map(Val::Px).unwrap_or(Val::Auto),
        right: r.map(Val::Px).unwrap_or(Val::Auto),
        top: t.map(Val::Px).unwrap_or(Val::Auto),
        bottom: b.map(Val::Px).unwrap_or(Val::Auto),
        ..default()
    };
    let plank = |n: Node| Node {
        padding: UiRect::axes(Val::Px(18.0), Val::Px(12.0)),
        ..n
    };

    // birlik etiketleri HUD'un altında, kendi katmanlarında; ekranda aşağıdaki
    // (kameraya yakın) birliğin etiketi üstte durur
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        GlobalZIndex(3),
        LabelLayer,
    ));

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            HudRoot,
            GlobalZIndex(5),
        ))
        .with_children(|root| {
            // üst levha
            root.spawn((
                plank(Node {
                    border: UiRect::bottom(Val::Px(2.)),
                    max_width: Val::Percent(62.),
                    column_gap: Val::Px(18.0),
                    align_items: AlignItems::Center,
                    ..abs(Some(16.0), None, Some(14.0), None)
                }),
                BackgroundColor(NIGHT),
                BorderColor::all(RIM),
            ))
            .with_children(|p| {
                p.spawn((Text::new(""), font(&f.display, 24.0), TextColor(BONE), TopRound));
                p.spawn((Text::new(""), font(&f.bold, 20.0), TextColor(HEAVEN_GOLD), TopSide));
                p.spawn((Text::new(""), font(&f.regular, 17.0), TextColor(DIM), TopFront));
                p.spawn((Text::new(""), font(&f.bold, 17.0), TextColor(BLOOD), TopMoon));
            });
            // tuş ipuçları
            root.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(12.), Val::Px(8.)),
                    ..abs(None, Some(16.0), Some(14.0), None)
                },
                BackgroundColor(NIGHT),
            ))
            .with_children(|p| {
                hint_rows(
                    p,
                    &art,
                    f,
                    &[
                        &[("Sol tık", "seç · yürü · saldır"), ("Sağ tık", "bırak"), ("Tab", "sıradaki")],
                        &[("WASD", "kaydır"), ("Q/E", "döndür"), ("Tekerlek", "yakınlaş"), ("Esc", "menü")],
                    ],
                    AlignItems::End,
                );
            });
            root.spawn((
                Node {
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    padding: UiRect::axes(Val::Px(24.), Val::Px(12.)),
                    border: UiRect::top(Val::Px(2.)),
                    column_gap: Val::Px(22.),
                    ..abs(Some(0.), Some(0.), None, Some(0.))
                },
                BackgroundColor(NIGHT),
                BorderColor::all(RIM),
            ))
            .with_children(|root| {
                root.spawn((
                    Node {
                        column_gap: Val::Px(14.0),
                        align_items: AlignItems::Start,
                        width: Val::Percent(46.),
                        ..default()
                    },
                    CardBox,
                ))
                .with_children(|p| {
                    p.spawn((
                        Node {
                            width: Val::Px(82.0),
                            height: Val::Px(82.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        ImageNode::new(Handle::default()),
                        CardPortrait,
                    ));
                    p.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(3.0),
                        flex_grow: 1.0,
                        flex_shrink: 1.0,
                        ..default()
                    })
                    .with_children(|c| {
                        c.spawn((Text::new(""), font(&f.display, 24.0), TextColor(INK), CardTitle));
                        c.spawn((Text::new(""), font(&f.bold, 14.0), TextColor(INK), CardSub));
                        c.spawn((Text::new(""), font(&f.regular, 15.0), TextColor(INK), CardBody));
                    });
                });
                root.spawn((
                    Text::new(""),
                    font(&f.regular, 15.),
                    TextColor(BONE),
                    LogText,
                    Node {
                        flex_grow: 1.,
                        flex_basis: Val::Px(0.),
                        ..default()
                    },
                ));
                root.spawn((
                    plank(row(10.0)),
                    BackgroundColor(Color::srgb(0.36, 0.075, 0.04)),
                    RelativeCursorPosition::default(),
                    EndTurnButton,
                ))
                .with_children(|b| {
                    b.spawn(keycap(&art, f, "Enter"));
                    b.spawn((Text::new("TURU BİTİR"), font(&f.bold, 18.0), TextColor(BONE), EndTurnText));
                });
            });
            // zar dökümü: iki levha zarların üstünde, karar ortada
            for r in 0..2u8 {
                root.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                        ..abs(Some(0.0), None, Some(0.0), None)
                    },
                    Visibility::Hidden,
                    DiceLabel(r),
                ))
                .with_children(|p| {
                    p.spawn(bg(&art.card, 14.0));
                    p.spawn((Text::new(""), font(&f.bold, 16.0), TextColor(BONE), DiceLabelText(r)));
                });
            }
            root.spawn((
                Text::new(""),
                font(&f.display, 36.0),
                TextColor(BONE),
                shadow(),
                TextLayout::justify(Justify::Center),
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    bottom: Val::Percent(43.0),
                    ..default()
                },
                DiceVerdict,
            ));
            // büyük duyuru
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    top: Val::Percent(24.0),
                    padding: UiRect::all(Val::Px(15.)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(6.0),
                    ..default()
                },
                BannerShade,
                BackgroundColor(Color::NONE),
            ))
            .with_children(|p| {
                p.spawn((
                    Text::new(""),
                    font(&f.display, 56.0),
                    TextColor(BONE),
                    shadow(),
                    TextLayout::justify(Justify::Center),
                    BannerText,
                ));
                p.spawn((
                    Text::new(""),
                    font(&f.bold, 20.0),
                    TextColor(BONE),
                    shadow(),
                    TextLayout::justify(Justify::Center),
                    BannerSub,
                ));
            });
        });
    commands.insert_resource(fonts);
    commands.insert_resource(art);
}

fn put<F: bevy::ecs::query::QueryFilter>(q: &mut Query<(&mut Text, &mut TextColor), F>, s: String, c: Color) {
    for (mut t, mut col) in q.iter_mut() {
        if t.0 != s {
            t.0 = s.clone();
        }
        if col.0 != c {
            col.0 = c;
        }
    }
}

pub fn show(v: &mut Visibility, on: bool) {
    let want = if on { Visibility::Inherited } else { Visibility::Hidden };
    if *v != want {
        *v = want;
    }
}

fn roll_line(r: &Roll, title: &str, verb: &str) -> String {
    let mods = if r.mods.is_empty() {
        String::new()
    } else {
        format!("\n{}", r.mods.iter().map(|m| lang::modifier(*m)).collect::<Vec<_>>().join(" · "))
    };
    if lang::en() {
        return format!("{title} · {} dice, {}+ » {} {verb}{mods}", r.dice.len(), r.need, r.successes());
    }
    format!("{title}: {} zar, {}+ » {} {verb}{mods}", r.dice.len(), r.need, r.successes())
}

type TextQ<'w, 's, T> = Query<'w, 's, (&'static mut Text, &'static mut TextColor), With<T>>;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update(
    opts: Res<crate::options::Options>,
    game: Res<Game>,
    screen: Res<Screen>,
    art: Res<Art>,
    mut root: Query<&mut Visibility, With<HudRoot>>,
    mut texts: ParamSet<(
        TextQ<TopRound>,
        TextQ<TopSide>,
        TextQ<TopFront>,
        TextQ<TopMoon>,
        TextQ<CardTitle>,
        TextQ<CardSub>,
        TextQ<CardBody>,
        TextQ<LogText>,
    )>,
    mut card_box: Query<&mut Node, (With<CardBox>, Without<HudRoot>)>,
    mut portrait: Query<(&mut ImageNode, &mut Node), (With<CardPortrait>, Without<CardBox>, Without<HudRoot>)>,
    mut end_btn: Query<
        (&mut Visibility, &RelativeCursorPosition),
        (With<EndTurnButton>, Without<HudRoot>, Without<CardBox>, Without<CardPortrait>),
    >,
) {
    let on = *screen == Screen::Battle;
    for mut v in &mut root {
        show(&mut v, on);
    }
    if !on {
        return;
    }
    let b = &game.battle;
    put(
        &mut texts.p0(),
        if b.setup.max_rounds == u32::MAX {
            localized!("DALGA {}", "WAVE {}", b.round)
        } else {
            localized!("TUR {}/{}", "ROUND {}/{}", b.round, b.setup.max_rounds)
        },
        BONE,
    );
    let you = game.human_turn();
    let side_line = format!(
        "{}{}",
        lang::side(b.active),
        if you { lang::tr(" · senin sıran", " · your turn") } else { "" }
    );
    put(&mut texts.p1(), side_line, side_text(b.active));
    let throne = if b.setup.mission == crate::sim::orders::Mission::Oracle && game.playback.is_none() {
        if b.blessed_round == b.round {
            lang::tr(" · Kutsama kullanıldı", " · Blessing spent")
        } else {
            lang::tr(" · Tıkla: +2 can ve kalkan", " · Click: heal 2 and shield")
        }
        .to_string()
    } else if b.setup.mission != crate::sim::orders::Mission::Classic {
        format!(" · {}", b.setup.mission.label(lang::en()))
    } else if b.throne().is_some() {
        localized!(" · İsyan tahtta {}/3", " · Rebels on throne {}/3", b.hold[Side::Rebel.index()])
    } else {
        String::new()
    };
    let region = game
        .campaign
        .as_ref()
        .and_then(|c| c.pending.map(|p| format!("{} · ", c.map.regions[p].name)))
        .unwrap_or_default();
    put(&mut texts.p2(), format!("{region}{}{throne}", lang::front(b.setup.front)), DIM);
    put(
        &mut texts.p3(),
        if b.blood_moon {
            lang::tr("KIZIL AY", "BLOOD MOON").into()
        } else {
            String::new()
        },
        BLOOD,
    );

    // fiş: seçili birlik, yoksa imlecin altındaki birlik ya da karo
    let focus = game
        .selected
        .and_then(|s| b.unit(s))
        .or_else(|| game.hover.and_then(|h| b.unit_at(h)))
        .filter(|u| game.sees(u));
    // çekimde fişi görmek için: EW_SHOT_CARD=1 ilk sağ komutanı gösterir
    let focus = focus.or_else(|| crate::env::<u8>("EW_SHOT_CARD").and_then(|_| b.units.iter().find(|u| u.alive() && u.kind.stats().hero)));
    let (title, title_c, sub, body, face) = if let Some(u) = focus {
        let s = u.kind.stats();
        let max_hp = s.hp
            + if b.setup.second_age() && u.kind == crate::sim::units::Kind::RedDemon {
                4
            } else {
                0
            };
        let mut body = format!(
            "Can {}/{} · Saldırı {} · Savunma {} · Hareket {}{}",
            u.hp,
            max_hp,
            s.atk,
            s.def,
            b.move_points(u),
            if s.range > 1 {
                format!(" · Menzil {}", s.range)
            } else {
                String::new()
            }
        );
        if crate::sim::battle::Carry::has(b.setup.veterans, u.kind) {
            body.push_str("\nGazi · +1 saldırı");
        }
        let passive = if u.side == Side::Rebel && s.ability == crate::sim::units::Ability::Doubt {
            Some(lang::tr("Düşmüş Gözcü", "Fallen Watcher"))
        } else {
            lang::ability(s.ability)
        };
        if let Some(a) = passive {
            body.push_str(&format!("\n{a}"));
        }
        if u.doubt > 0 {
            body.push_str(&format!("\nŞüphe {}/4 · V diren", u.doubt));
        }
        if let Some(t) = b.map.get(&u.hex) {
            body.push_str(&format!("\nZemin: {} ({})", lang::terrain(*t), lang::terrain_rule(*t)));
        }
        if u.side == b.active {
            body.push_str(if u.attacked {
                "\nBu tur işi bitti."
            } else if u.moved {
                "\nYürüdü; saldırabilir."
            } else {
                "\nHazır."
            });
        }
        if b.deploying() && game.selected == Some(u.id) {
            body.push_str("\nShift+tık · konuşlan");
        }
        if game.selected == Some(u.id)
            && !u.attacked
            && !b.used
            && let Some(label) = crate::sim::battle::Battle::skill(u.kind)
        {
            let ok = game.hover.is_some_and(|h| b.valid_skill(u.id, h));
            body.push_str(&format!(
                "\n{} · {label} {}",
                format!("{:?}", opts.skill()).replace("Key", ""),
                if ok { "✓" } else { "" }
            ));
        }
        if lang::en() {
            body = format!(
                "HP {}/{} · ATK {} · DEF {} · Move {} · Range {}",
                u.hp,
                max_hp,
                s.atk,
                s.def,
                b.move_points(u),
                s.range
            );
            if let Some(passive) = passive {
                body.push_str(&format!("\n{passive}"));
            }
            if u.doubt > 0 {
                body.push_str(&format!("\nDoubt {}/4 · V resist", u.doubt));
            }
            if let Some(t) = b.map.get(&u.hex) {
                body.push_str(&format!("\n{} · {}", lang::terrain(*t), lang::terrain_rule(*t)));
            }
            if game.selected == Some(u.id) {
                if b.deploying() {
                    body.push_str("\nShift + click to deploy");
                }
                if !b.used
                    && let Some(skill) = lang::skill(u.kind)
                {
                    body.push_str(&format!("\n{:?} · {skill}", opts.skill()));
                }
            }
        }
        if game.selected == Some(u.id)
            && let Some(d) = game
                .hover
                .and_then(|h| b.unit_at(h))
                .filter(|d| game.sees(d) && b.can_attack(u.id, d.id))
        {
            let (mean, kill) = b.forecast(u, d, u.hex, false);
            let counter = if u.hex.distance(d.hex) == 1 { 1. - kill } else { 0. };
            body = localized!(
                "{} · ort. {mean:.1} hasar\nÖldürme %{:.0} · karşılık %{:.0}",
                "{} · {mean:.1} expected damage\nKill {:.0}% · counter {:.0}%",
                lang::unit_title(b, d.kind),
                kill * 100.,
                counter * 100.
            );
        }
        let sub = format!("{} · {}", lang::side(u.side), lang::epithet(u.kind));
        (lang::unit_title(b, u.kind).to_string(), side_text(u.side), sub, body, Some(u.kind))
    } else if let Some(t) = game.hover.and_then(|h| b.map.get(&h)) {
        (
            lang::terrain(*t).to_string(),
            HEAVEN_GOLD,
            lang::tr("Zemin", "Terrain").to_string(),
            lang::terrain_rule(*t).to_string(),
            None,
        )
    } else {
        (String::new(), INK, String::new(), String::new(), None)
    };
    let show_card = !title.is_empty();
    put(&mut texts.p4(), title, title_c);
    put(&mut texts.p5(), sub, DIM);
    put(&mut texts.p6(), body, BONE);
    for mut node in &mut card_box {
        node.display = if show_card { Display::Flex } else { Display::None };
    }
    for (mut img, mut node) in &mut portrait {
        let d = if face.is_some() { Display::Flex } else { Display::None };
        if node.display != d {
            node.display = d;
        }
        if let Some(k) = face {
            let h = art.portrait(k);
            if img.image != h {
                img.image = h;
            }
        }
    }
    for (mut v, _) in &mut end_btn {
        show(&mut v, you);
    }
    let log = game.log.iter().rev().take(7).rev().cloned().collect::<Vec<_>>().join("\n");
    let log = match game.lesson {
        Some(i) if i < 4 => {
            let steps = if lang::en() {
                [
                    "Select an angel with Tab. Click a lit tile to move.",
                    "Hover over a red target. Click to attack. A 4+ hits. Each 5+ defence cancels one hit.",
                    "Azazel and Semyaza defect at 4 doubt. Keep Michael beside them.",
                    "End your turn with Enter. Protect Michael and the throne.",
                ]
            } else {
                [
                    "Tab ile bir melek seç. Aydınlık karoya tıklayarak yürü.",
                    "Kırmızı hedefin üstüne gel ve tıkla. Saldırıda 4+ isabet eder. Savunmada her 5+ bir isabeti siler.",
                    "Azazel ve Semyaza 4 şüphede isyana geçer. Michael yanlarında durunca şüphe azalır.",
                    "Enter ile turu bitir. Michael’ı ve tahtı koru.",
                ]
            };
            format!("{}/4 · H →\n{}", i + 1, steps[i])
        }
        _ => log,
    };
    put(&mut texts.p7(), log, BONE);
}

/// Zar kararı ve turu bitir düğmesinin üstüne gelme rengi; ayrı sistem, çünkü
/// aynı sistemde iki ParamSet `Text`'e yazınca Bevy B0001 ile durur.
pub fn verdict(
    game: Res<Game>,
    screen: Res<Screen>,
    dice: Res<DiceShow>,
    mut verdict_q: TextQ<DiceVerdict>,
    end_btn: Query<&RelativeCursorPosition, With<EndTurnButton>>,
    mut end_text: Query<(&mut Text, &mut TextColor), (With<EndTurnText>, Without<DiceVerdict>)>,
) {
    if *screen != Screen::Battle {
        return;
    }
    let _ = &game;
    // zar kararı
    let verdict = match dice.exchange() {
        Some((ex, _, _)) if dice.settled() => {
            let counter = if dice.stage == 1 {
                lang::tr("KARŞILIK · ", "COUNTER · ")
            } else {
                ""
            };
            if ex.killed {
                (
                    localized!("{counter}{} HASAR · DÜŞTÜ", "{counter}{} DAMAGE · FELL", ex.damage),
                    BLOOD,
                )
            } else if ex.damage > 0 {
                (localized!("{counter}{} HASAR", "{counter}{} DAMAGE", ex.damage), BONE)
            } else {
                (localized!("{counter}ENGELLENDİ", "{counter}BLOCKED"), HEAVEN_GOLD)
            }
        }
        _ => (String::new(), BONE),
    };
    put(&mut verdict_q, verdict.0, verdict.1);
    let hovered = end_btn.iter().any(|c| c.cursor_over());
    let c = if hovered { HEAVEN_GOLD } else { BONE };
    for (mut label, mut t) in &mut end_text {
        label.0 = if lang::en() { "END TURN" } else { "TURU BİTİR" }.into();
        if t.0 != c {
            t.0 = c;
        }
    }
}

/// Büyük duyuru (tur başı, Kızıl Ay, ihanet, zafer).
pub fn banner(
    game: Res<Game>,
    screen: Res<Screen>,
    banner: Res<Banner>,
    mut banner_q: ParamSet<(TextQ<BannerText>, TextQ<BannerSub>)>,
    mut shade: Query<&mut BackgroundColor, With<BannerShade>>,
) {
    if *screen != Screen::Battle {
        return;
    }
    let b = &game.battle;
    let (bt, bs, bc) = if banner.ttl > 0.0 {
        (banner.text.clone(), banner.sub.clone(), banner.color)
    } else {
        (String::new(), String::new(), BONE)
    };
    let fade = banner.ttl.clamp(0.0, 0.4) / 0.4;
    for mut bg in &mut shade {
        bg.0 = NIGHT.with_alpha(0.82 * fade);
    }
    for (mut t, mut c) in banner_q.p0().iter_mut() {
        if t.0 != bt {
            t.0 = bt.clone();
        }
        c.0 = bc.with_alpha(fade);
    }
    let next = if game.campaign.is_some() {
        lang::tr("Enter: sefer", "Enter · campaign")
    } else {
        lang::tr("Enter: menü", "Enter · menu")
    };
    let continuing = (1..=5).contains(&b.setup.chapter) && game.playback.is_none() && game.duel.is_none();
    let sub = if b.winner.is_some() && !continuing {
        format!("{bs}\n{next}")
    } else {
        bs
    };
    for (mut t, mut c) in banner_q.p1().iter_mut() {
        if t.0 != sub {
            t.0 = sub.clone();
        }
        c.0 = BONE.with_alpha(fade);
    }
}

/// Birliklerin üstündeki ad ve can çipleri, zar tepsisi levhaları.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn labels(
    mut commands: Commands,
    game: Res<Game>,
    screen: Res<Screen>,
    dice: Res<DiceShow>,
    fonts: Res<Fonts>,
    art: Res<Art>,
    canvas: Res<Canvas>,
    window: Query<&Window, With<PrimaryWindow>>,
    cam: Query<(&Camera, &GlobalTransform, &Transform), With<MainCamera>>,
    views: Query<(&crate::board::UnitView, &GlobalTransform)>,
    layer: Query<Entity, With<LabelLayer>>,
    mut labels: Query<(Entity, &UnitLabel, &mut Node, &mut Visibility, &mut ZIndex, &Children), Without<DiceLabel>>,
    chips: Query<&Children, (Without<UnitLabel>, Without<DiceLabel>)>,
    mut parts: ParamSet<(
        TextQ<LabelName>,
        TextQ<LabelHp>,
        Query<&mut Node, (With<LabelReady>, Without<UnitLabel>, Without<DiceLabel>)>,
        Query<(&DiceLabelText, &mut Text, &mut TextColor)>,
    )>,
    mut dice_labels: Query<(&DiceLabel, &mut Node, &mut Visibility), (Without<UnitLabel>, Without<LabelReady>)>,
) {
    let (Ok(window), Ok((camera, cam_gt, cam_t)), Ok(layer)) = (window.single(), cam.single(), layer.single()) else {
        return;
    };
    let on = *screen == Screen::Battle;
    let project = |p: Vec3| -> Option<Vec2> {
        let v = camera.world_to_viewport(cam_gt, p).ok()?;
        Some(canvas_to_window(window, canvas.size, v))
    };
    // yeni birlikler için çip aç: geniş, saydam bir kutu çipi ortalar; kenara
    // yakın etiket daralıp kırılmaz
    for (v, _) in &views {
        if !labels.iter().any(|(_, l, ..)| l.0 == v.id) {
            let chip = commands
                .spawn(Node {
                    padding: UiRect::new(Val::Px(7.0), Val::Px(8.0), Val::Px(2.0), Val::Px(3.0)),
                    ..row(5.0)
                })
                .with_children(|c| {
                    c.spawn(bg(&art.chip, 6.0));
                    c.spawn((
                        Node {
                            width: Val::Px(9.0),
                            height: Val::Px(9.0),
                            display: Display::None,
                            ..default()
                        },
                        ImageNode::new(art.ember.clone()),
                        LabelReady,
                    ));
                    c.spawn((
                        Text::new(""),
                        font(&fonts.bold, 12.0),
                        TextColor(BONE),
                        TextLayout {
                            linebreak: LineBreak::NoWrap,
                            ..default()
                        },
                        LabelName,
                    ));
                    c.spawn((
                        Text::new(""),
                        font(&fonts.bold, 13.0),
                        TextColor(BONE),
                        TextLayout {
                            linebreak: LineBreak::NoWrap,
                            ..default()
                        },
                        LabelHp,
                    ));
                })
                .id();
            let label = commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Px(240.0),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    Visibility::Hidden,
                    ZIndex(0),
                    UnitLabel(v.id),
                ))
                .add_child(chip)
                .id();
            commands.entity(layer).add_child(label);
        }
    }
    let mut positions = Vec::<Vec2>::new();
    for (e, l, mut node, mut vis, mut z, children) in &mut labels {
        let Some((_, gt)) = views.iter().find(|(v, _)| v.id == l.0) else {
            commands.entity(e).despawn();
            continue;
        };
        let Some(u) = game.battle.units.iter().find(|u| u.id == l.0) else {
            continue;
        };
        let pos = if on && u.alive() && game.sees(u) {
            project(gt.translation() + Vec3::Y * 1.15)
        } else {
            None
        };
        show(&mut vis, pos.is_some());
        let Some(p) = pos else { continue };
        // kenardaki çip ekrandan taşmasın
        let x = p.x.clamp(70.0, window.width() - 70.0);
        node.left = Val::Px(x - 120.0);
        let mut y = p.y;
        for _ in 0..4 {
            if positions.iter().all(|v| (v.x - x).abs() > 152. || (v.y - y).abs() > 22.) {
                break;
            }
            y += 24.;
        }
        positions.push(Vec2::new(x, y));
        node.top = Val::Px(y - 12.0);
        let zi = ZIndex(p.y as i32);
        if *z != zi {
            *z = zi;
        }
        let name = if game.battle.evacuate.contains(&u.id) {
            format!("+ {}", lang::kind(u.kind))
        } else if game.battle.panicked(u) {
            format!("! {}", lang::kind(u.kind))
        } else {
            lang::unit_title(&game.battle, u.kind).to_string()
        };
        let hp = format!("{}", u.hp);
        let ready = u.side == game.battle.active && !u.attacked;
        let name_c = if game.selected == Some(u.id) { HEAVEN_GOLD } else { BONE };
        for chip in children.iter() {
            let Ok(kids) = chips.get(chip) else { continue };
            for part in kids.iter() {
                if let Ok((mut t, mut c)) = parts.p0().get_mut(part) {
                    if t.0 != name {
                        t.0 = name.clone();
                    }
                    if c.0 != name_c {
                        c.0 = name_c;
                    }
                }
                if let Ok((mut t, mut c)) = parts.p1().get_mut(part) {
                    if t.0 != hp {
                        t.0 = hp.clone();
                    }
                    let want = side_text(u.side);
                    if c.0 != want {
                        c.0 = want;
                    }
                }
                if let Ok(mut n) = parts.p2().get_mut(part) {
                    let d = if ready { Display::Flex } else { Display::None };
                    if n.display != d {
                        n.display = d;
                    }
                }
            }
        }
    }
    // zar levhaları tepsinin üstünde
    let content = |r: u8| {
        dice.exchange().map(|(ex, a, df)| {
            let strike = if dice.stage == 1 {
                lang::tr("KARŞILIK", "COUNTER")
            } else {
                lang::tr("SALDIRI", "ATTACK")
            };
            if r == 0 {
                (
                    roll_line(&ex.attack, &format!("{strike} · {}", lang::side(a)), lang::tr("isabet", "hits")),
                    side_text(a),
                )
            } else {
                (
                    roll_line(
                        &ex.defense,
                        &localized!("SAVUNMA · {}", "DEFENCE · {}", lang::side(df)),
                        lang::tr("engel", "blocks"),
                    ),
                    side_text(df),
                )
            }
        })
    };
    for (d, mut node, mut vis) in &mut dice_labels {
        let anchor = Vec3::new(if d.0 == 0 { -0.3 } else { 0.3 }, -0.55, -crate::dice::DEPTH);
        let world = cam_t.translation + cam_t.rotation * anchor;
        match (content(d.0), project(world)) {
            (Some(_), Some(p)) if on => {
                node.left = Val::Px(if d.0 == 0 { p.x - 340.0 } else { p.x - 20.0 });
                node.top = Val::Px(p.y - 72.0);
                show(&mut vis, true);
            }
            _ => show(&mut vis, false),
        }
    }
    for (d, mut text, mut col) in parts.p3().iter_mut() {
        if let Some((t, c)) = content(d.0) {
            if text.0 != t {
                text.0 = t;
            }
            if col.0 != c {
                col.0 = c;
            }
        }
    }
}
