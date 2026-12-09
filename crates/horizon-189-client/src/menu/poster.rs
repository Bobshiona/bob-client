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
/// lip and the control icons in white, 6 poster wear, 7 the parchment, 8
/// the sheet's and bar's controls.
const CHROME: u32 = 2;
const TRAY: u32 = 4;
const LIP: u32 = 5;
const SHEET: u32 = 7;
const CONTROLS: u32 = 8;

pub(crate) mod controls;
use controls::*;

/// The segmented control's pieces: left, middle, right.
const SEGMENTS_OFF: [[u32; 4]; 3] = [SEGMENT_LEFT_OFF, SEGMENT_MIDDLE_OFF, SEGMENT_RIGHT_OFF];
const SEGMENTS_ON: [[u32; 4]; 3] = [SEGMENT_LEFT_ON, SEGMENT_MIDDLE_ON, SEGMENT_RIGHT_ON];

fn controls(rect: [u32; 4]) -> Image {
    Image::Poster(CONTROLS, rect)
}

/// Texel rectangles in the chrome layer (see `pack_poster_ui.py`).
const WORDMARK: [u32; 4] = [208, 896, 260, 40];
const STRIP: [u32; 4] = [22, 313, 212, 46];
const SEARCH: [u32; 4] = [480, 896, 30, 30];
const CLOSE: [u32; 4] = [528, 896, 24, 24];
const MONITOR: [u32; 4] = [455, 827, 12, 10];
const RESET: [u32; 4] = [476, 827, 9, 10];
const CHEVRON: [u32; 4] = [494, 830, 10, 6];
const LEFT: [u32; 4] = [514, 827, 5, 10];
const RIGHT: [u32; 4] = [533, 828, 6, 9];
const PLUS: [u32; 4] = [551, 827, 10, 10];

/// The mockup's pieces, in its pixels.
const BAR_M: [f32; 4] = [313.0, 73.0, 1355.0, 143.0];
const WORDMARK_M: [f32; 4] = [337.0, 91.0, 561.0, 125.0];
const VERSION_X: f32 = 575.0;
const TABS_M: [[f32; 4]; 3] = [
    [701.0, 90.0, 789.0, 126.0],
    [816.0, 90.0, 904.0, 126.0],
    [930.0, 90.0, 1123.0, 126.0],
];
const DIVIDER_M: [f32; 4] = [1280.0, 92.0, 1281.0, 124.0];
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
/// How far the front poster still is from its slot, in pixels: the sheet
/// is carried by that poster, so while the posters slide on their spring the
/// poster and its sheet move as one piece.
fn front_offset(menu: &Menu, m: Mock) -> [f32; 2] {
    let centre = |d: f32| {
        let corners = slot(d);
        let mean = |a: usize| corners.iter().map(|c| c[a]).sum::<f32>() / 4.0;
        m.p([mean(0), mean(1)])
    };
    let (now, settled) = (centre(menu.focus as f32 - menu.focus_f), centre(0.0));
    [now[0] - settled[0], now[1] - settled[1]]
}

fn chrome(rect: [u32; 4]) -> Image {
    Image::Poster(CHROME, rect)
}

mod finished;
use finished::finished;

/// Sheet 8's control icons in white, to tint (only the icon row, y 827+).
fn white(r: [u32; 4]) -> Image {
    if r[1] == 896 {
        return chrome(r);
    }
    Image::Poster(LIP, [r[0] * 2 - 768, r[1] * 2 - 1280, r[2] * 2, r[3] * 2])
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
    Sky,
}

impl SheetTab {
    const ALL: [SheetTab; 3] = [SheetTab::Layout, SheetTab::Appearance, SheetTab::Behavior];

    const LYRICS: [SheetTab; 4] = [Self::Layout, Self::Appearance, Self::Behavior, Self::Sky];

