//! The poster mod menu (the Bob preset), laid out on the owner's mockup: a
//! dark top bar with the tabs, the mods as screen-printed posters standing
//! in a stone tray, and a torn parchment sheet beside the poster in front
//! with its settings. The 3D world (or the launcher's islands) stays behind.
//!
//! Every piece sits where the mockup has it, in the mockup's own 1671 by
//! 941 pixels fitted to the screen (`Mock`). Art comes from the packed
//! poster layers (`art/poster-*.png`); every label and value is drawn live
//! in the bundled faces. One `Scene` lays everything out and both drawing
//! and clicks read it, so they always agree.
use super::{Category, Click, Entry, Menu, ease, fade, inside, shown_with, spring};
use crate::art::Image;
use crate::hud_mods::{FILL_COLORS, TEXT_COLORS};
use crate::settings::{GameMode, HudKind, Settings};
use crate::sysfont::Weight;
use crate::ui::{Canvas, Layout, Warp};

const CREAM: u32 = 0xFFE8_DAB9;
const INK: u32 = 0xFF2A_2118;
const MUTED: u32 = 0xFFB9_AD94;
const BLUE: u32 = 0xFF26_45D9;

/// Packed layers: 0 cards, 1 icons, 2 chrome, 3 motion, 4 the tray, 5 its
/// lip and the control icons in white, 6 poster wear.
const CARDS: u32 = 0;
const ICONS: u32 = 1;
const CHROME: u32 = 2;
const TRAY: u32 = 4;
const LIP: u32 = 5;
const WEAR: u32 = 6;

/// Texel rectangles in the chrome layer (see `pack_poster_ui.py`).
const BAR: [u32; 4] = [22, 20, 212, 56];
const WORDMARK: [u32; 4] = [318, 37, 130, 20];
const PILL: [u32; 4] = [31, 118, 194, 52];
const PILL_ON: [u32; 4] = [287, 118, 194, 52];
const STRIP: [u32; 4] = [22, 313, 212, 46];
const PARCHMENT: [u32; 4] = [18, 397, 156, 102];
const DIVIDER: [u32; 4] = [216, 447, 143, 2];
const TAB: [u32; 4] = [593, 426, 158, 44];
const TAB_ON: [u32; 4] = [401, 426, 158, 44];
const TRACK_OFF: [u32; 4] = [39, 557, 114, 38];
const TRACK_ON: [u32; 4] = [231, 557, 114, 38];
const KNOB: [u32; 4] = [461, 557, 38, 38];
const SLIDE: [u32; 4] = [593, 573, 56, 6];
const SLIDE_FILL: [u32; 4] = [657, 573, 55, 6];
const HANDLE: [u32; 4] = [729, 566, 20, 20];
const SEGMENT: [[u32; 4]; 3] = [[17, 685, 49, 38], [71, 685, 50, 38], [125, 685, 50, 38]];
const SEGMENT_ON: [[u32; 4]; 3] = [[209, 685, 49, 38], [263, 685, 50, 38], [317, 685, 50, 38]];
const VALUE_BOX: [u32; 4] = [423, 682, 114, 44];
const SWATCH: [u32; 4] = [618, 680, 39, 45];
const DARK_BUTTON: [u32; 4] = [17, 810, 158, 44];
const LIGHT_BUTTON: [u32; 4] = [209, 810, 158, 44];
const SEARCH: [u32; 4] = [402, 827, 10, 11];
const CLOSE: [u32; 4] = [421, 828, 9, 9];
const MONITOR: [u32; 4] = [455, 827, 12, 10];
const RESET: [u32; 4] = [476, 827, 9, 10];
const CHEVRON: [u32; 4] = [494, 830, 10, 6];
const LEFT: [u32; 4] = [514, 827, 5, 10];
const RIGHT: [u32; 4] = [533, 828, 6, 9];
const PLUS: [u32; 4] = [551, 827, 10, 10];

/// The mockup's pieces, in its pixels.
const BAR_M: [f32; 4] = [313.0, 79.0, 1355.0, 136.0];
const WORDMARK_M: [f32; 4] = [343.0, 89.0, 603.0, 129.0];
const VERSION_X: f32 = 618.0;
const TABS_M: [[f32; 4]; 3] = [
    [786.0, 91.0, 878.0, 125.0],
    [896.0, 91.0, 986.0, 125.0],
    [1005.0, 91.0, 1150.0, 125.0],
];
const DIVIDER_M: [f32; 4] = [1189.0, 92.0, 1191.0, 124.0];
const SEARCH_M: [f32; 4] = [1229.0, 93.0, 1259.0, 123.0];
const CLOSE_M: [f32; 4] = [1302.0, 96.0, 1326.0, 120.0];
/// The tray's art and its lip (`tray_spec.json`'s trapezoid fitted to the
/// mockup's), and the middle of the recessed strip on the lip.
const TRAY_M: [f32; 4] = [87.0, 316.0, 1585.4, 727.2];
const LIP_M: [f32; 4] = [72.0, 712.9, 1599.7, 787.3];
const STRIP_Y: f32 = 755.0;
/// Poster corners (top left, top right, bottom right, bottom left) from
/// three to the left of the front poster to four to its right; the end
/// slots are where posters fade out.
const SLOTS: [[[f32; 2]; 4]; 8] = [
    [[95.0, 372.0], [150.0, 362.0], [147.0, 672.0], [78.0, 668.0]],
    [
        [148.0, 330.0],
        [228.0, 318.0],
        [218.0, 676.0],
        [122.0, 670.0],
    ],
    [
        [238.0, 278.0],
        [380.0, 252.0],
        [366.0, 686.0],
        [190.0, 676.0],
    ],
    [
        [372.0, 184.0],
        [733.0, 186.0],
        [722.0, 706.0],
        [366.0, 700.0],
    ],
    [
        [1250.0, 260.0],
        [1386.0, 285.0],
        [1396.0, 682.0],
        [1250.0, 686.0],
    ],
    [
        [1390.0, 325.0],
        [1480.0, 345.0],
        [1490.0, 671.0],
        [1400.0, 676.0],
    ],
    [
        [1480.0, 370.0],
        [1535.0, 395.0],
        [1546.0, 666.0],
        [1490.0, 670.0],
    ],
    [
        [1535.0, 400.0],
        [1570.0, 420.0],
        [1578.0, 662.0],
        [1545.0, 665.0],
    ],
];
/// A poster's own frame: the front poster's size.
const POSTER_W: f32 = 361.0;
const POSTER_H: f32 = 522.0;
const SHEET_M: [f32; 4] = [715.0, 190.0, 1252.0, 712.0];
const TOGGLE_M: [f32; 4] = [1165.0, 237.0, 1222.0, 266.0];
const SUBTABS_M: [[f32; 4]; 3] = [
    [748.0, 299.0, 903.0, 339.0],
    [907.0, 299.0, 1078.0, 339.0],
    [1083.0, 299.0, 1238.0, 339.0],
];
const SWATCHES_M: [[f32; 4]; 4] = [
    [915.0, 372.0, 963.0, 415.0],
    [978.0, 373.0, 1019.0, 414.0],
    [1036.0, 373.0, 1077.0, 414.0],
    [1093.0, 373.0, 1134.0, 414.0],
];
const PLUS_M: [f32; 4] = [1150.0, 373.0, 1197.0, 414.0];
const FILL_M: [f32; 4] = [916.0, 443.0, 958.0, 484.0];
const BACKGROUND_M: [f32; 4] = [1157.0, 449.0, 1212.0, 478.0];
const SLIDER_M: [f32; 4] = [896.0, 511.0, 1132.0, 543.0];
const VALUE_M: [f32; 4] = [1156.0, 511.0, 1222.0, 543.0];
const CORNERS_M: [[f32; 4]; 3] = [
    [905.0, 570.0, 1009.0, 604.0],
    [1011.0, 570.0, 1114.0, 604.0],
    [1117.0, 570.0, 1223.0, 604.0],
];
const EDIT_M: [f32; 4] = [752.0, 635.0, 1023.0, 670.0];
const RESET_M: [f32; 4] = [1114.0, 635.0, 1225.0, 670.0];
/// The sheet's left and right text edges.
const LEFT_X: f32 = 751.0;
const RIGHT_X: f32 = 1225.0;

/// The mockup's canvas fitted to the screen and centred.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Mock {
    k: f32,
    ox: f32,
    oy: f32,
}

impl Mock {
    const W: f32 = 1671.0;
    const H: f32 = 941.0;

    fn new(w: f32, h: f32) -> Self {
        let k = (w / Self::W).min(h / Self::H);
        Self {
            k,
            ox: (w - Self::W * k) / 2.0,
            oy: (h - Self::H * k) / 2.0,
        }
    }

    fn p(self, [x, y]: [f32; 2]) -> [f32; 2] {
        [self.ox + x * self.k, self.oy + y * self.k]
    }

    fn r(self, [x0, y0, x1, y1]: [f32; 4]) -> [f32; 4] {
        let ([a, b], [c, d]) = (self.p([x0, y0]), self.p([x1, y1]));
        [a, b, c, d]
    }

    fn s(self, size: f32) -> f32 {
        size * self.k
    }

    /// A Barlow face `em` mockup pixels across the em (the faces draw at
    /// their line height, 1.2 em).
    fn bar(self, em: f32) -> f32 {
        self.s(em * 1.2)
    }

    /// IBM Plex Mono `em` across the em (its line height is 1.3 em).
    fn mono(self, em: f32) -> f32 {
        self.s(em * 1.3)
    }
}

/// A motion frame: rows A1 flip, A2 ink stamp, A3 particles, A4 sheen, A5
/// spinner, A6 equaliser, B1 knob squash, B2 hover ring, B3 page streak, B4
/// parchment unfold; eight 96-texel frames each.
fn motion(row: u32, frame: u32) -> Image {
    Image::Poster(3, [frame.min(7) * 96, row * 96, 96, 96])
}

