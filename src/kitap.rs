//! Lore ekranı ("Yeni Yaratılış"): iki sekme. Karakterler: solda gruplu
//! liste, sağda parşömende portre, unvan, değerler, geçmiş ve oyundaki yeri.
//! Çağlar: Yeni Yaratılış metninin bölümleri. Fare tekerleği ya da
//! PageUp/PageDown uzun metni kaydırır.

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::board::{side_text, HEAVEN_GOLD};
use crate::hud::{bg, font, hint_rows, shadow, Art, Fonts, BONE, DIM, INK};
use crate::lore::{self, Chapter};
use crate::sim::units::Kind;
use crate::sound::{Cue, Sfx};
use crate::{lang, Screen};

#[derive(Component)]
pub struct KitapRoot;
#[derive(Component)]
pub struct Tab(usize);
#[derive(Component)]
pub struct ListBox;
#[derive(Component)]
pub struct Entry(usize);
#[derive(Component)]
pub struct Portrait;
#[derive(Component)]
pub struct Page(u8);
#[derive(Component)]
pub struct PageScroll;

const P_NAME: u8 = 0;
const P_SUB: u8 = 1;
const P_STATS: u8 = 2;
const P_BODY: u8 = 3;
const P_WAR_HEAD: u8 = 4;
const P_WAR: u8 = 5;

/// Listedeki bir satır: başlık ya da seçilebilir öğe.
#[derive(Clone)]
enum Row {
    Heading(&'static str),
    Character(Kind),
    Chapter(usize, String),
}

#[derive(Resource)]
pub struct Kitap {
    tab: usize,
    sel: [usize; 2],
    built: Option<usize>,
    chapters: Vec<Chapter>,
    shown: Option<(usize, usize)>,
}

impl Kitap {
    fn rows(&self) -> Vec<Row> {
        match self.tab {
            0 => lore::GROUPS
                .iter()
                .flat_map(|(h, ks)| std::iter::once(Row::Heading(h)).chain(ks.iter().map(|k| Row::Character(*k))))
                .collect(),
            _ => {
                let mut out = Vec::new();
                let mut age = String::new();
                for (i, c) in self.chapters.iter().enumerate() {
                    if c.age != age {
                        age = c.age.clone();
                        out.push(Row::Heading(Box::leak(c.age.to_uppercase().into_boxed_str())));
                    }
                    if c.title != c.age {
                        out.push(Row::Chapter(i, c.title.clone()));
                    } else {
                        out.push(Row::Chapter(i, "Anlatı".into()));
                    }
                }
                out
            }
        }
    }