    fn for_entry(self, entry: Entry) -> Self {
        if self == Self::Sky && entry != Entry::Lyrics {
            Self::Appearance
        } else {
            self
        }
    }

    pub(super) fn capture_tab() -> Option<Self> {
        match std::env::var("BOB_SMOKE_SLEEVE_TAB").ok()?.as_str() {
            "Layout" => Some(Self::Layout),
            "Appearance" => Some(Self::Appearance),
            "Behavior" => Some(Self::Behavior),
            "Sky" => Some(Self::Sky),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            SheetTab::Layout => "Layout",
            SheetTab::Appearance => "Appearance",
            SheetTab::Behavior => "Behavior",
            SheetTab::Sky => "Sky",
        }
    }
}

/// The posters in the tray: every mod but lyric settings (they live on the
/// Lyrics poster's sheet) and the game modes (the profile picker).
pub(super) fn posters(menu: &Menu, settings: &Settings) -> Vec<Entry> {
    // The reference's HUD crate includes Sprint, Crosshair and Zoom. Global
    // appearance preferences remain reachable in Gameplay and All.
    let hud = |e: Entry| match e {
        Entry::ToggleSprint | Entry::Crosshair | Entry::Zoom => true,
        Entry::ArmorDurability | Entry::HudTheme | Entry::ScoreboardNumbers => false,
        _ => e.category() == Category::Hud,
    };
    let category = if matches!(menu.category, Category::Hud | Category::Gameplay) {
        Category::All
    } else {
        menu.category
    };
    let mut list: Vec<_> = shown_with(category, &menu.query, settings, false)
        .into_iter()
        .filter(|e| !e.lyric_child() && !matches!(e, Entry::Mode(_) | Entry::Cosmetic(_)))
        .map(|e| {
            if e == Entry::SprintReview {
                Entry::ToggleSprint
            } else {
                e.mod_host().unwrap_or(e)
            }
        })
        .filter(|&e| match menu.category {
            Category::Hud => hud(e),
            Category::Gameplay => !hud(e),
            _ => true,
        })
        .fold(Vec::new(), |mut list, entry| {
            if !list.contains(&entry) {
                list.push(entry);
            }
            list
        });
    if menu.query.is_empty() && settings.favorite_mods.is_empty() {
        let first = [
            Entry::Hud(HudKind::Cps),
            Entry::ToggleSprint,
            Entry::Hud(HudKind::Keystrokes),
            Entry::Hud(HudKind::Armor),
            Entry::Hud(HudKind::Potions),
            Entry::Crosshair,
            Entry::Zoom,
        ];
        list.sort_by_key(|e| first.iter().position(|p| p == e).unwrap_or(first.len()));
    }
    list
}