/// Once-only strips: 22 ms a frame (the motion spec's 176 ms strips).
const FRAME: f32 = 0.022;
/// The front poster's flip-in.
const FLIP: f32 = 0.14;

fn chrome(rect: [u32; 4]) -> Image {
    Image::Poster(CHROME, rect)
}

/// A poster card: 0 cobalt, 1 mustard, 2 red, 3 black, 4 cream, 5 green,
/// 6 back, 7 glow, 8 disabled.
fn card(i: u32) -> Image {
    Image::Poster(CARDS, [i % 5 * 192 + 17, i / 5 * 256 + 22, 159, 212])
}

fn icon(i: u32) -> Image {
    Image::Poster(ICONS, [i % 10 * 96, i / 10 * 96, 96, 96])
}

/// Each mod's place in the icon layer (the sheets' order).
fn icon_index(entry: Entry) -> u32 {
    match entry {
        Entry::Zoom => 0,
        Entry::SmoothZoom => 1,
        Entry::ToggleSprint => 2,
        Entry::RawInput => 3,
        Entry::NoHurtCam => 4,
        Entry::OldAnimations => 5,
        Entry::HitColor => 6,
        Entry::TntTimer => 7,
        Entry::BridgeTrainer => 8,
        Entry::BridgePace => 9,
        Entry::Crosshair => 10,
        Entry::BlockOutline => 11,
        Entry::Hud(kind) => match kind {
            HudKind::Keystrokes => 12,
            HudKind::Cps => 13,
            HudKind::Fps => 14,
            HudKind::Armor => 15,
            HudKind::Potions => 16,
            HudKind::Coordinates => 17,
            HudKind::Ping => 18,
            HudKind::Clock => 19,
            HudKind::Direction => 20,
            HudKind::Items => 21,
            HudKind::Resources => 22,
            HudKind::Saturation => 23,
            HudKind::Held => 24,
            HudKind::Server => 25,
            HudKind::Pack => 26,
            HudKind::Memory => 27,
            HudKind::Day => 28,
            HudKind::Combo => 29,
            HudKind::Bridge => 8,
            HudKind::Lyrics => 48,
        },
        Entry::ArmorDurability => 30,
        Entry::HudTheme => 31,
        Entry::ScoreboardNumbers => 32,
        Entry::ChatTimestamps => 33,
        Entry::CompactChat => 34,
        Entry::NickHider => 35,
        Entry::Fullbright => 36,
        Entry::Brightness => 37,
        Entry::Clouds => 38,
        Entry::TimeChanger => 39,
        Entry::ClearWeather => 40,
        Entry::GlintColor => 41,
        Entry::ParticleMultiplier => 42,
        Entry::Particles => 43,
        Entry::OwnNametag => 44,
        Entry::LowFire => 45,
        Entry::DynamicFov => 46,
        Entry::Mipmaps => 47,
        Entry::Lyrics => 48,
        Entry::LyricsSize => 49,
        Entry::LyricsColor => 50,
        Entry::LyricsOpacity => 51,
        Entry::LyricsMotion => 52,
        Entry::LyricsFights => 53,
        Entry::LyricsSync => 54,
        Entry::LyricsNext => 55,
        Entry::LyricsKaraoke => 56,
        Entry::SongNote => 57,
        Entry::LyricsRomanize => 50,
        Entry::LyricsLobbies => 48,
        Entry::FpsLimit => 58,
        Entry::MaxFps => 59,
        Entry::MetalHud => 60,
        Entry::KeepChunks => 61,
        Entry::Mode(mode) => 62 + GameMode::ALL.iter().position(|&m| m == mode).unwrap_or(0) as u32,
    }
}

/// Sheet 8's control icons in white, to tint (only the icon row, y 827+).
fn white(r: [u32; 4]) -> Image {
    Image::Poster(LIP, [r[0] * 2 - 768, r[1] * 2 - 1280, r[2] * 2, r[3] * 2])
}

/// A wear mask over a poster: halftone (0-3), scuffs (4-7), creases (8-11),
/// grime (12-15).
fn wear(i: u32) -> Image {
    let i = i % 16;
    Image::Poster(WEAR, [i % 4 * 256 + 50, i / 4 * 256 + 24, 156, 208])
}

/// A poster's card and whether its ink is dark: the mockup's own colours
/// for the mods it shows, the rest in turn.
fn colour(entry: Entry) -> (u32, bool) {
    let card = match entry {
        Entry::Hud(HudKind::Armor) => 0,
        Entry::Hud(HudKind::Keystrokes) => 1,
        Entry::Hud(HudKind::Potions) => 2,
        Entry::Crosshair => 3,
        Entry::ToggleSprint | Entry::Zoom => 4,
        other => [0, 1, 2, 3, 4, 5][icon_index(other) as usize % 6],
    };
    (card, matches!(card, 1 | 2 | 4))
}

/// The tabs, as the mockup has them.
const TABS: [(Category, &str); 3] = [
    (Category::All, "ALL"),
    (Category::Hud, "HUD"),
    (Category::Gameplay, "GAMEPLAY"),
];

/// The sheet's tabs for HUD mods.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum SheetTab {
    Layout,
    #[default]
    Appearance,
    Behavior,
}

impl SheetTab {
    const ALL: [SheetTab; 3] = [SheetTab::Layout, SheetTab::Appearance, SheetTab::Behavior];

    fn label(self) -> &'static str {
        match self {
            SheetTab::Layout => "Layout",
            SheetTab::Appearance => "Appearance",
            SheetTab::Behavior => "Behavior",
        }
    }
}

/// The posters in the tray: every mod but lyric settings (they live on the
/// Lyrics poster's sheet) and the game modes (the profile picker).
pub(super) fn posters(menu: &Menu, settings: &Settings) -> Vec<Entry> {
    shown_with(menu.category, &menu.query, settings, false)
        .into_iter()
        .filter(|e| !e.lyric_child() && !matches!(e, Entry::Mode(_)))
        .collect()
}

/// More settings a mod's sheet carries.
fn related(entry: Entry) -> Vec<Entry> {
    match entry {
        Entry::Hud(HudKind::Armor) => vec![Entry::ArmorDurability],
        Entry::Hud(HudKind::Bridge) | Entry::BridgeTrainer => vec![Entry::BridgePace],
        Entry::Zoom => vec![Entry::SmoothZoom],
        _ => Vec::new(),
    }
}

/// A setting's control on the sheet.
pub(super) enum Control {
    Switch([f32; 4]),
    /// Every choice, side by side.
    Segments(Vec<(String, [f32; 4])>),
    /// Back, the value, forward.
    Stepper([f32; 4], [f32; 4], [f32; 4]),
}

pub(super) struct Row {
    pub entry: Entry,
    /// The label's left edge and middle.
    pub label: [f32; 2],
    pub size: f32,
    pub control: Control,
}

/// The Appearance tab's controls for a HUD card.
pub(super) struct Look {
    pub kind: HudKind,
    pub swatches: [[f32; 4]; 4],
    pub plus: [f32; 4],
    pub fill: [f32; 4],
    pub background: [f32; 4],
    pub slider: [f32; 4],
    pub value: [f32; 4],
    pub corners: [[f32; 4]; 3],
    /// Text, Background, Opacity and Corners: left edge and middle.
    pub labels: [[f32; 2]; 4],
    pub on: [f32; 2],
}

pub(super) struct Sheet {
    pub entry: Entry,
    pub rect: [f32; 4],
    /// The title's left edge and middle.
    pub title: [f32; 2],
    /// The switch beside "Enabled".
    pub header: Option<[f32; 4]>,
    pub tabs: Vec<(SheetTab, [f32; 4])>,
    pub rows: Vec<Row>,
    pub look: Option<Look>,
    /// Layout: the size slider and its value.
    pub size: Option<(HudKind, [f32; 4], [f32; 4])>,
    /// Dotted lines between rows.
    pub dividers: Vec<f32>,
    /// A line of help, left edge and middle.
    pub note: Option<(&'static str, [f32; 2])>,
    pub edit: Option<[f32; 4]>,
    pub reset: [f32; 4],
}

pub(super) struct Poster {
    pub entry: Entry,
    pub index: usize,
    /// Signed distance from the front, in posters.
    pub depth: f32,
    pub corners: [[f32; 2]; 4],
    pub bounds: [f32; 4],
    pub alpha: f32,
}

pub(super) struct Scene {
    pub mock: Mock,
    pub bar: [f32; 4],
    /// The wordmark: back to the classic list.
    pub logo: [f32; 4],
    pub tabs: Vec<(Category, [f32; 4])>,
    pub divider: [f32; 4],
    pub search: [f32; 4],
    pub close: [f32; 4],
    pub tray: [f32; 4],
    pub lip: [f32; 4],
    pub profile: [f32; 4],
    pub prev: [f32; 4],
    pub next: [f32; 4],
    pub page: [f32; 2],
    /// The profile list's rows, above the profile, while it is open.
    pub modes: Vec<(GameMode, [f32; 4])>,
    /// Back to front.
    pub posters: Vec<Poster>,
    pub sheet: Option<Sheet>,
    pub count: usize,
}

/// Every choice of a value setting, found by stepping a copy through them.
pub(super) fn choices(entry: Entry, settings: &Settings) -> Vec<String> {
    let mut copy = settings.clone();
    let first = entry.value(&copy);
    let mut out = vec![first.clone()];
    for _ in 0..16 {
        entry.activate(&mut copy);
        let value = entry.value(&copy);
        if value == first {
            break;
        }
        out.push(value);
    }
    out
}

/// The poster's and the sheet's name: short, as the mockup has them.
fn short(entry: Entry) -> &'static str {
    match entry {
        Entry::Hud(HudKind::Armor) => "Armor",
        Entry::Hud(HudKind::Potions) => "Potions",
        Entry::Hud(HudKind::Direction) => "Direction",
        Entry::Hud(HudKind::Items) => "Items",
        Entry::Hud(HudKind::Resources) => "Resources",
        Entry::Hud(HudKind::Held) => "Held Item",
        Entry::Hud(HudKind::Server) => "Server",
        Entry::Hud(HudKind::Pack) => "Pack",
        Entry::Hud(HudKind::Day) => "Days",
        Entry::Hud(HudKind::Combo) => "Combo",
        Entry::ToggleSprint => "Sprint",
        Entry::Mipmaps => "Mipmaps",
        Entry::ScoreboardNumbers => "Scoreboard",
        Entry::ParticleMultiplier => "Particle Boost",
        other => title(other),
    }
}