    fn selectable(&self) -> Vec<usize> {
        self.rows().iter().enumerate().filter(|(_, r)| !matches!(r, Row::Heading(_))).map(|(i, _)| i).collect()
    }
}

pub fn setup(mut commands: Commands, fonts: Res<Fonts>, art: Res<Art>) {
    let f = &*fonts;
    let chapters = lore::chapters();
    let mut k = Kitap { tab: 0, sel: [0, 0], built: None, chapters, shown: None };
    k.sel[0] = k.selectable()[0];
    k.tab = 1;
    k.sel[1] = k.selectable()[0];
    k.tab = 0;
    // çekim için: EW_SHOT_LORE=baal (karakter) ya da cag:3 (çağ bölümü)
    if let Ok(v) = std::env::var("EW_SHOT_LORE") {
        if let Some(n) = v.strip_prefix("cag:").and_then(|n| n.parse::<usize>().ok()) {
            k.tab = 1;
            let sel = k.selectable();
            k.sel[1] = sel[n.min(sel.len() - 1)];
        } else if let Some(i) = k.rows().iter().position(|r| matches!(r, Row::Character(c) if c.model() == v)) {
            k.sel[0] = i;
        }
    }
    commands.insert_resource(k);
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::new(Val::Px(36.0), Val::Px(36.0), Val::Px(26.0), Val::Px(22.0)),
                row_gap: Val::Px(14.0),
                ..default()
            },
            Visibility::Hidden,
            KitapRoot,
            BackgroundColor(crate::hud::NIGHT.with_alpha(1.)),
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            // başlık ve sekmeler
            root.spawn(Node { align_items: AlignItems::End, column_gap: Val::Px(28.0), ..default() }).with_children(|h| {
                h.spawn((Text::new("YENİ YARATILIŞ"), font(&f.display, 34.0), TextColor(HEAVEN_GOLD), shadow()));
                for (i, name) in ["Karakterler", "Çağlar"].iter().enumerate() {
                    h.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                            border: UiRect::bottom(Val::Px(3.0)),
                            margin: UiRect::bottom(Val::Px(4.0)),
                            ..default()
                        },
                        BorderColor::all(Color::NONE),
                        RelativeCursorPosition::default(),
                        Tab(i),
                    ))
                    .with_children(|t| {
                        t.spawn((Text::new(*name), font(&f.display, 22.0), TextColor(BONE)));
                    });
                }
            });
            // gövde: liste ve sayfa
            root.spawn(Node { flex_grow: 1.0, column_gap: Val::Px(22.0), min_height: Val::Px(0.0), ..default() }).with_children(|b| {
                b.spawn((Node {
                    border: UiRect::top(Val::Px(2.)),
                    width: Val::Px(310.0),
                    flex_shrink: 0.0,
                    padding: UiRect::all(Val::Px(14.0)),
                    ..default()
                },BorderColor::all(crate::hud::RIM),BackgroundColor(Color::srgb(0.095,0.033,0.029))))
                .with_children(|l| {
                    l.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            width: Val::Percent(100.0),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                        ScrollPosition::default(),
                        ListBox,
                    ));
                });
                b.spawn(Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::new(Val::Px(34.0), Val::Px(34.0), Val::Px(28.0), Val::Px(26.0)),
                    row_gap: Val::Px(10.0),
                    min_height: Val::Px(0.0),
                    ..default()
                })
                .with_children(|p| {
                    p.spawn(bg(&art.parchment, 14.0));
                    p.spawn(Node { column_gap: Val::Px(22.0), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() })
                        .with_children(|top| {
                            top.spawn((
                                Node { width: Val::Px(128.0), height: Val::Px(128.0), flex_shrink: 0.0, ..default() },
                                ImageNode::default(),
                                Portrait,
                            ));
                            top.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), ..default() }).with_children(|c| {
                                c.spawn((Text::new(""), font(&f.display, 34.0), TextColor(INK), Page(P_NAME)));
                                c.spawn((Text::new(""), font(&f.bold, 17.0), TextColor(INK), Page(P_SUB)));
                                c.spawn((Text::new(""), font(&f.regular, 15.0), TextColor(INK), Page(P_STATS)));
                            });
                        });
                    p.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(10.0),
                            flex_grow: 1.0,
                            min_height: Val::Px(0.0),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                        ScrollPosition::default(),
                        PageScroll,
                    ))
                    .with_children(|s| {
                        s.spawn((Text::new(""), font(&f.regular, 17.0), TextColor(INK), Page(P_BODY)));
                        s.spawn((
                            Text::new(""),
                            font(&f.bold, 16.0),
                            TextColor(Color::srgb(0.51, 0.086, 0.063)),
                            Node { margin: UiRect::top(Val::Px(8.0)), ..default() },
                            Page(P_WAR_HEAD),
                        ));
                        s.spawn((Text::new(""), font(&f.regular, 16.0), TextColor(INK), Page(P_WAR)));
                    });
                });
            });
            root.spawn(Node::default()).with_children(|h| {
                hint_rows(
                    h,
                    &art,
                    f,
                    &[&[("Yukarı/Aşağı", "seç"), ("Tab", "sekme"), ("Tekerlek", "kaydır"), ("Esc", "menü")]],
                    AlignItems::Start,
                );
            });
        });
}

