//! Arayüz: üst şerit (tur, sıra, cephe, Kızıl Ay), birlik kartı, savaş
//! günlüğü, turu bitir düğmesi, zar dökümü, büyük duyuru ve birliklerin
//! üstündeki can etiketleri. Dil: koyu mürekkep levha, ince altın çerçeve;
//! altın Göksel Ordu, kan kırmızısı isyan ve tehdit.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use bevy::window::PrimaryWindow;

use crate::board::{canvas_to_window, side_color, side_text, MainCamera, HEAVEN_GOLD, REBEL_RED};
use crate::dice::DiceShow;
use crate::lang;
use crate::ps2::Canvas;
use crate::sim::battle::{Roll, MAX_DICE};
use crate::sim::units::Side;
use crate::{Banner, Game, Screen};

pub const BONE: Color = Color::srgb(0.95, 0.92, 0.85);
pub const INK: Color = Color::srgba(0.05, 0.04, 0.06, 0.82);
pub const DIM: Color = Color::srgb(0.68, 0.64, 0.58);

#[derive(Resource)]
pub struct Fonts {
    pub display: Handle<Font>,
    pub bold: Handle<Font>,
    pub regular: Handle<Font>,
}

pub fn font(face: &Handle<Font>, px: f32) -> TextFont {
    TextFont { font: face.clone().into(), font_size: FontSize::Px(px), ..default() }
}

#[derive(Component)]
pub struct HudRoot;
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
pub struct CardBody;
#[derive(Component)]
pub struct CardBox;
#[derive(Component)]
pub struct LogText;
#[derive(Component)]
pub struct EndTurnButton;
#[derive(Component)]
pub struct EndTurnText;
#[derive(Component)]
pub struct DiceLabel(u8);
#[derive(Component)]
pub struct DiceVerdict;
#[derive(Component)]
pub struct BannerText;
#[derive(Component)]
pub struct BannerSub;
#[derive(Component)]
pub struct UnitLabel(u32);

fn panel() -> impl Bundle {
    (BackgroundColor(INK), BorderColor::all(HEAVEN_GOLD.with_alpha(0.55)))
}

pub fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    let fonts = Fonts {
        display: assets.load("fonts/NotoSerifDisplay-Black.ttf"),
        bold: assets.load("fonts/NotoSans-Bold.ttf"),
        regular: assets.load("fonts/NotoSans-Regular.ttf"),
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
    let boxed = |n: Node| Node { padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)), border: UiRect::all(Val::Px(1.0)), ..n };

    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
            HudRoot,
            GlobalZIndex(5),
        ))
        .with_children(|root| {
            // üst şerit
            root.spawn((boxed(Node { column_gap: Val::Px(18.0), align_items: AlignItems::Center, ..abs(Some(16.0), None, Some(14.0), None) }), panel()))
                .with_children(|p| {
                    p.spawn((Text::new(""), font(&f.display, 24.0), TextColor(BONE), TopRound));
                    p.spawn((Text::new(""), font(&f.bold, 20.0), TextColor(HEAVEN_GOLD), TopSide));
                    p.spawn((Text::new(""), font(&f.regular, 17.0), TextColor(DIM), TopFront));
                    p.spawn((Text::new(""), font(&f.bold, 17.0), TextColor(REBEL_RED), TopMoon));
                });
            // tuş ipuçları
            root.spawn((
                Text::new("Sol tık: seç / yürü / saldır · Sağ tık: bırak · Tab: sıradaki\nWASD: kaydır · Q/E: döndür · Tekerlek: yakınlaş · Esc: menü"),
                font(&f.regular, 14.0),
                TextColor(BONE.with_alpha(0.7)),
                TextLayout::justify(Justify::Right),
                abs(None, Some(16.0), Some(14.0), None),
            ));
            // birlik kartı
            root.spawn((
                boxed(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), width: Val::Px(330.0), ..abs(Some(16.0), None, None, Some(16.0)) }),
                panel(),
                CardBox,
            ))
            .with_children(|p| {
                p.spawn((Text::new(""), font(&f.display, 22.0), TextColor(BONE), CardTitle));
                p.spawn((Text::new(""), font(&f.regular, 15.0), TextColor(BONE), CardBody));
            });
            // günlük ve turu bitir
            root.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(8.0), align_items: AlignItems::End, ..abs(None, Some(16.0), None, Some(16.0)) },))
                .with_children(|p| {
                    p.spawn((
                        boxed(Node::default()),
                        BackgroundColor(Color::srgba(0.35, 0.25, 0.05, 0.9)),
                        BorderColor::all(HEAVEN_GOLD),
                        RelativeCursorPosition::default(),
                        EndTurnButton,
                    ))
                    .with_children(|b| {
                        b.spawn((Text::new("TURU BİTİR  [Boşluk]"), font(&f.bold, 17.0), TextColor(BONE), EndTurnText));
                    });
                    p.spawn((boxed(Node { width: Val::Px(400.0), ..default() }), panel())).with_children(|b| {
                        b.spawn((Text::new(""), font(&f.regular, 14.0), TextColor(BONE), LogText));
                    });
                });
            // zar dökümü: iki etiket zarların üstünde, karar ortada
            for row in 0..2u8 {
                root.spawn((
                    Text::new(""),
                    font(&f.bold, 16.0),
                    TextColor(BONE),
                    Node { padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)), border: UiRect::all(Val::Px(1.0)), ..abs(Some(0.0), None, Some(0.0), None) },
                    BackgroundColor(INK),
                    BorderColor::all(HEAVEN_GOLD.with_alpha(0.4)),
                    Visibility::Hidden,
                    DiceLabel(row),
                ));
            }
            root.spawn((
                Text::new(""),
                font(&f.display, 34.0),
                TextColor(BONE),
                TextShadow::default(),
                TextLayout::justify(Justify::Center),
                Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), bottom: Val::Percent(43.0), ..default() },
                DiceVerdict,
            ));
            // büyük duyuru
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    top: Val::Percent(24.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(6.0),
                    ..default()
                },
            ))
            .with_children(|p| {
                p.spawn((Text::new(""), font(&f.display, 54.0), TextColor(BONE), TextShadow::default(), BannerText));
                p.spawn((Text::new(""), font(&f.bold, 20.0), TextColor(BONE), TextShadow::default(), BannerSub));
            });
        });
    commands.insert_resource(fonts);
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