/// More settings a mod's sheet carries.
fn related(entry: Entry) -> Vec<Entry> {
    let mut list = match entry {
        Entry::Hud(HudKind::Armor) => vec![Entry::ArmorDurability],
        Entry::Hud(HudKind::Bridge) | Entry::BridgeTrainer => vec![Entry::BridgePace],
        Entry::Zoom => vec![Entry::SmoothZoom],
        Entry::ToggleSprint => vec![Entry::SprintReview],
        _ => Vec::new(),
    };
    list.extend(crate::mods::beside(entry.id()).map(Entry::Mod));
    list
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
    /// Armor's icon style: the label's spot and Poster / Items.
    pub style: Option<(HudKind, [f32; 2], [[f32; 4]; 2])>,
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
    let (width, height) = layout.precise_size();
    let m = Mock::new(width, height);
    let e = ease(menu.shown);
    // A single short, unbroken lift for the entire catalogue.
    let rise = (1.0 - e) * m.s(12.0);
    let drop = rise;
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
            let fits = !compact
                && !matches!(entry, Entry::LyricsExtra(13..=19))
                && options.len() <= 3
                && options.iter().all(|o| o.chars().count() <= 9);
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
    let tab = tab.for_entry(entry);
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
    let mut style = None;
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
                SheetTab::Appearance | SheetTab::Sky => {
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
                    if kind == HudKind::Armor {
                        let y = 393.0 + more.len() as f32 * 64.0;
                        let segment = |i: f32| {
                            let x = RIGHT_X - 318.0 + i * 159.0;
                            at([x, y - 17.0, x + 157.0, y + 17.0])
                        };
                        style = Some((kind, pt(LEFT_X, y), [segment(0.0), segment(1.0)]));
                    }
                    if more.is_empty() {
                        note = Some(("Nothing more to set for this one.", pt(LEFT_X, 393.0)));
                    } else {
                        (rows, dividers) = rows_at(more, 393.0, 64.0);
                    }
                }
            }
        }
        // Lyrics alone adds a Sky tab in the same fixed-width art envelope.
        Entry::Lyrics => {
            let width = (SUBTABS_M[2][2] - SUBTABS_M[0][0] - 12.0) / 4.0;
            tabs = SheetTab::LYRICS
                .iter()
                .enumerate()
                .map(|(i, &t)| {
                    let x = SUBTABS_M[0][0] + i as f32 * (width + 4.0);
                    (t, at([x, 299.0, x + width, 339.0]))
                })
                .collect();
            let extras: &[u8] = match tab {
                SheetTab::Layout => &[3, 4, 5, 6],
                SheetTab::Appearance => &[1, 2, 7, 8, 9],
                SheetTab::Behavior => &[0, 10, 11, 12],
                SheetTab::Sky => &[13, 14, 15, 16, 17, 18, 19],
            };
            let mut music: Vec<Entry> = extras.iter().map(|&i| Entry::LyricsExtra(i)).collect();
            music.extend(match tab {
                SheetTab::Sky => Vec::new(),
                SheetTab::Layout => vec![Entry::Lyrics, Entry::LyricsSize],
                SheetTab::Appearance => vec![Entry::LyricsColor, Entry::LyricsOpacity],
                SheetTab::Behavior => vec![
                    Entry::LyricsSync,
                    Entry::LyricsKaraoke,
                    Entry::LyricsFights,
                    Entry::LyricsNext,
                ],
            });
            if tab == SheetTab::Sky {
                (rows, dividers) = rows_at(music, 379.0, 38.0);
            } else {
                let half = (RIGHT_X - LEFT_X - 24.0) / 2.0;
                for (i, e) in music.into_iter().enumerate() {
                    let left = LEFT_X + (i % 2) as f32 * (half + 24.0);
                    let y = 393.0 + (i / 2) as f32 * 66.0;
                    rows.push(row(e, [left, left + half, y], true, settings, &at, &pt, m));
                }
            }
        }
        // A group poster: its mods, one row each.
        Entry::ModGroup(g) => {
            let mods: Vec<Entry> = crate::mods::in_group(g).map(Entry::Mod).collect();
            let step = if mods.len() > 7 { 34.0 } else { 44.0 };
            (rows, dividers) = rows_at(mods, 336.0, step);
        }
        // Cosmetics: every slot's choice on one sheet.
        Entry::Cosmetics => {
            let slots = (0..crate::cosmetics::OPTIONS.len() as u8)
                .map(Entry::Cosmetic)
                .collect();
            (rows, dividers) = rows_at(slots, 336.0, 44.0);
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
        title: pt(765.0, 242.0),
        header,
        tabs,
        rows,
        look,
        size,
        dividers,
        note,
        style,
        edit: matches!(entry, Entry::Hud(_) | Entry::Lyrics).then(|| at(EDIT_M)),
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
    let page = format!("{:02} / {:02}", (menu.focus + 1).min(s.count), s.count);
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
                let src = if on { TOPBAR_PILL_ON } else { TOPBAR_PILL_OFF };
                nine(canvas, CONTROLS, src, 16, *r, m.s(10.0), e);
            }
            let ink = if on { BLUE } else { INK };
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
    canvas.art(Image::Refined(crate::art::refinements::HEADER), s.bar, e);
    canvas.art(chrome(WORDMARK), s.logo, e);
    let b = s.bar;
    let bar_mid = (b[1] + b[3]) / 2.0;
    let version = m.mono(12.0);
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
        // A printed registration strip slides beneath the selected catalogue
        // index. The generated cream stock stays continuous, without app pills.
        if let Some(to) = tab(menu.category) {
            let from = tab(menu.tab_from).unwrap_or(to);
            let t = ease(menu.tab_t);
            let r: [f32; 4] = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t);
            canvas.art(
                Image::Stock(crate::art::generated::KEYS[15]),
                [
                    r[0] + m.s(10.0),
                    r[3] - m.s(3.0),
                    r[2] - m.s(10.0),
                    r[3] + m.s(1.0),
                ],
                e,
            );
        }
        for (category, r) in &s.tabs {
            let label = TABS
                .iter()
                .find(|(c, _)| c == category)
                .map_or("", |(_, l)| l);
            let on = *category == menu.category && menu.tab_t > 0.5;
            let ink = if on { BLUE } else { INK };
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
    // The front poster slides in with its sheet; no separate flip.
    let to = p.corners.map(|[x, y]| [x, y - lift]);
    let a = p.alpha;
    // The owner's finished poster for this mod, once its page is built.
    if let Some(art) = finished(p.entry)
        && let Some((layer, cell)) = canvas.poster(key(p.entry), art, front)
    {
        canvas.layer_corners(layer, cell, to, a);
        let local = [0.0, 0.0, m.s(POSTER_W), m.s(POSTER_H)];
        let warp = Warp { from: local, to };
        let c = warp.map([m.s(POSTER_W * 0.6), m.s(POSTER_H * 0.65)]);
        let r = (to[1][0] - to[0][0]).abs() * 0.45;
        stamp(canvas, menu, p.entry, c, r, a);
        marks(canvas, p, to, settings, menu, a);
    }
    // The source PNG may still be decoding. Never flash a template poster.
}