#[allow(clippy::too_many_arguments)]
pub fn input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<MouseWheel>,
    mut screen: ResMut<Screen>,
    mut k: ResMut<Kitap>,
    mut sfx: ResMut<Sfx>,
    tabs: Query<(&Tab, &RelativeCursorPosition)>,
    entries: Query<(&Entry, &RelativeCursorPosition)>,
    mut list: Query<(&mut ScrollPosition, &RelativeCursorPosition), (With<ListBox>, Without<PageScroll>)>,
    mut page: Query<&mut ScrollPosition, (With<PageScroll>, Without<ListBox>)>,
) {
    if *screen != Screen::Lore {
        wheel.clear();
        return;
    }
    if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::Backspace) {
        *screen = Screen::Menu;
        return;
    }
    let mut tab = None;
    if keys.just_pressed(KeyCode::Tab) || keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::ArrowLeft) {
        tab = Some(1 - k.tab);
    }
    if keys.just_pressed(KeyCode::Digit1) {
        tab = Some(0);
    }
    if keys.just_pressed(KeyCode::Digit2) {
        tab = Some(1);
    }
    if mouse.just_pressed(MouseButton::Left) {
        for (t, c) in &tabs {
            if c.cursor_over() {
                tab = Some(t.0);
            }
        }
    }
    if let Some(t) = tab
        && t != k.tab
    {
        k.tab = t;
        sfx.play(Cue::Select, 0.4, 1.0);
    }
    let sel = k.selectable();
    let tabi = k.tab;
    let pos = sel.iter().position(|i| *i == k.sel[tabi]).unwrap_or(0);
    let step = (keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::KeyS)) as i32
        - (keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::KeyW)) as i32;
    let mut pick = None;
    if step != 0 {
        pick = Some(sel[(pos as i32 + step).rem_euclid(sel.len() as i32) as usize]);
    }
    if mouse.just_pressed(MouseButton::Left) {
        for (e, c) in &entries {
            if c.cursor_over() && sel.contains(&e.0) {
                pick = Some(e.0);
            }
        }
    }
    if let Some(p) = pick
        && p != k.sel[tabi]
    {
        k.sel[tabi] = p;
        sfx.play(Cue::Select, 0.3, 1.0);
    }
    // kaydırma: imleç listedeyse liste, değilse sayfa
    let mut dy = 0.0;
    for e in wheel.read() {
        dy -= match e.unit {
            MouseScrollUnit::Line => e.y * 40.0,
            MouseScrollUnit::Pixel => e.y,
        };
    }
    if keys.just_pressed(KeyCode::PageDown) {
        dy += 300.0;
    }
    if keys.just_pressed(KeyCode::PageUp) {
        dy -= 300.0;
    }
    if dy != 0.0 {
        let over_list = list.iter().any(|(_, c)| c.cursor_over());
        if over_list {
            for (mut s, _) in &mut list {
                s.0.y = (s.0.y + dy).max(0.0);
            }
        } else {
            for mut s in &mut page {
                s.0.y = (s.0.y + dy).max(0.0);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    mut commands: Commands,
    screen: Res<Screen>,
    fonts: Res<Fonts>,
    art: Res<Art>,
    mut k: ResMut<Kitap>,
    mut root: Query<&mut Visibility, With<KitapRoot>>,
    listbox: Query<Entity, With<ListBox>>,
    old: Query<Entity, With<Entry>>,
    mut tabs: Query<(&Tab, &mut BorderColor, &Children)>,
    mut entries: Query<(&Entry, &mut BackgroundColor, &mut BorderColor, &Children), Without<Tab>>,
    mut texts: Query<(&mut Text, &mut TextColor), (Without<Page>, Without<Entry>)>,
    mut pages: Query<(&Page, &mut Text, &mut TextColor, &mut Node), (Without<Portrait>, Without<Entry>)>,
    mut portrait: Query<(&mut ImageNode, &mut Node), (With<Portrait>, Without<Page>)>,
    mut scroll: Query<&mut ScrollPosition, With<PageScroll>>,
) {
    let on = *screen == Screen::Lore;
    for mut v in &mut root {
        crate::hud::show(&mut v, on);
    }
    if !on {
        return;
    }
    let rows = k.rows();
    // liste sekmeye göre yeniden kurulur
    if k.built != Some(k.tab)
        && let Ok(lb) = listbox.single()
    {
        for e in &old {
            commands.entity(e).despawn();
        }
        for (i, r) in rows.iter().enumerate() {
            let (label, face, px, color, top) = match r {
                Row::Heading(h) => (h.to_string(), &fonts.bold, 13.0, DIM, if i == 0 { 0.0 } else { 12.0 }),
                Row::Character(kind) => (lang::kind(*kind).to_string(), &fonts.bold, 17.0, side_text(kind.native_side()), 0.0),
                Row::Chapter(_, t) => (t.clone(), &fonts.bold, 16.0, BONE, 0.0),
            };
            let e = commands
                .spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                        margin: UiRect::top(Val::Px(top)),
                        border: UiRect::left(Val::Px(3.0)),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor::all(Color::NONE),
                    RelativeCursorPosition::default(),
                    Entry(i),
                ))
                .with_children(|t| {
                    t.spawn((Text::new(label), font(face, px), TextColor(color)));
                })
                .id();
            commands.entity(lb).add_child(e);
        }
        k.built = Some(k.tab);
    }
    for (t, mut border, kids) in &mut tabs {
        let sel = t.0 == k.tab;
        *border = BorderColor::all(if sel { HEAVEN_GOLD } else { Color::NONE });
        for c in kids.iter() {
            if let Ok((_, mut col)) = texts.get_mut(c) {
                col.0 = if sel { HEAVEN_GOLD } else { DIM };
            }
        }
    }
    let cur = k.sel[k.tab];
    for (e, mut bgc, mut border, _) in &mut entries {
        let sel = e.0 == cur;
        bgc.0 = if sel { Color::srgba(0.0, 0.0, 0.0, 0.4) } else { Color::NONE };
        *border = BorderColor::all(if sel { HEAVEN_GOLD } else { Color::NONE });
    }
    // sayfa: seçim değişince
    if k.shown == Some((k.tab, cur)) {
        return;
    }
    k.shown = Some((k.tab, cur));
    for mut s in &mut scroll {
        s.0 = Vec2::ZERO;
    }
    let set = |which: u8, s: String, c: Option<Color>, pages: &mut Query<(&Page, &mut Text, &mut TextColor, &mut Node), (Without<Portrait>, Without<Entry>)>| {
        for (p, mut t, mut col, mut node) in pages.iter_mut() {
            if p.0 == which {
                node.display = if s.is_empty() { Display::None } else { Display::Flex };
                t.0 = s.clone();
                if let Some(c) = c {
                    col.0 = c;
                }
            }
        }
    };
    match rows.get(cur) {
        Some(Row::Character(kind)) => {
            let c = lore::character(*kind);
            let st = kind.stats();
            let side = match kind.native_side() {
                crate::sim::units::Side::Heaven => Color::srgb(0.40, 0.25, 0.02),
                crate::sim::units::Side::Rebel => Color::srgb(0.51, 0.086, 0.063),
            };
            let mut stats = format!(
                "{} · can {} · saldırı {} · savunma {} · hareket {}{}",
                lang::side(kind.native_side()),
                st.hp,
                st.atk,
                st.def,
                st.mov,
                if st.range > 1 { format!(" · menzil {}", st.range) } else { String::new() }
            );
            if let Some(a) = lang::ability(st.ability) {
                stats.push('\n');
                stats.push_str(a);
            }
            set(P_NAME, lang::kind(*kind).to_string(), Some(side), &mut pages);
            set(P_SUB, c.title.to_string(), None, &mut pages);
            set(P_STATS, stats, None, &mut pages);
            set(P_BODY, c.story.to_string(), None, &mut pages);
            set(P_WAR_HEAD, "Bu savaşta".into(), None, &mut pages);
            set(P_WAR, c.war.to_string(), None, &mut pages);
            for (mut img, mut node) in &mut portrait {
                img.image = art.portrait(*kind);
                node.display = Display::Flex;
            }
        }
        Some(Row::Chapter(i, _)) => {
            let ch = &k.chapters[*i];
            set(P_NAME, ch.title.clone(), Some(INK), &mut pages);
            set(P_SUB, if ch.title == ch.age { String::new() } else { ch.age.clone() }, None, &mut pages);
            set(P_STATS, String::new(), None, &mut pages);
            set(P_BODY, ch.body.clone(), None, &mut pages);
            set(P_WAR_HEAD, String::new(), None, &mut pages);
            set(P_WAR, String::new(), None, &mut pages);
            for (_, mut node) in &mut portrait {
                node.display = Display::None;
            }
        }
        _ => {}
    }
}