fn title(entry: Entry) -> &'static str {
    let t = entry.title();
    t.split(" (").next().unwrap_or(t)
}

/// A poster's corners `d` posters from the front, between the mockup's
/// slots.
fn slot(d: f32) -> [[f32; 2]; 4] {
    let at = (d + 3.0).clamp(0.0, 7.0);
    let i = (at.floor() as usize).min(6);
    let t = at - i as f32;
    std::array::from_fn(|c| {
        std::array::from_fn(|a| SLOTS[i][c][a] + (SLOTS[i + 1][c][a] - SLOTS[i][c][a]) * t)
    })
}

pub(super) fn scene(menu: &Menu, layout: Layout, settings: &Settings) -> Scene {
    let m = Mock::new(layout.width, layout.height);
    let e = ease(menu.shown);
    // The bar drops in and the tray rises as the menu opens.
    let drop = -(1.0 - e) * 14.0;
    let rise = (1.0 - e) * 18.0;
    let at = |r: [f32; 4], dy: f32| {
        let q = m.r(r);
        [q[0], q[1] + dy, q[2], q[3] + dy]
    };
    let tabs = TABS
        .iter()
        .zip(TABS_M)
        .map(|(&(c, _), r)| (c, at(r, drop)))
        .collect();
    let list = posters(menu, settings);
    let count = list.len();
    let mut placed: Vec<Poster> = list
        .iter()
        .enumerate()
        .filter_map(|(index, &entry)| {
            let d = index as f32 - menu.focus_f;
            if !(-3.0..=4.0).contains(&d) {
                return None;
            }
            let corners = slot(d).map(|c| {
                let [x, y] = m.p(c);
                [x, y + rise]
            });
            let alpha = e * if d < -2.0 {
                d + 3.0
            } else if d > 3.0 {
                4.0 - d
            } else {
                1.0
            };
            let xs = corners.map(|c| c[0]);
            let ys = corners.map(|c| c[1]);
            let bounds = [
                xs.iter().copied().fold(f32::MAX, f32::min),
                ys.iter().copied().fold(f32::MAX, f32::min),
                xs.iter().copied().fold(f32::MIN, f32::max),
                ys.iter().copied().fold(f32::MIN, f32::max),
            ];
            Some(Poster {
                entry,
                index,
                depth: d,
                corners,
                bounds,
                alpha,
            })
        })
        .collect();
    // Farthest first.
    placed.sort_by(|a, b| b.depth.abs().total_cmp(&a.depth.abs()));
    let strip = m.p([0.0, STRIP_Y])[1] + rise;
    let around = |x0: f32, x1: f32, half: f32| {
        [
            m.p([x0, 0.0])[0],
            strip - m.s(half),
            m.p([x1, 0.0])[0],
            strip + m.s(half),
        ]
    };
    let profile = around(160.0, 440.0, 16.0);
    let prev = around(737.0, 765.0, 16.0);
    let next = around(903.0, 931.0, 16.0);
    let focus = menu.focus.min(count.saturating_sub(1));
    let sheet = list
        .get(focus)
        .map(|&entry| sheet(entry, m, rise, menu.sheet_tab, settings));
    let modes = if menu.profiles {
        let n = GameMode::ALL.len() as f32;
        let row = m.s(34.0);
        GameMode::ALL
            .iter()
            .enumerate()
            .map(|(i, &mode)| {
                let y = profile[1] - m.s(12.0) - (n - i as f32) * row;
                (mode, [profile[0], y, profile[2], y + row])
            })
            .collect()
    } else {
        Vec::new()
    };
    Scene {
        mock: m,
        bar: at(BAR_M, drop),
        logo: at(WORDMARK_M, drop),
        tabs,
        divider: at(DIVIDER_M, drop),
        search: at(SEARCH_M, drop),
        close: at(CLOSE_M, drop),
        tray: at(TRAY_M, rise),
        lip: at(LIP_M, rise),
        profile,
        prev,
        next,
        page: [m.p([834.0, 0.0])[0], strip],
        modes,
        posters: placed,
        sheet,
        count,
    }
}

/// One setting's row: its label at `left`, its control ending at `right`,
/// around the middle `y` (all in mockup pixels).
fn row(
    entry: Entry,
    [left, right, y]: [f32; 3],
    compact: bool,
    settings: &Settings,
    at: &dyn Fn([f32; 4]) -> [f32; 4],
    pt: &dyn Fn(f32, f32) -> [f32; 2],
    m: Mock,
) -> Row {
    let (switch_w, switch_h) = if compact { (44.0, 23.0) } else { (57.0, 29.0) };
    let control = match entry.enabled(settings) {
        Some(_) => Control::Switch(at([
            right - switch_w,
            y - switch_h / 2.0,
            right,
            y + switch_h / 2.0,
        ])),
        None => {
            let options = choices(entry, settings);
            let fits =
                !compact && options.len() <= 3 && options.iter().all(|o| o.chars().count() <= 9);
            if fits {
                let x0 = right - 318.0;
                let sw = 318.0 / options.len() as f32;
                let segments = options
                    .into_iter()
                    .enumerate()
                    .map(|(i, o)| {
                        let sx = x0 + i as f32 * sw;
                        (o, at([sx, y - 17.0, sx + sw - 2.0, y + 17.0]))
                    })
                    .collect();
                Control::Segments(segments)
            } else {
                let (w, h) = if compact {
                    (108.0, 26.0)
                } else {
                    (190.0, 32.0)
                };
                let x0 = right - w;
                Control::Stepper(
                    at([x0, y - h / 2.0, x0 + h, y + h / 2.0]),
                    at([x0 + h, y - h / 2.0, right - h, y + h / 2.0]),
                    at([right - h, y - h / 2.0, right, y + h / 2.0]),
                )
            }
        }
    };
    Row {
        entry,
        label: pt(left, y),
        size: m.bar(if compact { 18.0 } else { 24.0 }),
        control,
    }
}

fn sheet(entry: Entry, m: Mock, rise: f32, tab: SheetTab, settings: &Settings) -> Sheet {
    let at = |r: [f32; 4]| {
        let q = m.r(r);
        [q[0], q[1] + rise, q[2], q[3] + rise]
    };
    let pt = |x: f32, y: f32| {
        let p = m.p([x, y]);
        [p[0], p[1] + rise]
    };
    let header = entry.enabled(settings).map(|_| at(TOGGLE_M));
    let mut tabs = Vec::new();
    let mut rows = Vec::new();
    let mut look = None;
    let mut size = None;
    let mut dividers = Vec::new();
    let mut note = None;
    let line = |y: f32| pt(0.0, y)[1];
    let rows_at = |entries: Vec<Entry>, first: f32, step: f32| -> (Vec<Row>, Vec<f32>) {
        let mut out = Vec::new();
        let mut lines = Vec::new();
        for (i, e) in entries.into_iter().enumerate() {
            let y = first + i as f32 * step;
            out.push(row(e, [LEFT_X, RIGHT_X, y], false, settings, &at, &pt, m));
            lines.push(line(y + step / 2.0));
        }
        (out, lines)
    };
    match entry {
        Entry::Hud(kind) => {
            tabs = SheetTab::ALL
                .iter()
                .zip(SUBTABS_M)
                .map(|(&t, r)| (t, at(r)))
                .collect();
            match tab {
                SheetTab::Appearance => {
                    look = Some(Look {
                        kind,
                        swatches: SWATCHES_M.map(at),
                        plus: at(PLUS_M),
                        fill: at(FILL_M),
                        background: at(BACKGROUND_M),
                        slider: at(SLIDER_M),
                        value: at(VALUE_M),
                        corners: CORNERS_M.map(at),
                        labels: [393.0, 463.0, 526.0, 586.0].map(|y| pt(LEFT_X, y)),
                        on: pt(1123.0, 463.0),
                    });
                    dividers = [432.0, 497.0, 557.0, 620.0].map(line).to_vec();
                }
                SheetTab::Layout => {
                    size = Some((
                        kind,
                        at([896.0, 377.0, 1132.0, 409.0]),
                        at([1156.0, 377.0, 1222.0, 409.0]),
                    ));
                    dividers = vec![line(432.0)];
                    note = Some(("Place it with Position on Screen.", pt(LEFT_X, 463.0)));
                }
                SheetTab::Behavior => {
                    let more = related(entry);
                    if more.is_empty() {
                        note = Some(("Nothing more to set for this one.", pt(LEFT_X, 393.0)));
                    } else {
                        (rows, dividers) = rows_at(more, 393.0, 64.0);
                    }
                }
            }
        }
        // The Lyrics poster carries every lyric setting, in two columns.
        Entry::Lyrics => {
            let music: Vec<Entry> = super::entries()
                .into_iter()
                .filter(|e| e.category() == Category::Music)
                .collect();
            let half = (RIGHT_X - LEFT_X - 24.0) / 2.0;
            for (i, e) in music.into_iter().enumerate() {
                let left = LEFT_X + (i % 2) as f32 * (half + 24.0);
                let y = 318.0 + (i / 2) as f32 * 52.0;
                rows.push(row(e, [left, left + half, y], true, settings, &at, &pt, m));
            }
        }
        _ => {
            let mut body = if header.is_none() {
                vec![entry]
            } else {
                Vec::new()
            };
            body.extend(related(entry));
            if body.is_empty() {
                note = Some((entry.note(), pt(LEFT_X, 330.0)));
            } else {
                (rows, dividers) = rows_at(body, 330.0, 64.0);
            }
        }
    }
    Sheet {
        entry,
        rect: at(SHEET_M),
        title: pt(765.0, 252.0),
        header,
        tabs,
        rows,
        look,
        size,
        dividers,
        note,
        edit: matches!(entry, Entry::Hud(_)).then(|| at(EDIT_M)),
        reset: at(RESET_M),
    }
}