/// Switched on: an ink stamp blooms at `c`, `r` across, with a few scraps.
fn stamp(canvas: &mut Canvas<'_>, menu: &Menu, entry: Entry, c: [f32; 2], r: f32, a: f32) {
    let Some((stamped, age)) = menu.stamp else {
        return;
    };
    if stamped != entry || age >= 8.0 * FRAME {
        return;
    }
    let frame = (age / FRAME) as u32;
    let [cx, cy] = c;
    canvas.art(motion(1, frame), [cx - r, cy - r, cx + r, cy + r], a);
    for k in 0..3u32 {
        let drift = age * r * 1.5;
        let (dx, dy) = [(-1.0, -0.6), (0.8, -0.9), (0.2, 1.0)][k as usize];
        let (px, py) = (cx + dx * (r * 0.6 + drift), cy + dy * (r * 0.6 + drift));
        let fade_out = 1.0 - age / (8.0 * FRAME);
        let q = r * 0.12;
        canvas.art(
            motion(2, k * 2 + 1),
            [px - q, py - q, px + q, py + q],
            a * fade_out,
        );
    }
}

/// A sheen once across a poster under the mouse. Switch state lives in the
/// sleeve; it must not recolour the owner's finished printed artwork.
fn marks(
    canvas: &mut Canvas<'_>,
    p: &Poster,
    to: [[f32; 2]; 4],
    _settings: &Settings,
    menu: &Menu,
    a: f32,
) {
    if let Some((index, t)) = menu.hovered.get()
        && index == p.index
        && t < 8.0 * FRAME
    {
        let frame = (t / FRAME) as u32;
        canvas.art_corners(motion(3, frame), to, a * 0.9);
    }
}