fn roll_line(r: &Roll, title: &str, verb: &str) -> String {
    let mods = if r.mods.is_empty() {
        String::new()
    } else {
        format!("\n{}", r.mods.iter().map(|m| lang::modifier(*m)).collect::<Vec<_>>().join(" · "))
    };
    format!("{title}: {} zar, {}+ » {} {verb}{mods}", r.dice.len(), r.need, r.successes())
}

pub fn update(
    game: Res<Game>,
    screen: Res<Screen>,
    dice: Res<DiceShow>,
    mut root: Query<&mut Visibility, With<HudRoot>>,
    mut texts: ParamSet<(
        Query<(&mut Text, &mut TextColor), With<TopRound>>,
        Query<(&mut Text, &mut TextColor), With<TopSide>>,
        Query<(&mut Text, &mut TextColor), With<TopFront>>,
        Query<(&mut Text, &mut TextColor), With<TopMoon>>,
        Query<(&mut Text, &mut TextColor), With<CardTitle>>,
        Query<(&mut Text, &mut TextColor), With<CardBody>>,
        Query<(&mut Text, &mut TextColor), With<LogText>>,
        Query<(&mut Text, &mut TextColor), With<DiceVerdict>>,
    )>,
    mut card_box: Query<&mut Visibility, (With<CardBox>, Without<HudRoot>)>,
    mut end_btn: Query<(&mut Visibility, &RelativeCursorPosition, &mut BackgroundColor), (With<EndTurnButton>, Without<HudRoot>, Without<CardBox>)>,
) {
    let on = *screen == Screen::Battle;
    for mut v in &mut root {
        let want = if on { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
    if !on {
        return;
    }
    let b = &game.battle;
    put(&mut texts.p0(), format!("TUR {}/{}", b.round, b.setup.max_rounds), BONE);
    let you = game.human_turn();
    let side_line = format!("{}{}", lang::side(b.active), if you { " · senin sıran" } else { "" });
    put(&mut texts.p1(), side_line, side_text(b.active));
    let throne = if b.throne().is_some() { format!(" · İsyan tahtta {}/3", b.hold[Side::Rebel.index()]) } else { String::new() };
    put(&mut texts.p2(), format!("{}{throne}", lang::front(b.setup.front)), DIM);
    put(&mut texts.p3(), if b.blood_moon { "KIZIL AY".into() } else { String::new() }, side_text(Side::Rebel));

    // kart: seçili birlik, yoksa imlecin altındaki birlik ya da karo
    let focus = game.selected.and_then(|s| b.unit(s)).or_else(|| game.hover.and_then(|h| b.unit_at(h)));
    let (title, title_c, body) = if let Some(u) = focus {
        let s = u.kind.stats();
        let mut body = format!(
            "{} · {}\nCan {}/{} · Saldırı {} · Savunma {} · Hareket {}{}",
            lang::side(u.side),
            lang::epithet(u.kind),
            u.hp,
            s.hp,
            s.atk,
            s.def,
            b.move_points(u),
            if s.range > 1 { format!(" · Menzil {}", s.range) } else { String::new() }
        );
        if let Some(a) = lang::ability(s.ability) {
            body.push_str(&format!("\n{a}"));
        }
        if u.doubt > 0 {
            body.push_str(&format!("\nŞüphe {}/4", u.doubt));
        }
        if let Some(t) = b.map.get(&u.hex) {
            body.push_str(&format!("\nZemin: {} ({})", lang::terrain(*t), lang::terrain_rule(*t)));
        }
        if u.side == b.active {
            body.push_str(if u.attacked { "\nBu tur işi bitti." } else if u.moved { "\nYürüdü; saldırabilir." } else { "\nHazır." });
        }
        (lang::kind(u.kind).to_string(), side_text(u.side), body)
    } else if let Some(t) = game.hover.and_then(|h| b.map.get(&h)) {
        (lang::terrain(*t).to_string(), BONE, lang::terrain_rule(*t).to_string())
    } else {
        (String::new(), BONE, String::new())
    };
    let show_card = !title.is_empty();
    put(&mut texts.p4(), title, title_c);
    put(&mut texts.p5(), body, BONE);
    for mut v in &mut card_box {
        let want = if show_card { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
    let log = game.log.iter().rev().take(7).rev().cloned().collect::<Vec<_>>().join("\n");
    put(&mut texts.p6(), log, BONE);

    // zar kararı
    let verdict = match dice.exchange() {
        Some((ex, _, _)) if dice.settled() => {
            let counter = if dice.stage == 1 { "KARŞILIK · " } else { "" };
            if ex.killed {
                (format!("{counter}{} HASAR · DÜŞTÜ", ex.damage), REBEL_RED)
            } else if ex.damage > 0 {
                (format!("{counter}{} HASAR", ex.damage), BONE)
            } else {
                (format!("{counter}ENGELLENDİ"), HEAVEN_GOLD)
            }
        }
        _ => (String::new(), BONE),
    };
    put(&mut texts.p7(), verdict.0, verdict.1);

    for (mut v, cursor, mut bg) in &mut end_btn {
        let want = if you { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
        let c = if cursor.cursor_over() { Color::srgba(0.55, 0.4, 0.08, 0.95) } else { Color::srgba(0.35, 0.25, 0.05, 0.9) };
        if bg.0 != c {
            bg.0 = c;
        }
    }
    let _ = MAX_DICE;
}

/// Büyük duyuru (tur başı, Kızıl Ay, ihanet, zafer).
pub fn banner(
    game: Res<Game>,
    screen: Res<Screen>,
    banner: Res<Banner>,
    mut banner_q: ParamSet<(Query<(&mut Text, &mut TextColor), With<BannerText>>, Query<(&mut Text, &mut TextColor), With<BannerSub>>)>,
) {
    if *screen != Screen::Battle {
        return;
    }
    let b = &game.battle;
    // duyuru
    let (bt, bs, bc) = if banner.ttl > 0.0 { (banner.text.clone(), banner.sub.clone(), banner.color) } else { (String::new(), String::new(), BONE) };
    let fade = banner.ttl.clamp(0.0, 0.4) / 0.4;
    for (mut t, mut c) in banner_q.p0().iter_mut() {
        if t.0 != bt {
            t.0 = bt.clone();
        }
        c.0 = bc.with_alpha(fade);
    }
    let sub = if b.winner.is_some() { format!("{bs}\nEnter: menü") } else { bs };
    for (mut t, mut c) in banner_q.p1().iter_mut() {
        if t.0 != sub {
            t.0 = sub.clone();
        }
        c.0 = BONE.with_alpha(fade);
    }

}

/// Birliklerin üstündeki can etiketleri ve zar tepsisi etiketleri.
pub fn labels(
    mut commands: Commands,
    game: Res<Game>,
    screen: Res<Screen>,
    dice: Res<DiceShow>,
    fonts: Res<Fonts>,
    canvas: Res<Canvas>,
    window: Query<&Window, With<PrimaryWindow>>,
    cam: Query<(&Camera, &GlobalTransform, &Transform), With<MainCamera>>,
    views: Query<(&crate::board::UnitView, &GlobalTransform)>,
    mut labels: Query<(Entity, &UnitLabel, &mut Node, &mut Visibility, &Children, &mut BackgroundColor), Without<DiceLabel>>,
    mut label_text: Query<(&mut Text, &mut TextColor), (Without<DiceLabel>, Without<UnitLabel>)>,
    mut dice_labels: Query<(&DiceLabel, &mut Text, &mut Node, &mut Visibility, &mut TextColor), Without<UnitLabel>>,
) {
    let (Ok(window), Ok((camera, cam_gt, cam_t))) = (window.single(), cam.single()) else { return };
    let on = *screen == Screen::Battle;
    let project = |p: Vec3| -> Option<Vec2> {
        let v = camera.world_to_viewport(cam_gt, p).ok()?;
        Some(canvas_to_window(window, canvas.size, v))
    };
    // yeni birlikler için etiket aç
    for (v, _) in &views {
        if !labels.iter().any(|(_, l, ..)| l.0 == v.id) {
            commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        padding: UiRect::axes(Val::Px(6.0), Val::Px(1.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(INK),
                    BorderColor::all(side_color(v.side).with_alpha(0.8)),
                    Visibility::Hidden,
                    GlobalZIndex(3),
                    UnitLabel(v.id),
                ))
                .with_children(|p| {
                    p.spawn((Text::new(""), font(&fonts.bold, 13.0), TextColor(BONE)));
                });
        }
    }
    for (e, l, mut node, mut vis, children, mut bg) in &mut labels {
        let Some((v, gt)) = views.iter().find(|(v, _)| v.id == l.0) else {
            commands.entity(e).despawn();
            continue;
        };
        let unit = game.battle.units.iter().find(|u| u.id == l.0);
        let Some(u) = unit else { continue };
        let pos = if on && u.alive() { project(gt.translation() + Vec3::Y * 1.15) } else { None };
        let want = if pos.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
        let Some(p) = pos else { continue };
        node.left = Val::Px(p.x - 14.0);
        node.top = Val::Px(p.y - 12.0);
        let hero = u.kind.stats().hero;
        let text = if hero { format!("{} {}", lang::kind(u.kind), u.hp) } else { u.hp.to_string() };
        let ready = u.side == game.battle.active && !u.attacked;
        let fill = if ready { side_color(u.side).with_alpha(0.35) } else { INK };
        if bg.0 != fill {
            bg.0 = fill;
        }
        let _ = v;
        for c in children.iter() {
            if let Ok((mut t, mut col)) = label_text.get_mut(c) {
                if t.0 != text {
                    t.0 = text.clone();
                }
                let want = if u.side == crate::sim::units::Side::Heaven { HEAVEN_GOLD } else { Color::srgb(1.0, 0.45, 0.35) };
                if col.0 != want {
                    col.0 = want;
                }
            }
        }
    }
    // zar etiketleri tepsinin üstünde
    for (d, mut text, mut node, mut vis, mut col) in &mut dice_labels {
        let content = dice.exchange().map(|(ex, a, df)| {
            let strike = if dice.stage == 1 { "KARŞILIK" } else { "SALDIRI" };
            if d.0 == 0 {
                (roll_line(&ex.attack, &format!("{strike} · {}", lang::side(a)), "isabet"), side_text(a))
            } else {
                (roll_line(&ex.defense, &format!("SAVUNMA · {}", lang::side(df)), "engel"), side_text(df))
            }
        });
        let anchor = Vec3::new(if d.0 == 0 { -0.3 } else { 0.3 }, -0.55, -crate::dice::DEPTH);
        let world = cam_t.translation + cam_t.rotation * anchor;
        match (content, project(world)) {
            (Some((s, c)), Some(p)) if on => {
                if text.0 != s {
                    text.0 = s;
                }
                col.0 = c;
                node.left = Val::Px(if d.0 == 0 { p.x - 330.0 } else { p.x - 20.0 });
                node.top = Val::Px(p.y - 64.0);
                *vis = Visibility::Inherited;
            }
            _ => *vis = Visibility::Hidden,
        }
    }
}