/// A texel rectangle of a poster layer nine-sliced over `rect`: `border`
/// texels and `edge` GUI pixels at each side keep their shape.
fn nine(
    canvas: &mut Canvas<'_>,
    sheet: u32,
    src: [u32; 4],
    border: u32,
    rect: [f32; 4],
    edge: f32,
    a: f32,
) {
    let [sx, sy, sw, sh] = src;
    let b = border.min(sw / 2).min(sh / 2);
    let e = edge
        .min((rect[2] - rect[0]) / 2.0)
        .min((rect[3] - rect[1]) / 2.0);
    let xs = [sx, sx + b, sx + sw - b, sx + sw];
    let ys = [sy, sy + b, sy + sh - b, sy + sh];
    let dx = [rect[0], rect[0] + e, rect[2] - e, rect[2]];
    let dy = [rect[1], rect[1] + e, rect[3] - e, rect[3]];
    for j in 0..3 {
        for i in 0..3 {
            if xs[i + 1] <= xs[i] || ys[j + 1] <= ys[j] || dx[i + 1] <= dx[i] || dy[j + 1] <= dy[j]
            {
                continue;
            }
            let image = Image::Poster(sheet, [xs[i], ys[j], xs[i + 1] - xs[i], ys[j + 1] - ys[j]]);
            canvas.art(image, [dx[i], dy[j], dx[i + 1], dy[j + 1]], a);
        }
    }
}

fn centred(
    canvas: &mut Canvas<'_>,
    text: &str,
    r: [f32; 4],
    size: f32,
    weight: Weight,
    color: u32,
) {
    let tw = canvas.system_width(text, size, weight);
    let x = ((r[0] + r[2] - tw) / 2.0).round();
    let y = ((r[1] + r[3] - size) / 2.0).round();
    canvas.system_text(text, x, y, size, weight, color);
}

/// Words broken into lines no wider than `width` where they can be.
fn lines(canvas: &Canvas<'_>, text: &str, size: f32, width: f32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match out.last_mut() {
            Some(line)
                if canvas.system_width(&format!("{line} {word}"), size, Weight::Display)
                    <= width =>
            {
                line.push(' ');
                line.push_str(word);
            }
            _ => out.push(word.to_owned()),
        }
    }
    out
}

/// Text spread `track` GUI pixels apart, as the mockup's mono labels are.
/// Returns its width.
#[allow(clippy::too_many_arguments)]
fn spaced(
    canvas: &mut Canvas<'_>,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    weight: Weight,
    color: u32,
    track: f32,
) -> f32 {
    let mut pen = x;
    let mut buf = [0u8; 4];
    for c in text.chars() {
        pen += canvas.system_text(c.encode_utf8(&mut buf), pen, y, size, weight, color) + track;
    }
    pen - x - track
}

fn spaced_width(canvas: &Canvas<'_>, text: &str, size: f32, weight: Weight, track: f32) -> f32 {
    let n = text.chars().count() as f32;
    canvas.system_width(text, size, weight) + track * (n - 1.0).max(0.0)
}

/// Text in a box, its middle at `y`.
fn text_mid(
    canvas: &mut Canvas<'_>,
    text: &str,
    [x, y]: [f32; 2],
    size: f32,
    weight: Weight,
    color: u32,
) -> f32 {
    canvas.system_text(text, x, (y - size / 2.0).round(), size, weight, color)
}

pub(super) fn draw(menu: &Menu, canvas: &mut Canvas<'_>, settings: &Settings, mouse: (f32, f32)) {
    let e = ease(menu.shown);
    let s = scene(menu, canvas.layout, settings);
    let m = s.mock;
    let hover = |r: [f32; 4]| menu.open && inside(r, mouse);
    // The tray, in two halves for detail.
    let [x0, y0, x1, y1] = s.tray;
    let split = x0 + (x1 - x0) * (923.0 / 1845.0);
    canvas.art(
        Image::Poster(TRAY, [0, 0, 923, 507]),
        [x0, y0, split, y1],
        e,
    );
    canvas.art(
        Image::Poster(TRAY, [0, 512, 922, 507]),
        [split, y0, x1, y1],
        e,
    );
    // The poster under the mouse restarts its sheen when it changes.
    let under = s
        .posters
        .iter()
        .rev()
        .find(|p| menu.open && inside(p.bounds, mouse))
        .map(|p| p.index);
    if menu.hovered.get().map(|(i, _)| i) != under {
        menu.hovered.set(under.map(|i| (i, 0.0)));
    }
    for p in &s.posters {
        draw_poster(canvas, p, settings, menu, mouse, m);
    }
    // The lip, over the posters' feet.
    let [x0, y0, x1, y1] = s.lip;
    let split = x0 + (x1 - x0) * 0.5;
    canvas.art(Image::Poster(LIP, [0, 0, 941, 92]), [x0, y0, split, y1], e);
    canvas.art(
        Image::Poster(LIP, [0, 128, 941, 92]),
        [split, y0, x1, y1],
        e,
    );
    if let Some(sheet) = &s.sheet {
        draw_sheet(canvas, sheet, settings, menu, mouse, m);
    }
    // The strip on the lip: the profile and the page.
    let profile = GameMode::ALL
        .iter()
        .find(|&&mode| settings.mode_active(mode))
        .map_or("CUSTOM".to_owned(), |mode| mode.title().to_uppercase());
    let p = s.profile;
    let mid = (p[1] + p[3]) / 2.0;
    let small = m.mono(17.0);
    let label = spaced(
        canvas,
        "PROFILE:",
        m.p([175.0, 0.0])[0],
        (mid - small / 2.0).round(),
        small,
        Weight::Mono,
        fade(MUTED, e),
        m.s(1.5),
    );
    let _ = label;
    let big = m.mono(20.0);
    let vx = m.p([286.0, 0.0])[0];
    let vw = spaced(
        canvas,
        &profile,
        vx,
        (mid - big / 2.0).round(),
        big,
        Weight::Mono,
        fade(CREAM, e),
        m.s(1.5),
    );
    let o = if hover(p) { 1.0 } else { 0.8 };
    let cx = vx + vw + m.s(26.0);
    for dx in [0.0, 0.5] {
        canvas.art_tinted(
            white(CHEVRON),
            [cx + dx, mid - m.s(6.0), cx + dx + m.s(20.0), mid + m.s(6.0)],
            fade(CREAM, e * o),
        );
    }
    let page = format!(
        "{:02} / {:02}",
        (menu.focus + 1).min(s.count.max(1)),
        s.count
    );
    let size = m.mono(20.0);
    let pw = spaced_width(canvas, &page, size, Weight::Mono, m.s(1.0));
    spaced(
        canvas,
        &page,
        (s.page[0] - pw / 2.0).round(),
        (s.page[1] - size / 2.0).round(),
        size,
        Weight::Mono,
        fade(CREAM, e),
        m.s(1.0),
    );
    // A speed streak swipes across the counter when the page turns.
    if menu.flip_t < 8.0 * FRAME {
        let frame = (menu.flip_t / FRAME) as u32;
        let (cx, cy) = (s.page[0], s.page[1]);
        let r = [
            cx - m.s(70.0),
            cy - m.s(30.0),
            cx + m.s(70.0),
            cy + m.s(30.0),
        ];
        canvas.art(motion(8, frame), r, e * 0.8);
    }
    for (r, image) in [(s.prev, LEFT), (s.next, RIGHT)] {
        let o = if hover(r) { 1.0 } else { 0.75 };
        let c = [(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0];
        for dx in [0.0, 0.5] {
            let icon = [
                c[0] - m.s(7.0) + dx,
                c[1] - m.s(13.0),
                c[0] + m.s(7.0) + dx,
                c[1] + m.s(13.0),
            ];
            canvas.art_tinted(white(image), icon, fade(CREAM, e * o));
        }
    }
    if !s.modes.is_empty() {
        let first = s.modes[0].1;
        let last = s.modes[s.modes.len() - 1].1;
        let pad = m.s(8.0);
        let list = [first[0] - pad, first[1] - pad, last[2] + pad, last[3] + pad];
        nine(canvas, CHROME, STRIP, 14, list, m.s(12.0), e);
        for (mode, r) in &s.modes {
            let on = settings.mode_active(*mode);
            if on || hover(*r) {
                let src = if on { PILL_ON } else { PILL };
                nine(canvas, CHROME, src, 16, *r, m.s(10.0), e);
            }
            let ink = if on { INK } else { CREAM };
            let label = mode.title().to_uppercase();
            let mid = (r[1] + r[3]) / 2.0;
            spaced(
                canvas,
                &label,
                r[0] + m.s(14.0),
                (mid - small / 2.0).round(),
                small,
                Weight::Mono,
                fade(ink, e),
                m.s(1.5),
            );
        }
    }
    // The top bar last, over everything.
    nine(canvas, CHROME, BAR, 14, s.bar, m.s(14.0), e);
    canvas.art(chrome(WORDMARK), s.logo, e);
    let b = s.bar;
    let bar_mid = (b[1] + b[3]) / 2.0;
    let version = m.mono(16.0);
    spaced(
        canvas,
        "/ 1.8.9",
        m.p([VERSION_X, 0.0])[0],
        (bar_mid - version / 2.0).round(),
        version,
        Weight::Mono,
        fade(MUTED, e),
        m.s(1.5),
    );
    let tab = |c: Category| s.tabs.iter().find(|(x, _)| *x == c).map(|(_, r)| *r);
    let label_size = m.mono(18.0);
    if menu.query.is_empty() {
        for (_, r) in &s.tabs {
            let o = if hover(*r) { 1.0 } else { 0.85 };
            nine(canvas, CHROME, PILL, 16, *r, m.s(10.0), e * o);
        }
        // The cream pill slides from the last tab to this one.
        if let Some(to) = tab(menu.category) {
            let from = tab(menu.tab_from).unwrap_or(to);
            let t = ease(menu.tab_t);
            let r: [f32; 4] = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t);
            nine(canvas, CHROME, PILL_ON, 16, r, m.s(10.0), e);
        }
        for (category, r) in &s.tabs {
            let label = TABS
                .iter()
                .find(|(c, _)| c == category)
                .map_or("", |(_, l)| l);
            let on = *category == menu.category && menu.tab_t > 0.5;
            let ink = if on { INK } else { CREAM };
            let track = m.s(1.0);
            let w = spaced_width(canvas, label, label_size, Weight::Mono, track);
            let mid = (r[1] + r[3]) / 2.0;
            spaced(
                canvas,
                label,
                ((r[0] + r[2] - w) / 2.0).round(),
                (mid - label_size / 2.0).round(),
                label_size,
                Weight::Mono,
                fade(ink, e),
                track,
            );
        }
    } else if let (Some(first), Some(last)) = (s.tabs.first(), s.tabs.last()) {
        let r = [first.1[0], first.1[1], last.1[2], first.1[3]];
        nine(canvas, CHROME, PILL_ON, 16, r, m.s(10.0), e);
        let text = format!("SEARCH  {}|", menu.query.to_uppercase());
        let mid = (r[1] + r[3]) / 2.0;
        spaced(
            canvas,
            &text,
            r[0] + m.s(16.0),
            (mid - label_size / 2.0).round(),
            label_size,
            Weight::Mono,
            fade(INK, e),
            m.s(1.0),
        );
    }
    let d = s.divider;
    canvas.rect(d[0], d[1], d[2], d[3], fade(0x99E8_DAB9, e));
    // Icons drawn twice a hair apart, for the mockup's heavier strokes.
    for (r, image) in [(s.search, SEARCH), (s.close, CLOSE)] {
        let o = if hover(r) { 1.0 } else { 0.85 };
        for (dx, dy) in [(0.0, 0.0), (0.6, 0.0), (0.0, 0.6)] {
            let q = [r[0] + dx, r[1] + dy, r[2] + dx, r[3] + dy];
            canvas.art_tinted(white(image), q, fade(CREAM, e * o));
        }
    }
}