/// A poster's key in the poster pages.
fn key(entry: Entry) -> u64 {
    entry.id().bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    })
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

/// A switch at `k` of the way on.
fn switch(canvas: &mut Canvas<'_>, q: [f32; 4], k: f32, a: f32, m: Mock) {
    let edge = (q[3] - q[1]) / 2.0;
    nine(
        canvas,
        CONTROLS,
        TOGGLE_OFF,
        26,
        q,
        edge,
        a * (1.0 - k).clamp(0.0, 1.0),
    );
    nine(
        canvas,
        CONTROLS,
        TOGGLE_ON,
        26,
        q,
        edge,
        a * k.clamp(0.0, 1.0),
    );
    let pad = m.s(3.0);
    let d = (q[3] - q[1]) - 2.0 * pad;
    let kx = q[0] + pad + (q[2] - q[0] - d - 2.0 * pad) * k;
    canvas.art(
        controls(TOGGLE_KNOB),
        [kx, q[1] + pad, kx + d, q[1] + pad + d],
        a,
    );
}

/// A slider across `q` at `f` of the way.
fn slider(canvas: &mut Canvas<'_>, q: [f32; 4], f: f32, a: f32, m: Mock) {
    let cy = (q[1] + q[3]) / 2.0;
    let t = m.s(4.0);
    nine(
        canvas,
        CONTROLS,
        SLIDER_TRACK,
        8,
        [q[0], cy - t, q[2], cy + t],
        t,
        a,
    );
    let hx = q[0] + (q[2] - q[0]) * f.clamp(0.0, 1.0);
    nine(
        canvas,
        CONTROLS,
        SLIDER_FILL,
        8,
        [q[0], cy - t, hx, cy + t],
        t,
        a,
    );
    let r = m.s(13.0);
    canvas.art(controls(SLIDER_KNOB), [hx - r, cy - r, hx + r, cy + r], a);
}

fn value_box(canvas: &mut Canvas<'_>, q: [f32; 4], text: &str, a: f32, m: Mock) {
    nine(canvas, CONTROLS, VALUE_BOX, 12, q, m.s(8.0), a);
    let mut size = m.bar(20.0);
    while size > m.bar(12.0)
        && canvas.system_width(text, size, Weight::Body) > q[2] - q[0] - m.s(20.0)
    {
        size *= 0.92;
    }
    centred(canvas, text, q, size, Weight::Body, fade(INK, a));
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
            SEGMENTS_ON[piece]
        } else {
            SEGMENTS_OFF[piece]
        };
        nine(canvas, CONTROLS, src, 12, *q, m.s(8.0), a);
        let ink = if on { CREAM } else { INK };
        centred(canvas, label, *q, m.bar(21.0), Weight::Body, fade(ink, a));
    }
}