/// A poster's three mono lines: its name, its kind, "MODULE".
fn subtitle(entry: Entry) -> [String; 3] {
    let name = short(entry)
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_uppercase();
    let kind = match entry.category() {
        Category::Hud => "DISPLAY",
        Category::Combat => "COMBAT",
        Category::Visual => "VISUAL",
        Category::Music => "AUDIO",
        Category::Performance => "SYSTEM",
        _ => "GAME",
    };
    [name, kind.to_owned(), "MODULE".to_owned()]
}

fn draw_poster(
    canvas: &mut Canvas<'_>,
    p: &Poster,
    settings: &Settings,
    menu: &Menu,
    mouse: (f32, f32),
    m: Mock,
) {
    let front = p.depth.abs() < 0.5;
    let lift = if menu.open && inside(p.bounds, mouse) && !front {
        m.s(8.0)
    } else {
        0.0
    };
    let mut to = p.corners.map(|[x, y]| [x, y - lift]);
    // The front poster flips in edge-on when it arrives, showing its back
    // for the first part of the turn.
    let flip = if front {
        (menu.flip_t / FLIP).min(1.0)
    } else {
        1.0
    };
    if flip < 1.0 {
        let mid = to.iter().map(|c| c[0]).sum::<f32>() / 4.0;
        let squeeze = ease(flip).max(0.04);
        for c in &mut to {
            c[0] = mid + (c[0] - mid) * squeeze;
        }
        if flip < 0.45 {
            canvas.art_corners(card(6), to, p.alpha);
            return;
        }
    }
    let a = p.alpha;
    let (colour, dark) = colour(p.entry);
    canvas.art_corners(card(colour), to, a);
    // Everything else is drawn on the poster's own frame and bent onto it.
    let u = |x: f32| m.s(x);
    let local = [0.0, 0.0, u(POSTER_W), u(POSTER_H)];
    canvas.warp = Some(Warp { from: local, to });
    let i = icon_index(p.entry);
    canvas.art(wear(i % 4), local, a * 0.5);
    canvas.art(wear(4 + i % 8), local, a * 0.45);
    let ink = if dark { INK } else { CREAM };
    // The masthead: BOB CLIENT and a rule.
    canvas.system_text(
        "BOB CLIENT",
        u(46.0),
        u(18.0),
        m.bar(20.0),
        Weight::Heading,
        fade(ink, a),
    );
    canvas.rect(u(180.0), u(36.0), u(300.0), u(37.5), fade(ink, a * 0.8));
    // The name, two lines at most, as big as fits.
    let words = short(p.entry).to_uppercase();
    let width = u(310.0);
    let fits = |text: &[String], size: f32| {
        let stretch = if text.len() > 1 { 1.05 } else { 1.22 };
        text.len() <= 2
            && size * 0.86 * text.len() as f32 * stretch <= u(170.0)
            && text
                .iter()
                .all(|l| canvas.system_width(l, size, Weight::Display) <= width)
    };
    let mut size = u(150.0);
    let mut text = lines(canvas, &words, size, width);
    while !fits(&text, size) && size > u(30.0) {
        size *= 0.92;
        text = lines(canvas, &words, size, width);
    }
    // Printed taller than the face and tilted up a little, as on the
    // mockup: the name's box is bent through the poster's own warp.
    let rows = text.len().min(2) as f32;
    let box_h = size * 0.86 * rows;
    let title_box = [u(20.0), u(44.0), u(20.0) + width, u(44.0) + box_h];
    let stretch = if rows > 1.0 { 1.05 } else { 1.22 };
    let tilt = u(10.0);
    let bent = [
        [title_box[0], title_box[1] + tilt],
        [title_box[2], title_box[1]],
        [title_box[2], title_box[1] + box_h * stretch],
        [title_box[0], title_box[1] + box_h * stretch + tilt],
    ];
    let poster = canvas.warp;
    if let Some(w) = poster {
        canvas.warp = Some(Warp {
            from: title_box,
            to: bent.map(|c| w.map(c)),
        });
    }
    let mut y = title_box[1] - size * 0.08;
    for line in text.iter().take(2) {
        canvas.system_text(line, title_box[0], y, size, Weight::Display, fade(ink, a));
        y += size * 0.86;
    }
    canvas.warp = poster;
    let mut sy = u(222.0);
    for line in subtitle(p.entry) {
        canvas.system_text(
            &line,
            u(24.0),
            sy,
            m.mono(17.0),
            Weight::Mono,
            fade(ink, a * 0.95),
        );
        sy += u(23.5);
    }
    // A dash and the little V of squares, as on the mockup's poster.
    canvas.rect(u(28.0), u(318.0), u(58.0), u(320.5), fade(ink, a));
    for (cx, cy) in [(0.0, 0.0), (2.0, 0.0), (1.0, 1.0)] {
        let (x, y) = (u(28.0 + cx * 13.0), u(334.0 + cy * 13.0));
        canvas.rect(x, y, x + u(12.0), y + u(12.0), fade(ink, a));
    }
    let side = [u(78.0), u(196.0), u(358.0), u(476.0)];
    canvas.art(icon(i), side, a);
    // Switched on: an ink stamp blooms over the icon, with a few scraps.
    if let Some((entry, age)) = menu.stamp
        && entry == p.entry
        && age < 8.0 * FRAME
    {
        let frame = (age / FRAME) as u32;
        let (cx, cy) = ((side[0] + side[2]) / 2.0, (side[1] + side[3]) / 2.0);
        let r = (side[2] - side[0]) * 0.7;
        canvas.art(motion(1, frame), [cx - r, cy - r, cx + r, cy + r], a);
        for k in 0..3u32 {
            let drift = age * u(160.0);
            let (dx, dy) = [(-1.0, -0.6), (0.8, -0.9), (0.2, 1.0)][k as usize];
            let (px, py) = (cx + dx * (r * 0.6 + drift), cy + dy * (r * 0.6 + drift));
            let fade_out = 1.0 - age / (8.0 * FRAME);
            let q = u(14.0);
            canvas.art(
                motion(2, k * 2 + 1),
                [px - q, py - q, px + q, py + q],
                a * fade_out,
            );
        }
    }
    canvas.warp = None;
    // Switched off: the dimmed silhouette over it.
    if p.entry.enabled(settings) == Some(false) {
        canvas.art_corners(card(8), to, a * 0.45);
    }
    // A sheen sweeps once across the poster under the mouse.
    if let Some((index, t)) = menu.hovered.get()
        && index == p.index
        && t < 8.0 * FRAME
    {
        let frame = (t / FRAME) as u32;
        canvas.art_corners(motion(3, frame), to, a * 0.9);
    }
}

fn knob(menu: &Menu, entry: Entry, on: bool) -> f32 {
    let index = super::entries()
        .iter()
        .position(|x| *x == entry)
        .unwrap_or(0);
    let k = menu
        .knobs
        .get(index)
        .copied()
        .filter(|k| !k.is_nan())
        .unwrap_or(f32::from(u8::from(on)));
    if on { spring(k) } else { 1.0 - spring(1.0 - k) }
}

/// The mockup's dark ink outline around a light control.
fn outline(canvas: &mut Canvas<'_>, q: [f32; 4], a: f32, m: Mock) {
    let t = m.s(1.6);
    let ink = fade(0xC03A_2A1A, a);
    let r = m.s(5.0);
    canvas.rect(q[0] + r, q[1], q[2] - r, q[1] + t, ink);
    canvas.rect(q[0] + r, q[3] - t, q[2] - r, q[3], ink);
    canvas.rect(q[0], q[1] + r, q[0] + t, q[3] - r, ink);
    canvas.rect(q[2] - t, q[1] + r, q[2], q[3] - r, ink);
    // The corners, cut on the diagonal.
    for (cx, cy, sx, sy) in [
        (q[0], q[1], 1.0, 1.0),
        (q[2], q[1], -1.0, 1.0),
        (q[0], q[3], 1.0, -1.0),
        (q[2], q[3], -1.0, -1.0),
    ] {
        let steps = 4;
        for i in 0..steps {
            let f = (i as f32 + 0.5) / steps as f32;
            let (dx, dy) = (
                r * (1.0 - (f * std::f32::consts::FRAC_PI_2).sin()),
                r * (1.0 - (f * std::f32::consts::FRAC_PI_2).cos()),
            );
            let (x, y) = (cx + sx * dx, cy + sy * dy);
            canvas.rect(x - t / 2.0, y - t / 2.0, x + t / 2.0, y + t / 2.0, ink);
        }
    }
}

/// A switch at `k` of the way on.
fn switch(canvas: &mut Canvas<'_>, q: [f32; 4], k: f32, a: f32, m: Mock) {
    let edge = (q[3] - q[1]) / 2.0;
    nine(
        canvas,
        CHROME,
        TRACK_OFF,
        18,
        q,
        edge,
        a * (1.0 - k).clamp(0.0, 1.0),
    );
    nine(canvas, CHROME, TRACK_ON, 18, q, edge, a * k.clamp(0.0, 1.0));
    let pad = m.s(3.0);
    let d = (q[3] - q[1]) - 2.0 * pad;
    let kx = q[0] + pad + (q[2] - q[0] - d - 2.0 * pad) * k;
    canvas.art(chrome(KNOB), [kx, q[1] + pad, kx + d, q[1] + pad + d], a);
}

/// A slider across `q` at `f` of the way.
fn slider(canvas: &mut Canvas<'_>, q: [f32; 4], f: f32, a: f32, m: Mock) {
    let cy = (q[1] + q[3]) / 2.0;
    let t = m.s(4.0);
    nine(canvas, CHROME, SLIDE, 3, [q[0], cy - t, q[2], cy + t], t, a);
    let hx = q[0] + (q[2] - q[0]) * f.clamp(0.0, 1.0);
    nine(
        canvas,
        CHROME,
        SLIDE_FILL,
        3,
        [q[0], cy - t, hx, cy + t],
        t,
        a,
    );
    let r = m.s(13.0);
    canvas.art(chrome(HANDLE), [hx - r, cy - r, hx + r, cy + r], a);
}

fn value_box(canvas: &mut Canvas<'_>, q: [f32; 4], text: &str, a: f32, m: Mock) {
    nine(canvas, CHROME, VALUE_BOX, 12, q, m.s(8.0), a);
    outline(canvas, q, a * 0.7, m);
    centred(canvas, text, q, m.bar(20.0), Weight::Body, fade(INK, a));
}

fn segments(
    canvas: &mut Canvas<'_>,
    list: &[(String, [f32; 4])],
    chosen: Option<usize>,
    a: f32,
    m: Mock,
) {
    let last = list.len().saturating_sub(1);
    for (i, (label, q)) in list.iter().enumerate() {
        let piece = if i == 0 {
            0
        } else if i == last {
            2
        } else {
            1
        };
        let on = chosen == Some(i);
        let src = if on {
            SEGMENT_ON[piece]
        } else {
            SEGMENT[piece]
        };
        nine(canvas, CHROME, src, 12, *q, m.s(8.0), a);
        if !on {
            outline(canvas, *q, a * 0.45, m);
        }
        let ink = if on { CREAM } else { INK };
        centred(canvas, label, *q, m.bar(21.0), Weight::Body, fade(ink, a));
    }
}

/// A colour square; the chosen one in the blue frame.
fn swatch(canvas: &mut Canvas<'_>, q: [f32; 4], colour: u32, chosen: bool, a: f32, m: Mock) {
    let inset = m.s(if chosen { 6.0 } else { 3.0 });
    canvas.rect(
        q[0] + inset,
        q[1] + inset,
        q[2] - inset,
        q[3] - inset,
        fade(0xFF00_0000 | colour, a),
    );
    if chosen {
        let t = m.s(3.0);
        let blue = fade(BLUE, a);
        canvas.rect(q[0], q[1], q[2], q[1] + t, blue);
        canvas.rect(q[0], q[3] - t, q[2], q[3], blue);
        canvas.rect(q[0], q[1] + t, q[0] + t, q[3] - t, blue);
        canvas.rect(q[2] - t, q[1] + t, q[2], q[3] - t, blue);
    } else {
        nine(canvas, CHROME, SWATCH, 10, q, m.s(6.0), a * 0.35);
    }
}

fn draw_sheet(
    canvas: &mut Canvas<'_>,
    sheet: &Sheet,
    settings: &Settings,
    menu: &Menu,
    mouse: (f32, f32),
    m: Mock,
) {
    let e = ease(menu.shown);
    // The sheet slides in a little each time the front poster changes.
    let t = ease(menu.panel_t);
    let a = e * t.max(0.2);
    let hover = |r: [f32; 4]| menu.open && inside(r, mouse);
    let r = sheet.rect;
    // The parchment unfolds from the poster's edge (B4), then the real sheet
    // takes over.
    if menu.panel_t < 1.0 {
        let frame = (menu.panel_t * 8.0) as u32;
        let g = (r[2] - r[0]) * 0.09;
        let unfold = [r[0] - g, r[1] - g, r[2] + g, r[3] + g];
        canvas.art(motion(9, frame), unfold, e * (1.0 - t).clamp(0.0, 1.0));
    }
    let shift = canvas.shift;
    canvas.shift[0] += (1.0 - t) * m.s(16.0);
    nine(canvas, CHROME, PARCHMENT, 20, r, m.s(26.0), e * t.max(0.15));
    canvas.art(wear(5), r, a * 0.22);
    canvas.art(wear(12), r, a * 0.35);
    text_mid(
        canvas,
        short(sheet.entry),
        sheet.title,
        m.bar(50.0),
        Weight::Heading,
        fade(INK, a),
    );
    if let Some(q) = sheet.header {
        let on = sheet.entry.enabled(settings).unwrap_or(false);
        let size = m.bar(21.0);
        let w = canvas.system_width("Enabled", size, Weight::Label);
        let at = [q[0] - m.s(12.0) - w, (q[1] + q[3]) / 2.0];
        text_mid(canvas, "Enabled", at, size, Weight::Label, fade(INK, a));
        switch(canvas, q, knob(menu, sheet.entry, on), a, m);
    }
    let [left, right] = [m.p([750.0, 0.0])[0], m.p([RIGHT_X, 0.0])[0]];
    let rule = |canvas: &mut Canvas<'_>, y: f32| {
        nine(
            canvas,
            CHROME,
            DIVIDER,
            0,
            [left, y, right, y + m.s(2.0)],
            0.0,
            a,
        );
    };
    rule(canvas, r[1] + m.s(95.0));
    for (tab, q) in &sheet.tabs {
        let on = *tab == menu.sheet_tab;
        let o = if on || hover(*q) { 1.0 } else { 0.9 };
        nine(
            canvas,
            CHROME,
            if on { TAB_ON } else { TAB },
            14,
            *q,
            m.s(10.0),
            a * o,
        );
        outline(canvas, *q, a * 0.35, m);
        let ink = if on { BLUE } else { INK };
        centred(
            canvas,
            tab.label(),
            *q,
            m.bar(20.0),
            Weight::Label,
            fade(ink, a),
        );
    }
    for &y in &sheet.dividers {
        rule(canvas, y);
    }
    if let Some(l) = &sheet.look {
        let hud = settings.hud(l.kind);
        for (label, at) in ["Text", "Background", "Opacity", "Corners"]
            .iter()
            .zip(l.labels)
        {
            text_mid(canvas, label, at, m.bar(24.0), Weight::Label, fade(INK, a));
        }
        for (i, q) in l.swatches.iter().enumerate() {
            swatch(canvas, *q, TEXT_COLORS[i], usize::from(hud.text) == i, a, m);
        }
        // `+` steps through the extra colours; once one is chosen it shows.
        if hud.text >= 4 {
            let colour = TEXT_COLORS[usize::from(hud.text) % TEXT_COLORS.len()];
            swatch(canvas, l.plus, colour, true, a, m);
        } else {
            nine(canvas, CHROME, VALUE_BOX, 12, l.plus, m.s(8.0), a);
            outline(canvas, l.plus, a, m);
            let c = [(l.plus[0] + l.plus[2]) / 2.0, (l.plus[1] + l.plus[3]) / 2.0];
            let q = m.s(9.0);
            canvas.art_tinted(
                white(PLUS),
                [c[0] - q, c[1] - q, c[0] + q, c[1] + q],
                fade(INK, a),
            );
        }
        let fill = FILL_COLORS[usize::from(hud.fill) % FILL_COLORS.len()];
        swatch(canvas, l.fill, fill, false, a, m);
        let on = if hud.background { "On" } else { "Off" };
        text_mid(canvas, on, l.on, m.bar(18.0), Weight::Label, fade(INK, a));
        switch(
            canvas,
            l.background,
            f32::from(u8::from(hud.background)),
            a,
            m,
        );
        slider(canvas, l.slider, f32::from(hud.opacity) / 100.0, a, m);
        value_box(canvas, l.value, &format!("{}%", hud.opacity), a, m);
        let corners: Vec<(String, [f32; 4])> = ["Pixel", "Soft", "Square"]
            .iter()
            .zip(l.corners)
            .map(|(s, q)| ((*s).to_owned(), q))
            .collect();
        segments(canvas, &corners, Some(usize::from(hud.corners)), a, m);
    }
    if let Some((kind, track, value)) = sheet.size {
        let mid = (track[1] + track[3]) / 2.0;
        text_mid(
            canvas,
            "Size",
            [m.p([LEFT_X, 0.0])[0], mid],
            m.bar(24.0),
            Weight::Label,
            fade(INK, a),
        );
        let scale = settings.hud(kind).scale;
        slider(canvas, track, (scale - 0.5) / 2.5, a, m);
        value_box(
            canvas,
            value,
            &format!("{}%", (scale * 100.0).round()),
            a,
            m,
        );
    }
    for row in &sheet.rows {
        let label = if row.entry == Entry::Lyrics {
            "Style"
        } else {
            // On the Lyrics sheet the group name goes without saying.
            let t = title(row.entry);
            t.strip_prefix("Lyrics ")
                .or_else(|| t.strip_prefix("Lyric "))
                .unwrap_or(t)
        };
        text_mid(
            canvas,
            label,
            row.label,
            row.size,
            Weight::Label,
            fade(INK, a),
        );
        match &row.control {
            Control::Switch(q) => {
                let on = row.entry.enabled(settings).unwrap_or(false);
                switch(canvas, *q, knob(menu, row.entry, on), a, m);
            }
            Control::Segments(list) => {
                let current = row.entry.value(settings);
                let chosen = list.iter().position(|(l, _)| *l == current);
                segments(canvas, list, chosen, a, m);
            }
            Control::Stepper(back, value, forward) => {
                nine(
                    canvas,
                    CHROME,
                    VALUE_BOX,
                    12,
                    [back[0], back[1], forward[2], forward[3]],
                    m.s(8.0),
                    a,
                );
                let size = (row.size * 0.92).round();
                centred(
                    canvas,
                    &row.entry.value(settings),
                    *value,
                    size,
                    Weight::Body,
                    fade(INK, a),
                );
                for (q, image) in [(*back, LEFT), (*forward, RIGHT)] {
                    let c = [(q[0] + q[2]) / 2.0, (q[1] + q[3]) / 2.0];
                    let o = if hover(q) { 1.0 } else { 0.6 };
                    let (hw, hh) = (m.s(4.0), m.s(8.0));
                    canvas.art_tinted(
                        white(image),
                        [c[0] - hw, c[1] - hh, c[0] + hw, c[1] + hh],
                        fade(INK, a * o),
                    );
                }
            }
        }
    }
    if let Some((note, at)) = sheet.note {
        text_mid(
            canvas,
            note,
            at,
            m.bar(18.0),
            Weight::Body,
            fade(0xFF7A_6A55, a),
        );
    }
    if let Some(q) = sheet.edit {
        let o = if hover(q) { 1.0 } else { 0.94 };
        nine(canvas, CHROME, DARK_BUTTON, 14, q, m.s(8.0), a * o);
        let mid = (q[1] + q[3]) / 2.0;
        let x = q[0] + m.s(38.0);
        canvas.art_tinted(
            white(MONITOR),
            [x, mid - m.s(10.0), x + m.s(24.0), mid + m.s(10.0)],
            fade(CREAM, a),
        );
        let at = [q[0] + m.s(82.0), mid];
        text_mid(
            canvas,
            "Position on Screen",
            at,
            m.bar(22.0),
            Weight::Body,
            fade(CREAM, a),
        );
    }
    let q = sheet.reset;
    let o = if hover(q) { 1.0 } else { 0.94 };
    nine(canvas, CHROME, LIGHT_BUTTON, 14, q, m.s(8.0), a * o);
    outline(canvas, q, a, m);
    let mid = (q[1] + q[3]) / 2.0;
    let x = q[0] + m.s(16.0);
    canvas.art_tinted(
        white(RESET),
        [x, mid - m.s(9.0), x + m.s(18.0), mid + m.s(9.0)],
        fade(INK, a),
    );
    text_mid(
        canvas,
        "Reset",
        [q[0] + m.s(48.0), mid],
        m.bar(22.0),
        Weight::Body,
        fade(INK, a),
    );
    canvas.shift = shift;
}