/// A colour square; the chosen one in the owner's thick blue frame.
fn swatch(canvas: &mut Canvas<'_>, q: [f32; 4], colour: u32, chosen: bool, a: f32, m: Mock) {
    let inset = m.s(if chosen { 5.0 } else { 1.0 });
    let fill = [q[0] + inset, q[1] + inset, q[2] - inset, q[3] - inset];
    if colour == TEXT_COLORS[1] || colour == FILL_COLORS[0] {
        // The owner's swatch is the black one, shading and all.
        canvas.art(controls(SWATCH_NORMAL), fill, a);
    } else {
        crate::hud_mods::rounded(canvas, fill, m.s(6.0), fade(0xFF00_0000 | colour, a));
    }
    if chosen {
        let g = m.s(1.0);
        canvas.art(
            controls(SWATCH_SELECTED_FRAME),
            [q[0] - g, q[1] - g, q[2] + g, q[3] + g],
            a,
        );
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
    // The sheet is fixed to the front poster: it is drawn wherever that
    // poster is on its way to the front, fully opaque, so the two move as
    // one piece on the same spring (no fade, unfold or catch-up).
    let a = e;
    let hover = |r: [f32; 4]| menu.open && inside(r, mouse);
    let r = sheet.rect;
    let shift = canvas.shift;
    let [dx, dy] = front_offset(menu, m);
    canvas.shift[0] += dx;
    canvas.shift[1] += dy;
    // The owner's parchment, twice the mockup's sheet in size.
    canvas.art(Image::Poster(SHEET, [0, 0, 1024, 995]), r, e);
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
            CONTROLS,
            DOTTED_DIVIDER,
            0,
            [left, y, right, y + m.s(2.0)],
            0.0,
            a,
        );
    };
    rule(canvas, r[1] + m.s(95.0));
    for (tab, q) in &sheet.tabs {
        let on = *tab == menu.sheet_tab.for_entry(sheet.entry);
        let o = if on || hover(*q) { 1.0 } else { 0.9 };
        nine(
            canvas,
            CONTROLS,
            if on { SUBTAB_SELECTED } else { SUBTAB_NORMAL },
            16,
            *q,
            m.s(10.0),
            a * o,
        );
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
            nine(canvas, CONTROLS, PLUS_BOX, 12, l.plus, m.s(8.0), a);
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
        } else if row.entry == Entry::SprintReview {
            row.entry.localized_title(canvas.res)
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
                    CONTROLS,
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
    if let Some((kind, at, pieces)) = sheet.style {
        text_mid(
            canvas,
            "Icons",
            at,
            m.bar(24.0),
            Weight::Label,
            fade(INK, a),
        );
        let list: Vec<(String, [f32; 4])> = ["Poster", "Items"]
            .iter()
            .zip(pieces)
            .map(|(s, q)| ((*s).to_owned(), q))
            .collect();
        let chosen = usize::from(settings.hud(kind).style.min(1));
        segments(canvas, &list, Some(chosen), a, m);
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
        nine(canvas, CONTROLS, POSITION_BUTTON, 16, q, m.s(8.0), a * o);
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
    nine(canvas, CONTROLS, RESET_BUTTON, 16, q, m.s(8.0), a * o);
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
    if entry == Entry::Lyrics {
        settings.lyrics = defaults.lyrics;
        return;
    }
    if let Entry::Hud(kind) = entry {
        *settings.hud_mut(kind) = defaults.hud(kind);
        return;
    }
    if entry == Entry::ToggleSprint {
        settings.toggles.sprint_review = defaults.toggles.sprint_review;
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
        if let Some((kind, _, pieces)) = sheet.style
            && let Some(i) = pieces.iter().position(|q| inside(*q, mouse))
        {
            settings.hud_mut(kind).style = i as u8;
            return Click::Changed;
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
        // The Cosmetics poster opens the locker.
        if p.entry == Entry::Cosmetics {
            menu.locker = Some(crate::locker::Locker::new(0));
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
    fn review_lives_on_sprint_sleeve_and_search_returns_parent_once() {
        let mut settings = Settings::default();
        assert!(related(Entry::ToggleSprint).contains(&Entry::SprintReview));
        assert!(!settings.toggles.sprint_review);
        Entry::SprintReview.activate(&mut settings);
        assert!(settings.toggles.sprint_review);
        let menu = open(&settings);
        assert!(knob(&menu, Entry::SprintReview, true) > 0.99);
        reset(Entry::ToggleSprint, &mut settings);
        assert!(!settings.toggles.sprint_review);
        let mut menu = Menu {
            query: "W-tap".into(),
            ..Menu::default()
        };
        assert_eq!(posters(&menu, &settings), vec![Entry::ToggleSprint]);
        menu.query.clear();
        assert_eq!(
            posters(&menu, &settings)
                .iter()
                .filter(|&&e| e == Entry::ToggleSprint)
                .count(),
            1
        );
    }

    #[test]
    fn every_mod_has_its_original_poster_and_reference_neighbours() {
        let settings = Settings::default();
        let mut menu = Menu::default();
        let all = posters(&menu, &settings);
        assert_eq!(all.len(), 54);
        assert!(all.iter().all(|e| finished(*e).is_some()));
        let ids: std::collections::HashSet<_> = all.iter().map(|e| e.id()).collect();
        assert_eq!(ids.len(), 54);
        menu.category = Category::Hud;
        let hud = posters(&menu, &settings);
        assert_eq!(hud.len(), 29);
        assert_eq!(
            &hud[1..7],
            &[
                Entry::ToggleSprint,
                Entry::Hud(HudKind::Keystrokes),
                Entry::Hud(HudKind::Armor),
                Entry::Hud(HudKind::Potions),
                Entry::Crosshair,
                Entry::Zoom
            ]
        );
    }

    #[test]
    fn vanilla_settings_never_return_through_tabs_search_or_old_favorites() {
        let mut settings = Settings::default();
        let removed = [
            Entry::Brightness,
            Entry::Mipmaps,
            Entry::Clouds,
            Entry::Particles,
            Entry::FpsLimit,
            Entry::MaxFps,
        ];
        settings.favorite_mods = removed.iter().map(|e| e.id().to_owned()).collect();
        let mut menu = Menu::default();
        let all = posters(&menu, &settings);
        assert_eq!(all.len(), 54);
        menu.category = Category::Hud;
        let hud = posters(&menu, &settings);
        menu.category = Category::Gameplay;
        let gameplay = posters(&menu, &settings);
        assert_eq!((hud.len(), gameplay.len()), (29, 25));
        assert!(hud.iter().all(|e| !gameplay.contains(e)));
        assert!(all.iter().all(|e| hud.contains(e) || gameplay.contains(e)));
        for kept in [
            Entry::RawInput,
            Entry::KeepChunks,
            Entry::DynamicFov,
            Entry::Fullbright,
            Entry::ScoreboardNumbers,
        ] {
            assert!(gameplay.contains(&kept));
        }
        for category in Category::ALL.into_iter().chain([Category::Gameplay]) {
            menu.category = category;
            for query in [
                "",
                "brightness",
                "mipmap",
                "clouds",
                "particles",
                "frame",
                "max fps",
            ] {
                menu.query = query.to_owned();
                assert!(
                    posters(&menu, &settings)
                        .iter()
                        .all(|e| !removed.contains(e))
                );
            }
        }
        // The reference order applies with no user favorites.
        settings.favorite_mods.clear();
        // Index 04 still selects the original ARMOR artwork in the HUD crate.
        menu.category = Category::Hud;
        menu.query.clear();
        assert_eq!(posters(&menu, &settings)[3], Entry::Hud(HudKind::Armor));
    }

    #[test]
    fn lyrics_sky_tab_is_exclusive_and_all_controls_fit_the_liner() {
        let mut settings = Settings::default();
        let layout = Layout::new((1671, 941), 1.0, 2);
        let mut menu = open(&settings);
        menu.category = Category::Music;
        for tab in SheetTab::LYRICS {
            menu.sheet_tab = tab;
            let sh = scene(&menu, layout, &settings).sheet.unwrap();
            assert_eq!(sh.tabs.len(), 4);
            assert!(sh.tabs.windows(2).all(|p| p[0].1[2] < p[1].1[0]));
            let expected = match tab {
                SheetTab::Sky => vec![13, 14, 15, 16, 17, 18, 19],
                SheetTab::Layout => vec![3, 4, 5, 6],
                SheetTab::Appearance => vec![1, 2, 7, 8, 9],
                SheetTab::Behavior => vec![0, 10, 11, 12],
            };
            let actual: Vec<_> = sh
                .rows
                .iter()
                .filter_map(|r| match r.entry {
                    Entry::LyricsExtra(i) => Some(i),
                    _ => None,
                })
                .collect();
            assert_eq!(actual, expected);
            for row in &sh.rows {
                let bounds = match &row.control {
                    Control::Switch(r) => *r,
                    Control::Stepper(r, _, _) => *r,
                    Control::Segments(s) => s[0].1,
                };
                assert!(bounds[0] >= sh.rect[0] && bounds[2] <= sh.rect[2]);
                assert!(bounds[1] > sh.tabs[0].1[3] && bounds[3] < sh.reset[1]);
            }
        }
        menu.sheet_tab = SheetTab::Sky;
        let sh = scene(&menu, layout, &settings).sheet.unwrap();
        let Control::Stepper(_, _, next) = sh.rows[0].control else {
            panic!("sky animation stepper")
        };
        let before = settings.lyrics.extras[13];
        assert_eq!(
            click(&mut menu, layout, centre(next), &mut settings),
            Click::Changed
        );
        assert_ne!(settings.lyrics.extras[13], before);
        menu.category = Category::Hud;
        menu.smoke_focus(3);
        menu.sheet_tab = SheetTab::Sky;
        let sh = scene(&menu, layout, &settings).sheet.unwrap();
        assert_eq!(sh.tabs.len(), 3);
        assert!(sh.tabs.iter().all(|(t, _)| *t != SheetTab::Sky));
        assert!(
            sh.look.is_some(),
            "a retained Sky selection falls back to Appearance"
        );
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
    fn the_sheet_moves_with_the_front_poster_as_one_piece() {
        let layout = Layout::new((1920, 1200), 1.0, 4);
        let settings = Settings::default();
        let mut menu = open(&settings);
        let (width, height) = layout.precise_size();
        let m = Mock::new(width, height);
        // Settled: nothing to carry.
        assert_eq!(front_offset(&menu, m), [0.0, 0.0]);
        // Mid-step: the new front poster is still on its way from the right;
        // the sheet is offset by exactly that poster's own displacement.
        browse(&mut menu, &settings, 1);
        menu.shown = 1.0;
        menu.focus_f = menu.focus as f32 - 0.5;
        let s = scene(&menu, layout, &settings);
        let poster = s
            .posters
            .iter()
            .find(|p| p.index == menu.focus)
            .expect("front poster");
        let centre = |c: [[f32; 2]; 4]| {
            [
                c.iter().map(|q| q[0]).sum::<f32>() / 4.0,
                c.iter().map(|q| q[1]).sum::<f32>() / 4.0,
            ]
        };
        let settled = {
            let c = slot(0.0).map(|q| {
                let [x, y] = m.p(q);
                [x, y]
            });
            centre(c)
        };
        let now = centre(poster.corners);
        let offset = front_offset(&menu, m);
        assert!(offset[0] > 0.0, "it comes in from the right");
        assert!((now[0] - settled[0] - offset[0]).abs() < 0.5);
        assert!((now[1] - settled[1] - offset[1]).abs() < 0.5);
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
        assert!(list.iter().all(|e| !matches!(
            e,
            Entry::Hud(_) | Entry::ToggleSprint | Entry::Crosshair | Entry::Zoom
        )));
        let lyrics = list
            .iter()
            .position(|e| *e == Entry::Lyrics)
            .expect("the Lyrics poster");
        menu.refocus(lyrics);
        let s = scene(&menu, layout, &settings);
        let sheet = s.sheet.expect("its sheet");
        assert_eq!(sheet.rows.len(), 7);
        assert!(sheet.rows.iter().any(|r| r.entry == Entry::LyricsExtra(9)));
        menu.sheet_tab = SheetTab::Layout;
        let sheet = scene(&menu, layout, &settings).sheet.unwrap();
        // Its style steps forward from Off.
        let Control::Stepper(_, _, forward) = sheet
            .rows
            .iter()
            .find(|r| r.entry == Entry::Lyrics)
            .unwrap()
            .control
        else {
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