/// Back to the default: a HUD card to its default spot, size and switch;
/// other settings stepped until they read as the default does.
pub(super) fn reset(entry: Entry, settings: &mut Settings) {
    let defaults = Settings::default();
    if let Entry::Hud(kind) = entry {
        *settings.hud_mut(kind) = defaults.hud(kind);
        return;
    }
    let entries: Vec<Entry> = if entry == Entry::Lyrics {
        super::entries()
            .into_iter()
            .filter(|e| e.category() == Category::Music)
            .collect()
    } else {
        vec![entry]
    };
    for e in entries {
        for _ in 0..16 {
            let same = match (e.enabled(settings), e.enabled(&defaults)) {
                (Some(a), Some(b)) => a == b,
                _ => e.value(settings) == e.value(&defaults),
            };
            if same {
                break;
            }
            e.activate(settings);
        }
    }
}

fn step(menu: &mut Menu, count: usize, by: i64) {
    let last = count.saturating_sub(1) as i64;
    let next = (menu.focus as i64 + by).clamp(0, last.max(0)) as usize;
    menu.refocus(next);
}

/// Switch `entry`; switching it on stamps its poster.
fn flip_switch(menu: &mut Menu, entry: Entry, settings: &mut Settings) {
    entry.activate(settings);
    if entry.enabled(settings) == Some(true) {
        menu.stamp = Some((entry, 0.0));
    }
}

/// The wheel and arrow keys move along the shelf.
pub(super) fn browse(menu: &mut Menu, settings: &Settings, by: i64) {
    let count = posters(menu, settings).len();
    step(menu, count, by);
}

pub(super) fn click(
    menu: &mut Menu,
    layout: Layout,
    mouse: (f32, f32),
    settings: &mut Settings,
) -> Click {
    let s = scene(menu, layout, settings);
    // The profile list takes the click first, and closes on any click.
    if menu.profiles {
        menu.profiles = false;
        if let Some((mode, _)) = s.modes.iter().find(|(_, r)| inside(*r, mouse)) {
            settings.apply_mode(*mode);
            return Click::Changed;
        }
        return Click::Back;
    }
    if inside(s.close, mouse) {
        menu.close();
        return Click::Close;
    }
    if inside(s.search, mouse) {
        menu.query.clear();
        return Click::Back;
    }
    if inside(s.logo, mouse) {
        // The classic list, for anyone who wants it.
        settings.menu_preset = crate::settings::MenuPreset::Competitive;
        return Click::Changed;
    }
    if menu.query.is_empty()
        && let Some((category, _)) = s.tabs.iter().find(|(_, r)| inside(*r, mouse))
    {
        if menu.category != *category {
            (menu.tab_from, menu.tab_t) = (menu.category, 0.0);
            menu.category = *category;
            menu.focus = usize::MAX;
            menu.refocus(0);
        }
        return Click::Back;
    }
    if let Some(sheet) = &s.sheet {
        if let Some(q) = sheet.header
            && inside(q, mouse)
        {
            flip_switch(menu, sheet.entry, settings);
            return Click::Changed;
        }
        if let Some((tab, _)) = sheet.tabs.iter().find(|(_, q)| inside(*q, mouse)) {
            menu.sheet_tab = *tab;
            return Click::Back;
        }
        if let Some(l) = &sheet.look {
            let hud = settings.hud_mut(l.kind);
            if let Some(i) = l.swatches.iter().position(|q| inside(*q, mouse)) {
                hud.text = i as u8;
                return Click::Changed;
            }
            if inside(l.plus, mouse) {
                hud.text = if hud.text < 4 {
                    4
                } else {
                    4 + (hud.text - 3) % 4
                };
                return Click::Changed;
            }
            if inside(l.fill, mouse) {
                hud.fill = (hud.fill + 1) % FILL_COLORS.len() as u8;
                return Click::Changed;
            }
            if inside(l.background, mouse) {
                hud.background = !hud.background;
                return Click::Changed;
            }
            let q = l.slider;
            if inside([q[0] - 6.0, q[1], q[2] + 6.0, q[3]], mouse) {
                let f = ((mouse.0 - q[0]) / (q[2] - q[0])).clamp(0.0, 1.0);
                hud.opacity = ((f * 20.0).round() * 5.0) as u8;
                return Click::Changed;
            }
            if let Some(i) = l.corners.iter().position(|q| inside(*q, mouse)) {
                hud.corners = i as u8;
                return Click::Changed;
            }
        }
        for row in &sheet.rows {
            match &row.control {
                Control::Switch(q) if inside(*q, mouse) => {
                    flip_switch(menu, row.entry, settings);
                    return Click::Changed;
                }
                Control::Segments(list) => {
                    if let Some((label, _)) = list.iter().find(|(_, q)| inside(*q, mouse)) {
                        for _ in 0..16 {
                            if row.entry.value(settings) == *label {
                                break;
                            }
                            row.entry.activate(settings);
                        }
                        return Click::Changed;
                    }
                }
                Control::Stepper(back, _, forward) => {
                    if inside(*forward, mouse) {
                        row.entry.activate(settings);
                        return Click::Changed;
                    }
                    if inside(*back, mouse) {
                        let n = choices(row.entry, settings).len();
                        for _ in 0..n.saturating_sub(1) {
                            row.entry.activate(settings);
                        }
                        return Click::Changed;
                    }
                }
                Control::Switch(_) => {}
            }
        }
        if let Some((kind, q, _)) = sheet.size
            && inside([q[0] - 6.0, q[1], q[2] + 6.0, q[3]], mouse)
        {
            let f = ((mouse.0 - q[0]) / (q[2] - q[0])).clamp(0.0, 1.0);
            settings.hud_mut(kind).scale = ((0.5 + f * 2.5) * 10.0).round() / 10.0;
            return Click::Changed;
        }
        if let Some(q) = sheet.edit
            && inside(q, mouse)
        {
            menu.open = false;
            menu.editing = true;
            return Click::EditHud;
        }
        if inside(sheet.reset, mouse) {
            reset(sheet.entry, settings);
            return Click::Changed;
        }
        if inside(sheet.rect, mouse) {
            return Click::Nothing;
        }
    }
    // A poster comes to the front; clicking the front one switches it.
    if let Some(p) = s.posters.iter().rev().find(|p| inside(p.bounds, mouse)) {
        if p.index != menu.focus {
            menu.refocus(p.index);
            return Click::Back;
        }
        if p.entry.enabled(settings).is_some() {
            flip_switch(menu, p.entry, settings);
            return Click::Changed;
        }
        return Click::Nothing;
    }
    if inside(s.prev, mouse) {
        step(menu, s.count, -1);
        return Click::Back;
    }
    if inside(s.next, mouse) {
        step(menu, s.count, 1);
        return Click::Back;
    }
    if inside(s.profile, mouse) {
        menu.profiles = !menu.profiles;
        return Click::Back;
    }
    Click::Nothing
}

#[cfg(test)]
mod tests {
    use super::*;

    fn centre(r: [f32; 4]) -> (f32, f32) {
        ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0)
    }

    fn open(settings: &Settings) -> Menu {
        let mut menu = Menu::default();
        menu.toggle();
        menu.step(1.0, settings);
        menu
    }

    #[test]
    fn the_mockup_fits_the_screen_and_the_posters_stand_in_its_slots() {
        // A 16:9 screen holds the mockup exactly; a taller one centres it.
        let m = Mock::new(1671.0, 941.0);
        assert_eq!(m.r(BAR_M), BAR_M);
        let tall = Mock::new(1671.0, 1141.0);
        assert_eq!(tall.p([0.0, 0.0]), [0.0, 100.0]);
        assert_eq!(slot(0.0), SLOTS[3]);
        let between = slot(0.5);
        assert_eq!(
            between[0],
            [
                (SLOTS[3][0][0] + SLOTS[4][0][0]) / 2.0,
                (SLOTS[3][0][1] + SLOTS[4][0][1]) / 2.0
            ]
        );
        let layout = Layout::new((1671, 941), 1.0, 1);
        let settings = Settings::default();
        let mut menu = open(&settings);
        for _ in 0..8 {
            menu.step(1.0, &settings);
        }
        let s = scene(&menu, layout, &settings);
        assert_eq!(s.tabs.len(), 3);
        assert_eq!(s.tabs[2].0, Category::Gameplay);
        // The front poster is the one in the mockup's middle slot.
        let front = s.posters.last().expect("posters");
        assert_eq!(front.corners, SLOTS[3]);
    }

    #[test]
    fn the_shelf_fans_out_from_the_front_poster_and_clicks_agree() {
        let layout = Layout::new((1920, 1200), 1.0, 4);
        let mut settings = Settings::default();
        let mut menu = open(&settings);
        menu.category = Category::Hud;
        menu.step(1.0, &settings);
        let s = scene(&menu, layout, &settings);
        // Every poster on screen; the front one last, the farthest first.
        let front = s.posters.last().expect("posters");
        assert_eq!((front.index, front.depth), (0, 0.0));
        assert!(
            s.posters
                .windows(2)
                .all(|w| w[0].depth.abs() >= w[1].depth.abs())
        );
        let sheet = s.sheet.as_ref().expect("a sheet beside the front poster");
        assert_eq!(sheet.entry, posters(&menu, &settings)[0]);
        assert_eq!(sheet.tabs.len(), 3, "Layout, Appearance, Behavior");
        assert!(sheet.look.is_some() && sheet.edit.is_some());
        // The switch by "Enabled" flips the mod; Reset puts it back.
        let q = sheet.header.expect("a switch");
        let before = sheet.entry.enabled(&settings);
        assert_eq!(
            click(&mut menu, layout, centre(q), &mut settings),
            Click::Changed
        );
        assert_ne!(sheet.entry.enabled(&settings), before);
        let reset_at = centre(sheet.reset);
        assert_eq!(
            click(&mut menu, layout, reset_at, &mut settings),
            Click::Changed
        );
        assert_eq!(sheet.entry.enabled(&settings), before);
        // A poster out from behind the sheet comes to the front.
        let s = scene(&menu, layout, &settings);
        let side = s
            .posters
            .iter()
            .find(|p| p.index == 2)
            .expect("third poster");
        let r = side.bounds;
        let peek = (r[2] - 4.0, (r[1] + r[3]) / 2.0);
        assert_eq!(click(&mut menu, layout, peek, &mut settings), Click::Back);
        assert_eq!(menu.focus, 2);
    }

    #[test]
    fn the_appearance_tab_sets_the_cards_look_and_the_other_tabs_switch() {
        let layout = Layout::new((1671, 941), 1.0, 1);
        let mut settings = Settings::default();
        let mut menu = open(&settings);
        menu.category = Category::Hud;
        let kind = HudKind::Keystrokes;
        let index = posters(&menu, &settings)
            .iter()
            .position(|e| *e == Entry::Hud(kind))
            .expect("Keystrokes");
        menu.refocus(index);
        menu.step(1.0, &settings);
        let s = scene(&menu, layout, &settings);
        let sheet = s.sheet.expect("a sheet");
        let l = sheet.look.as_ref().expect("Appearance first");
        let mut press = |at: (f32, f32), settings: &mut Settings| {
            assert_eq!(click(&mut menu, layout, at, settings), Click::Changed);
        };
        press(centre(l.swatches[2]), &mut settings);
        assert_eq!(settings.hud(kind).text, 2);
        press(centre(l.plus), &mut settings);
        press(centre(l.plus), &mut settings);
        assert_eq!(settings.hud(kind).text, 5);
        press(centre(l.fill), &mut settings);
        assert_eq!(settings.hud(kind).fill, 1);
        press(centre(l.background), &mut settings);
        assert!(!settings.hud(kind).background);
        let q = l.slider;
        press(
            (q[0] + (q[2] - q[0]) * 0.4, (q[1] + q[3]) / 2.0),
            &mut settings,
        );
        assert_eq!(settings.hud(kind).opacity, 40);
        press(centre(l.corners[2]), &mut settings);
        assert_eq!(settings.hud(kind).corners, 2);
        // Layout holds the size; Behavior holds Armor's durability.
        let layout_tab = sheet.tabs[0].1;
        assert_eq!(
            click(&mut menu, layout, centre(layout_tab), &mut settings),
            Click::Back
        );
        let s = scene(&menu, layout, &settings);
        assert!(
            s.sheet
                .as_ref()
                .is_some_and(|sh| sh.size.is_some() && sh.look.is_none())
        );
        menu.sheet_tab = SheetTab::Behavior;
        let armor = posters(&menu, &settings)
            .iter()
            .position(|e| *e == Entry::Hud(HudKind::Armor))
            .expect("Armor");
        menu.refocus(armor);
        let s = scene(&menu, layout, &settings);
        let rows = &s.sheet.expect("sheet").rows;
        assert_eq!(rows.first().map(|r| r.entry), Some(Entry::ArmorDurability));
        // Reset brings the look back.
        reset(Entry::Hud(kind), &mut settings);
        assert_eq!(settings.hud(kind), Settings::default().hud(kind));
    }

    #[test]
    fn switching_on_stamps_the_poster_and_the_profile_list_applies_a_mode() {
        let layout = Layout::new((1920, 1200), 1.0, 4);
        let mut settings = Settings::default();
        let mut menu = open(&settings);
        menu.category = Category::Gameplay;
        let s = scene(&menu, layout, &settings);
        let sheet = s.sheet.expect("a sheet");
        let q = sheet.header.expect("a switch");
        let was = sheet.entry.enabled(&settings);
        click(&mut menu, layout, centre(q), &mut settings);
        let stamped = menu.stamp.map(|(e, _)| e);
        assert_eq!(
            stamped.is_some(),
            was == Some(false),
            "only switching on stamps"
        );
        // The page streak and flip start over on a new front poster.
        menu.step(1.0, &settings);
        browse(&mut menu, &settings, 1);
        assert_eq!((menu.focus, menu.flip_t, menu.panel_t), (1, 0.0, 0.0));
        // The profile opens a list; a row applies its mode and closes it.
        let s = scene(&menu, layout, &settings);
        assert_eq!(
            click(&mut menu, layout, centre(s.profile), &mut settings),
            Click::Back
        );
        let s = scene(&menu, layout, &settings);
        assert_eq!(s.modes.len(), GameMode::ALL.len());
        let (mode, row) = s.modes[2];
        assert_eq!(
            click(&mut menu, layout, centre(row), &mut settings),
            Click::Changed
        );
        assert!(settings.mode_active(mode) && !menu.profiles);
    }

    #[test]
    fn the_lyrics_poster_carries_every_lyric_setting_and_tabs_slide() {
        let layout = Layout::new((1440, 900), 1.0, 3);
        let mut settings = Settings::default();
        let mut menu = open(&settings);
        let s = scene(&menu, layout, &settings);
        let gameplay = s
            .tabs
            .iter()
            .find(|(c, _)| *c == Category::Gameplay)
            .map(|(_, r)| *r);
        let at = centre(gameplay.expect("a Gameplay tab"));
        assert_eq!(click(&mut menu, layout, at, &mut settings), Click::Back);
        assert_eq!(
            (menu.category, menu.tab_from, menu.tab_t),
            (Category::Gameplay, Category::All, 0.0)
        );
        let list = posters(&menu, &settings);
        assert!(list.iter().all(|e| e.category() != Category::Hud));
        let lyrics = list
            .iter()
            .position(|e| *e == Entry::Lyrics)
            .expect("the Lyrics poster");
        menu.refocus(lyrics);
        let s = scene(&menu, layout, &settings);
        let sheet = s.sheet.expect("its sheet");
        assert_eq!(sheet.rows.len(), 12);
        // Its style steps forward from Off.
        let Control::Stepper(_, _, forward) = sheet.rows[0].control else {
            panic!("a stepper for the style");
        };
        assert_eq!(
            click(&mut menu, layout, centre(forward), &mut settings),
            Click::Changed
        );
        assert_eq!(settings.lyrics.style, 1);
        assert_eq!(
            choices(Entry::Lyrics, &settings).len(),
            crate::lyrics::STYLES.len()
        );
        // The wordmark hands over to the classic list.
        assert_eq!(
            click(&mut menu, layout, centre(s.logo), &mut settings),
            Click::Changed
        );
        assert_eq!(
            settings.menu_preset,
            crate::settings::MenuPreset::Competitive
        );
    }
}
