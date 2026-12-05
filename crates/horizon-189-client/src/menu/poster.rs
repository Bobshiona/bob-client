//! The poster mod menu (the Bob preset): a dark top bar with the groups, the
//! mods as screen-printed posters fanned along a stone shelf, and a torn
//! parchment sheet beside the poster in front with its settings. The 3D
//! world (or the launcher's islands) stays behind it.
//!
//! Art comes from the packed poster layers (`art/poster-*.png`); every label
//! and value is drawn live. One `Scene` lays everything out and both drawing
//! and clicks read it, so they always agree.
use super::{Category, Click, Entry, Menu, ease, fade, inside, shown_with, spring};
use crate::art::Image;
use crate::settings::{GameMode, HudKind, Settings};
use crate::sysfont::Weight;
use crate::ui::{Canvas, Layout};

const CREAM: u32 = 0xFFE8_DAB9;
const INK: u32 = 0xFF1A_1A1A;
const MUTED: u32 = 0xFF8A_8070;

/// Packed layers: 0 cards, 1 icons, 2 chrome, 3 motion.
const CARDS: u32 = 0;
const ICONS: u32 = 1;
const CHROME: u32 = 2;

/// Texel rectangles in the chrome layer (see `pack_poster_ui.py`).
const BAR: [u32; 4] = [22, 20, 212, 56];
const WORDMARK: [u32; 4] = [318, 37, 130, 20];
const PILL: [u32; 4] = [31, 118, 194, 52];
const PILL_ON: [u32; 4] = [287, 118, 194, 52];
const SHELF: [u32; 4] = [22, 213, 212, 54];
const STRIP: [u32; 4] = [22, 313, 212, 46];
const PARCHMENT: [u32; 4] = [18, 397, 156, 102];
const DIVIDER: [u32; 4] = [216, 447, 143, 2];
const TRACK_OFF: [u32; 4] = [39, 557, 114, 38];
const TRACK_ON: [u32; 4] = [231, 557, 114, 38];
const KNOB: [u32; 4] = [461, 557, 38, 38];
const SLIDE: [u32; 4] = [593, 573, 56, 6];
const SLIDE_FILL: [u32; 4] = [657, 573, 55, 6];
const HANDLE: [u32; 4] = [729, 566, 20, 20];
const SEGMENT: [[u32; 4]; 3] = [[17, 685, 49, 38], [71, 685, 50, 38], [125, 685, 50, 38]];
const SEGMENT_ON: [[u32; 4]; 3] = [[209, 685, 49, 38], [263, 685, 50, 38], [317, 685, 50, 38]];
const VALUE_BOX: [u32; 4] = [423, 682, 114, 44];
const DARK_BUTTON: [u32; 4] = [17, 810, 158, 44];
const LIGHT_BUTTON: [u32; 4] = [209, 810, 158, 44];
const SEARCH: [u32; 4] = [402, 827, 10, 11];
const CLOSE: [u32; 4] = [421, 828, 9, 9];
const GEAR: [u32; 4] = [438, 827, 11, 11];
const RESET: [u32; 4] = [476, 827, 9, 10];
const LEFT: [u32; 4] = [514, 827, 5, 10];
const RIGHT: [u32; 4] = [533, 828, 6, 9];
const STAR: [u32; 4] = [614, 827, 12, 10];
const STAR_ON: [u32; 4] = [635, 827, 11, 10];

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

fn shadow() -> Image {
    Image::Poster(CARDS, [793, 374, 143, 21])
}

/// Poster trims: 0 stripes, 1 checker, 2 slashes, 3 V mark, 4 swoosh, 5
/// speed lines.
fn trim(i: u32) -> Image {
    const TRIMS: [[u32; 4]; 6] = [
        [16, 788, 96, 24],
        [144, 788, 96, 24],
        [294, 788, 59, 25],
        [423, 790, 30, 30],
        [527, 798, 99, 13],
        [655, 790, 96, 25],
    ];
    Image::Poster(CARDS, TRIMS[i as usize % TRIMS.len()])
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

/// The poster's colour by group, and whether its ink is dark.
fn colour(category: Category) -> (u32, bool) {
    match category {
        Category::Combat => (2, false),
        Category::Hud => (0, false),
        Category::Visual => (1, true),
        Category::Music => (5, false),
        Category::Performance => (3, false),
        _ => (4, true),
    }
}

/// The tabs: All, then each group, with Performance shortened.
const TABS: [(Category, &str); 6] = [
    (Category::All, "ALL"),
    (Category::Combat, "COMBAT"),
    (Category::Hud, "HUD"),
    (Category::Visual, "VISUAL"),
    (Category::Music, "MUSIC"),
    (Category::Performance, "PERF"),
];

/// The posters on the shelf: every mod but lyric settings (they live on the
/// Lyrics poster's sheet) and the game modes (the profile picker).
pub(super) fn posters(menu: &Menu, settings: &Settings) -> Vec<Entry> {
    shown_with(menu.category, &menu.query, settings, false)
        .into_iter()
        .filter(|e| !e.lyric_child() && !matches!(e, Entry::Mode(_)))
        .collect()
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
    pub label: [f32; 2],
    pub control: Control,
}

pub(super) struct Sheet {
    pub entry: Entry,
    pub rect: [f32; 4],
    pub star: [f32; 4],
    pub rows: Vec<Row>,
    /// HUD cards: their size slider and the HUD editor button.
    pub size: Option<(HudKind, [f32; 4])>,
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
    pub bar: [f32; 4],
    pub tabs: Vec<(Category, [f32; 4])>,
    pub search: [f32; 4],
    pub gear: [f32; 4],
    pub close: [f32; 4],
    pub shelf: [f32; 4],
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

fn title(entry: Entry) -> &'static str {
    let t = entry.title();
    t.split(" (").next().unwrap_or(t)
}

const SMALL: f32 = 6.5;
const LABEL: f32 = 7.0;

pub(super) fn scene(menu: &Menu, layout: Layout, settings: &Settings) -> Scene {
    let (w, h) = (layout.width, layout.height);
    let e = ease(menu.shown);
    // The bar drops in and the shelf rises as the menu opens.
    let drop = -(1.0 - e) * 14.0;
    let rise = (1.0 - e) * 18.0;
    let bw = (w - 24.0).min(520.0);
    let bx = ((w - bw) / 2.0).floor();
    let bar = [bx, 8.0 + drop, bx + bw, 34.0 + drop];
    let mut x = bx + 108.0;
    let tabs: Vec<_> = TABS
        .iter()
        .map(|&(c, label)| {
            let tw = (label.len() as f32 * 4.6 + 14.0).round();
            let r = [x, bar[1] + 6.0, x + tw, bar[3] - 6.0];
            x = r[2] + 4.0;
            (c, r)
        })
        .collect();
    let icon_box = |right: f32| [right - 14.0, bar[1] + 6.0, right, bar[3] - 6.0];
    let close = icon_box(bar[2] - 8.0);
    let search = icon_box(close[0] - 6.0);
    let gear = icon_box(search[0] - 6.0);
    // Posters and the sheet beside the front one.
    let ch = (h * 0.5).clamp(110.0, 190.0);
    let cw = (ch * 0.75).round();
    let pw = (w * 0.4).clamp(170.0, 230.0);
    let group = cw + pw - 6.0;
    let cx = ((w - group) / 2.0).floor();
    let top = bar[3] + ((h - bar[3] - ch - 60.0) / 2.0).max(10.0) + rise;
    let px = cx + cw - 6.0;
    let list = posters(menu, settings);
    let count = list.len();
    let step = cw * 0.42;
    let mut placed: Vec<Poster> = list
        .iter()
        .enumerate()
        .filter_map(|(index, &entry)| {
            let d = index as f32 - menu.focus_f;
            if d.abs() > 4.5 {
                return None;
            }
            let k = d.abs().min(4.0);
            let scale = 1.0 - 0.1 * k.min(2.0) - 0.04 * (k - 2.0).max(0.0);
            let (pcw, pch) = (cw * scale, ch * scale);
            // Left of the front poster, or out from behind the sheet.
            let x0 = if d <= 0.0 {
                cx + d * step * e
            } else {
                let behind = px + pw - pcw * 0.55;
                let out = behind + (d - 1.0) * step;
                if d < 1.0 { cx + (behind - cx) * d } else { out }
            };
            let y0 = top + (ch - pch) + k.min(2.0) * 3.0;
            let (x1, y1) = (x0 + pcw, y0 + pch);
            // Far edges squeeze, as if turned away.
            let squeeze = pch * 0.05 * k.min(1.5);
            let corners = if d < 0.0 {
                [[x0, y0 + squeeze], [x1, y0], [x1, y1], [x0, y1 - squeeze]]
            } else if d > 0.0 {
                [[x0, y0], [x1, y0 + squeeze], [x1, y1 - squeeze], [x0, y1]]
            } else {
                [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
            };
            let alpha = e * (1.0 - (k - 3.5).max(0.0)).clamp(0.0, 1.0);
            Some(Poster {
                entry,
                index,
                depth: d,
                corners,
                bounds: [x0, y0, x1, y1],
                alpha,
            })
        })
        .collect();
    // Farthest first.
    placed.sort_by(|a, b| b.depth.abs().total_cmp(&a.depth.abs()));
    let shelf_y = top + ch - 6.0;
    let shelf = [10.0, shelf_y, w - 10.0, shelf_y + 34.0];
    let by = shelf[1] + 12.0;
    let profile = [shelf[0] + 18.0, by, shelf[0] + 128.0, by + 14.0];
    let mid = w / 2.0;
    let prev = [mid - 46.0, by, mid - 32.0, by + 14.0];
    let next = [mid + 32.0, by, mid + 46.0, by + 14.0];
    let focus = menu.focus.min(count.saturating_sub(1));
    let sheet = list.get(focus).map(|&entry| {
        let rect = [px, top - 8.0, px + pw, top + ch - 10.0];
        sheet(entry, rect, settings)
    });
    let modes = if menu.profiles {
        let n = GameMode::ALL.len() as f32;
        GameMode::ALL
            .iter()
            .enumerate()
            .map(|(i, &m)| {
                let y = profile[1] - 6.0 - (n - i as f32) * 14.0;
                (m, [profile[0] - 6.0, y, profile[0] + 104.0, y + 14.0])
            })
            .collect()
    } else {
        Vec::new()
    };
    Scene {
        modes,
        bar,
        tabs,
        search,
        gear,
        close,
        shelf,
        profile,
        prev,
        next,
        page: [mid, by + 2.0],
        posters: placed,
        sheet,
        count,
    }
}

fn sheet(entry: Entry, rect: [f32; 4], settings: &Settings) -> Sheet {
    let [x0, y0, x1, y1] = rect;
    let (left, right) = (x0 + 14.0, x1 - 14.0);
    let star = [right - 12.0, y0 + 16.0, right, y0 + 26.0];
    // The Lyrics poster carries every lyric setting.
    let entries: Vec<Entry> = if entry == Entry::Lyrics {
        super::entries()
            .into_iter()
            .filter(|e| e.category() == Category::Music)
            .collect()
    } else {
        vec![entry]
    };
    let many = entries.len() > 3;
    let row_h = if many { 12.0 } else { 18.0 };
    let mut rows = Vec::new();
    // Many settings (the Lyrics sheet) sit in two columns.
    let half = ((right - left) / 2.0 - 4.0).floor();
    for (i, e) in entries.into_iter().enumerate() {
        let (left, right, y) = if many {
            let column = (i % 2) as f32;
            let l = left + column * (half + 8.0);
            (l, l + half, y0 + 40.0 + (i / 2) as f32 * row_h)
        } else {
            (left, right, y0 + 40.0 + i as f32 * row_h)
        };
        let control = match e.enabled(settings) {
            Some(_) => Control::Switch([right - 24.0, y + 1.0, right, y + 10.0]),
            None => {
                let options = choices(e, settings);
                let width = right - (left + 64.0);
                let fits = !many
                    && options.len() <= 3
                    && options
                        .iter()
                        .all(|o| o.chars().count() as f32 * 4.2 <= width / 3.0 - 6.0);
                if fits {
                    let n = options.len() as f32;
                    let sw = (width / n).floor();
                    let segments = options
                        .into_iter()
                        .enumerate()
                        .map(|(i, o)| {
                            let sx = left + 64.0 + i as f32 * sw;
                            (o, [sx, y, sx + sw, y + 12.0])
                        })
                        .collect();
                    Control::Segments(segments)
                } else {
                    let vx = right - if many { 54.0 } else { 78.0 };
                    Control::Stepper(
                        [vx, y, vx + 10.0, y + 11.0],
                        [vx + 10.0, y, right - 10.0, y + 11.0],
                        [right - 10.0, y, right, y + 11.0],
                    )
                }
            }
        };
        rows.push(Row {
            entry: e,
            label: [left, y + 1.0],
            control,
        });
    }
    let y = rows
        .last()
        .map_or(y0 + 40.0, |row| row.label[1] - 1.0 + row_h);
    let size = match entry {
        Entry::Hud(kind) => Some((kind, [left + 64.0, y + 3.0, right - 34.0, y + 9.0])),
        _ => None,
    };
    let edit = matches!(entry, Entry::Hud(_)).then(|| [left, y1 - 26.0, left + 96.0, y1 - 12.0]);
    let reset = [right - 50.0, y1 - 26.0, right, y1 - 12.0];
    Sheet {
        entry,
        rect,
        star,
        rows,
        size,
        edit,
        reset,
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

pub(super) fn draw(menu: &Menu, canvas: &mut Canvas<'_>, settings: &Settings, mouse: (f32, f32)) {
    let e = ease(menu.shown);
    let s = scene(menu, canvas.layout, settings);
    let hover = |r: [f32; 4]| menu.open && inside(r, mouse);
    let (w, h) = (canvas.layout.width, canvas.layout.height);
    // The world stays in view, a little dimmed.
    canvas.rect(0.0, 0.0, w, h, fade(0x5010_0C08, e));
    let front_w = s
        .posters
        .iter()
        .map(|p| p.bounds[2] - p.bounds[0])
        .fold(0.0f32, f32::max);
    let title_size = (front_w * 0.2).round().max(10.0);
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
        draw_poster(canvas, p, settings, menu, mouse, title_size);
    }
    nine(canvas, CHROME, SHELF, 14, s.shelf, 8.0, e);
    // The dark strip along the shelf's face holds the profile and the page.
    let f = s.shelf;
    let strip = [f[0] + 8.0, f[1] + 8.0, f[2] - 8.0, f[3] - 6.0];
    nine(canvas, CHROME, STRIP, 14, strip, 6.0, e);
    if let Some(sheet) = &s.sheet {
        draw_sheet(canvas, sheet, settings, menu, mouse);
    }
    // Bottom bar on the shelf: the profile and the page.
    let profile = GameMode::ALL
        .iter()
        .find(|&&m| settings.mode_active(m))
        .map_or("CUSTOM".to_owned(), |m| m.title().to_uppercase());
    let p = s.profile;
    let tw = canvas.system_text(
        "PROFILE:",
        p[0],
        p[1] + 3.0,
        SMALL,
        Weight::Semibold,
        fade(MUTED, e),
    );
    let vw = canvas.system_text(
        &profile,
        p[0] + tw + 4.0,
        p[1] + 3.0,
        LABEL,
        Weight::Semibold,
        fade(CREAM, e),
    );
    let cx = p[0] + tw + 4.0 + vw + 4.0;
    let o = if hover(p) { 1.0 } else { 0.7 };
    canvas.system_text(
        "▾",
        cx,
        p[1] + 2.0,
        LABEL,
        Weight::Semibold,
        fade(CREAM, e * o),
    );
    let page = format!(
        "{:02} / {:02}",
        (menu.focus + 1).min(s.count.max(1)),
        s.count
    );
    let pw = canvas.system_width(&page, LABEL, Weight::Semibold);
    canvas.system_text(
        &page,
        (s.page[0] - pw / 2.0).round(),
        s.page[1],
        LABEL,
        Weight::Semibold,
        fade(CREAM, e),
    );
    // A speed streak swipes across the counter when the page turns.
    if menu.flip_t < 8.0 * FRAME {
        let frame = (menu.flip_t / FRAME) as u32;
        let (cx, cy) = (s.page[0], s.page[1] + 4.0);
        canvas.art(
            motion(8, frame),
            [cx - 30.0, cy - 14.0, cx + 30.0, cy + 14.0],
            e * 0.8,
        );
    }
    if !s.modes.is_empty() {
        let first = s.modes[0].1;
        let last = s.modes[s.modes.len() - 1].1;
        let list = [first[0] - 4.0, first[1] - 4.0, last[2] + 4.0, last[3] + 4.0];
        nine(canvas, CHROME, STRIP, 14, list, 6.0, e);
        for (mode, r) in &s.modes {
            let on = settings.mode_active(*mode);
            if on || hover(*r) {
                let src = if on { PILL_ON } else { PILL };
                nine(canvas, CHROME, src, 16, *r, 5.0, e);
            }
            let ink = if on { INK } else { CREAM };
            let label = mode.title().to_uppercase();
            canvas.system_text(
                &label,
                r[0] + 8.0,
                r[1] + 3.0,
                SMALL,
                Weight::Semibold,
                fade(ink, e),
            );
        }
    }
    for (r, glyph) in [(s.prev, "‹"), (s.next, "›")] {
        let o = if hover(r) { 1.0 } else { 0.6 };
        centred(canvas, glyph, r, 10.0, Weight::Semibold, fade(CREAM, e * o));
    }
    // The top bar last, over everything.
    nine(canvas, CHROME, BAR, 14, s.bar, 7.0, e);
    let b = s.bar;
    canvas.art(
        chrome(WORDMARK),
        [b[0] + 10.0, b[1] + 7.0, b[0] + 88.0, b[1] + 19.0],
        e,
    );
    canvas.system_text(
        "/ 1.8.9",
        b[0] + 91.0,
        b[1] + 10.0,
        SMALL,
        Weight::Semibold,
        fade(MUTED, e),
    );
    // The cream pill slides from the last tab to this one.
    let tab = |c: Category| s.tabs.iter().find(|(x, _)| *x == c).map(|(_, r)| *r);
    if menu.query.is_empty() {
        for (_, r) in &s.tabs {
            let o = if hover(*r) { 1.0 } else { 0.75 };
            nine(canvas, CHROME, PILL, 16, *r, 5.0, e * o);
        }
        if let Some(to) = tab(menu.category) {
            let from = tab(menu.tab_from).unwrap_or(to);
            let t = ease(menu.tab_t);
            let r: [f32; 4] = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t);
            nine(canvas, CHROME, PILL_ON, 16, r, 5.0, e);
        }
        for (category, r) in &s.tabs {
            let label = TABS
                .iter()
                .find(|(c, _)| c == category)
                .map_or("", |(_, l)| l);
            let on = *category == menu.category && menu.tab_t > 0.5;
            let ink = if on { INK } else { CREAM };
            centred(canvas, label, *r, SMALL, Weight::Semibold, fade(ink, e));
        }
    } else if let (Some(first), Some(last)) = (s.tabs.first(), s.tabs.last()) {
        let r = [first.1[0], first.1[1], last.1[2], first.1[3]];
        nine(canvas, CHROME, PILL_ON, 16, r, 5.0, e);
        let text = format!("SEARCH  {}|", menu.query.to_uppercase());
        canvas.system_text(
            &text,
            r[0] + 8.0,
            r[1] + 3.0,
            SMALL,
            Weight::Semibold,
            fade(INK, e),
        );
    }
    // Ink icons on small cream pills, so they read on the dark bar.
    for (r, image) in [(s.gear, GEAR), (s.search, SEARCH), (s.close, CLOSE)] {
        let o = if hover(r) { 1.0 } else { 0.8 };
        nine(canvas, CHROME, PILL_ON, 16, r, 5.0, e * o);
        let c = [(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0];
        let icon = [c[0] - 4.0, c[1] - 4.0, c[0] + 4.0, c[1] + 4.0];
        canvas.art(chrome(image), icon, e);
    }
}

fn draw_poster(
    canvas: &mut Canvas<'_>,
    p: &Poster,
    settings: &Settings,
    menu: &Menu,
    mouse: (f32, f32),
    title_size: f32,
) {
    let front = p.depth.abs() < 0.5;
    let lift = if menu.open && inside(p.bounds, mouse) && !front {
        3.0
    } else {
        0.0
    };
    let mut corners = p.corners.map(|[x, y]| [x, y - lift]);
    // The front poster flips in edge-on when it arrives, showing its back
    // for the first part of the turn.
    let flip = if front {
        (menu.flip_t / FLIP).min(1.0)
    } else {
        1.0
    };
    if flip < 1.0 {
        let mid = (p.bounds[0] + p.bounds[2]) / 2.0;
        let squeeze = ease(flip).max(0.04);
        for c in &mut corners {
            c[0] = mid + (c[0] - mid) * squeeze;
        }
        if flip < 0.45 {
            canvas.art_corners(card(6), corners, p.alpha);
            return;
        }
    }
    let [x0, y0, x1, y1] = [
        p.bounds[0],
        p.bounds[1] - lift,
        p.bounds[2],
        p.bounds[3] - lift,
    ];
    let (cw, ch) = (x1 - x0, y1 - y0);
    let a = p.alpha;
    canvas.art(shadow(), [x0 - 4.0, y1 - 5.0, x1 + 4.0, y1 + 5.0], a * 0.8);
    let (colour, dark) = colour(p.entry.category());
    canvas.art_corners(card(colour), corners, a);
    let ink = if dark { INK } else { CREAM };
    // Title, two lines at most, in the heavy italic.
    let mut size = if front {
        title_size
    } else {
        (title_size * 0.62).round()
    };
    let words = title(p.entry).to_uppercase();
    let fits = |text: &[String], size: f32| {
        text.len() <= 2
            && text
                .iter()
                .all(|l| canvas.system_width(l, size, Weight::Display) <= cw * 0.86)
    };
    let mut text = lines(canvas, &words, size, cw * 0.86);
    while !fits(&text, size) && size > 6.0 {
        size -= 1.0;
        text = lines(canvas, &words, size, cw * 0.86);
    }
    let mut y = y0 + ch * 0.1;
    for line in text.iter().take(2) {
        canvas.system_text(line, x0 + cw * 0.07, y, size, Weight::Display, fade(ink, a));
        y += size * 0.95;
    }
    if front {
        let note = p.entry.note();
        let sub = if note.contains('·') || note == p.entry.category().title() {
            format!("{} MODULE", p.entry.category().title().to_uppercase())
        } else {
            note.to_uppercase()
        };
        canvas.system_text(
            &sub,
            x0 + cw * 0.07,
            y + 2.0,
            5.5,
            Weight::Semibold,
            fade(ink, a * 0.85),
        );
    }
    // The big pixel icon, bottom right; a trim bottom left.
    let side = cw * if front { 0.58 } else { 0.5 };
    let ix = x1 - side - cw * 0.06;
    let iy = y1 - side - ch * 0.06;
    canvas.art(icon(icon_index(p.entry)), [ix, iy, ix + side, iy + side], a);
    let t = match p.entry.category() {
        Category::Combat => 2,
        Category::Hud => 1,
        Category::Visual => 0,
        Category::Music => 5,
        _ => 3,
    };
    let tw = cw * 0.3;
    let (tx, ty) = (x0 + cw * 0.07, y1 - ch * 0.1);
    canvas.art(trim(t), [tx, ty, tx + tw, ty + tw * 0.25], a * 0.9);
    // Switched off: the dimmed silhouette over it.
    if p.entry.enabled(settings) == Some(false) {
        canvas.art_corners(card(8), corners, a * 0.45);
    }
    // A sheen sweeps once across the poster under the mouse.
    if let Some((index, t)) = menu.hovered.get()
        && index == p.index
        && t < 8.0 * FRAME
    {
        let frame = (t / FRAME) as u32;
        canvas.art_corners(motion(3, frame), corners, a * 0.9);
    }
    // Switched on: an ink stamp blooms over its icon, with a few scraps.
    if let Some((entry, age)) = menu.stamp
        && entry == p.entry
        && age < 8.0 * FRAME
    {
        let frame = (age / FRAME) as u32;
        let (cx, cy) = (ix + side / 2.0, iy + side / 2.0);
        let r = side * 0.7;
        canvas.art(motion(1, frame), [cx - r, cy - r, cx + r, cy + r], a);
        for k in 0..3u32 {
            let drift = age * 60.0;
            let (dx, dy) = [(-1.0, -0.6), (0.8, -0.9), (0.2, 1.0)][k as usize];
            let (px, py) = (cx + dx * (r * 0.6 + drift), cy + dy * (r * 0.6 + drift));
            let fade_out = 1.0 - age / (8.0 * FRAME);
            canvas.art(
                motion(2, k * 2 + 1),
                [px - 5.0, py - 5.0, px + 5.0, py + 5.0],
                a * fade_out,
            );
        }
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

fn draw_sheet(
    canvas: &mut Canvas<'_>,
    sheet: &Sheet,
    settings: &Settings,
    menu: &Menu,
    mouse: (f32, f32),
) {
    let e = ease(menu.shown);
    // The sheet slides in a little each time the front poster changes.
    let t = ease(menu.panel_t);
    let shift = (1.0 - t) * 8.0;
    let a = e * t.max(0.2);
    let hover = |r: [f32; 4]| menu.open && inside(r, mouse);
    let shifted = |q: [f32; 4]| [q[0] + shift, q[1], q[2] + shift, q[3]];
    let r = shifted(sheet.rect);
    // The parchment unfolds from the poster's edge (B4), then the real sheet
    // takes over.
    if menu.panel_t < 1.0 {
        let frame = (menu.panel_t * 8.0) as u32;
        let m = (r[2] - r[0]) * 0.09;
        let unfold = [r[0] - m, r[1] - m, r[2] + m, r[3] + m];
        canvas.art(motion(9, frame), unfold, e * (1.0 - t).clamp(0.0, 1.0));
    }
    nine(canvas, CHROME, PARCHMENT, 20, r, 10.0, e * t.max(0.15));
    let left = r[0] + 14.0;
    let right = r[2] - 14.0;
    canvas.system_text(
        title(sheet.entry),
        left,
        r[1] + 12.0,
        15.0,
        Weight::Display,
        fade(INK, a),
    );
    let favored = settings.is_favorite(sheet.entry.id());
    let star = shifted(sheet.star);
    let o = if hover(star) || favored { 1.0 } else { 0.6 };
    canvas.art(chrome(if favored { STAR_ON } else { STAR }), star, a * o);
    nine(
        canvas,
        CHROME,
        DIVIDER,
        0,
        [left, r[1] + 32.0, right, r[1] + 33.0],
        0.0,
        a * 0.8,
    );
    for row in &sheet.rows {
        let single = sheet.rows.len() == 1 && row.entry.enabled(settings).is_some();
        let label = if single {
            "Enabled"
        } else if row.entry == Entry::Lyrics {
            "Style"
        } else {
            // On the Lyrics sheet the group name goes without saying.
            let t = title(row.entry);
            t.strip_prefix("Lyrics ")
                .or_else(|| t.strip_prefix("Lyric "))
                .unwrap_or(t)
        };
        canvas.system_text(
            label,
            row.label[0] + shift,
            row.label[1],
            if sheet.rows.len() > 3 { SMALL } else { LABEL },
            Weight::Semibold,
            fade(INK, a),
        );
        match &row.control {
            Control::Switch(q) => {
                let q = shifted(*q);
                let on = row.entry.enabled(settings).unwrap_or(false);
                let k = knob(menu, row.entry, on);
                nine(
                    canvas,
                    CHROME,
                    TRACK_OFF,
                    18,
                    q,
                    4.5,
                    a * (1.0 - k).clamp(0.0, 1.0),
                );
                nine(canvas, CHROME, TRACK_ON, 18, q, 4.5, a * k.clamp(0.0, 1.0));
                let kx = q[0] + 1.0 + (q[2] - q[0] - 9.0) * k;
                canvas.art(chrome(KNOB), [kx, q[1] + 0.5, kx + 8.0, q[1] + 8.5], a);
            }
            Control::Segments(segments) => {
                let current = row.entry.value(settings);
                let last = segments.len().saturating_sub(1);
                for (i, (label, q)) in segments.iter().enumerate() {
                    let q = shifted(*q);
                    let on = *label == current;
                    let piece = if i == 0 {
                        0
                    } else if i == last {
                        2
                    } else {
                        1
                    };
                    let src = if on {
                        SEGMENT_ON[piece]
                    } else {
                        SEGMENT[piece]
                    };
                    nine(canvas, CHROME, src, 12, q, 3.0, a);
                    let ink = if on { CREAM } else { INK };
                    centred(canvas, label, q, SMALL, Weight::Semibold, fade(ink, a));
                }
            }
            Control::Stepper(back, value, forward) => {
                let (back, value, forward) = (shifted(*back), shifted(*value), shifted(*forward));
                nine(
                    canvas,
                    CHROME,
                    VALUE_BOX,
                    12,
                    [back[0], back[1], forward[2], forward[3]],
                    3.0,
                    a,
                );
                let text = row.entry.value(settings);
                centred(canvas, &text, value, SMALL, Weight::Semibold, fade(INK, a));
                for (q, image) in [(back, LEFT), (forward, RIGHT)] {
                    let c = [(q[0] + q[2]) / 2.0, (q[1] + q[3]) / 2.0];
                    let o = if hover(q) { 1.0 } else { 0.55 };
                    canvas.art(
                        chrome(image),
                        [c[0] - 2.0, c[1] - 3.5, c[0] + 2.0, c[1] + 3.5],
                        a * o,
                    );
                }
            }
        }
    }
    // What it does, in a line, under its controls.
    let below = sheet
        .rows
        .last()
        .map_or(r[1] + 40.0, |row| row.label[1] + 16.0)
        + if sheet.size.is_some() { 18.0 } else { 0.0 };
    let note = sheet.entry.note();
    if sheet.rows.len() <= 3 && note != sheet.entry.category().title() && !note.contains('·') {
        canvas.system_text(note, left, below, SMALL, Weight::Regular, fade(MUTED, a));
    }
    if let Some((kind, q)) = sheet.size {
        let q = shifted(q);
        canvas.system_text(
            "Size",
            left,
            q[1] - 2.0,
            LABEL,
            Weight::Semibold,
            fade(INK, a),
        );
        let scale = settings.hud(kind).scale;
        let f = ((scale - 0.5) / 2.5).clamp(0.0, 1.0);
        nine(
            canvas,
            CHROME,
            SLIDE,
            3,
            [q[0], q[1] + 1.5, q[2], q[1] + 4.5],
            1.5,
            a,
        );
        let fill = [q[0], q[1] + 1.5, q[0] + (q[2] - q[0]) * f, q[1] + 4.5];
        nine(canvas, CHROME, SLIDE_FILL, 3, fill, 1.5, a);
        let hx = q[0] + (q[2] - q[0]) * f;
        canvas.art(
            chrome(HANDLE),
            [hx - 4.0, q[1] - 1.0, hx + 4.0, q[1] + 7.0],
            a,
        );
        let label = format!("{}%", (scale * 100.0).round());
        let value = [q[2] + 4.0, q[1] - 2.0, right, q[1] + 8.0];
        nine(canvas, CHROME, VALUE_BOX, 12, value, 3.0, a);
        centred(canvas, &label, value, SMALL, Weight::Semibold, fade(INK, a));
    }
    if let Some(q) = sheet.edit {
        let q = shifted(q);
        let o = if hover(q) { 1.0 } else { 0.92 };
        nine(canvas, CHROME, DARK_BUTTON, 14, q, 4.0, a * o);
        let text = q;
        centred(
            canvas,
            "Position on Screen",
            text,
            SMALL,
            Weight::Semibold,
            fade(CREAM, a),
        );
    }
    let q = shifted(sheet.reset);
    let o = if hover(q) { 1.0 } else { 0.92 };
    nine(canvas, CHROME, LIGHT_BUTTON, 14, q, 4.0, a * o);
    canvas.art(
        chrome(RESET),
        [q[0] + 6.0, q[1] + 3.0, q[0] + 13.0, q[1] + 11.0],
        a,
    );
    centred(
        canvas,
        "Reset",
        [q[0] + 10.0, q[1], q[2], q[3]],
        SMALL,
        Weight::Semibold,
        fade(INK, a),
    );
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
    if inside(s.gear, mouse) {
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
        if inside(sheet.star, mouse) {
            return if settings.toggle_favorite(sheet.entry.id()) {
                Click::Changed
            } else {
                Click::Nothing
            };
        }
        for row in &sheet.rows {
            match &row.control {
                Control::Switch(q) if inside(*q, mouse) => {
                    flip_switch(menu, row.entry, settings);
                    return Click::Changed;
                }
                Control::Segments(segments) => {
                    if let Some((label, _)) = segments.iter().find(|(_, q)| inside(*q, mouse)) {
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
        if let Some((kind, q)) = sheet.size
            && inside([q[0] - 4.0, q[1] - 4.0, q[2] + 4.0, q[3] + 4.0], mouse)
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
        assert!(
            sheet.size.is_some() && sheet.edit.is_some(),
            "HUD cards size and place"
        );
        // The sheet's switch flips the mod; Reset puts it back.
        let Control::Switch(q) = sheet.rows[0].control else {
            panic!("a switch");
        };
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
    fn switching_on_stamps_the_poster_and_the_profile_list_applies_a_mode() {
        let layout = Layout::new((1920, 1200), 1.0, 4);
        let mut settings = Settings::default();
        let mut menu = open(&settings);
        menu.category = Category::Combat;
        let s = scene(&menu, layout, &settings);
        let sheet = s.sheet.expect("a sheet");
        let Control::Switch(q) = sheet.rows[0].control else {
            panic!("a switch");
        };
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
        let music = s
            .tabs
            .iter()
            .find(|(c, _)| *c == Category::Music)
            .map(|(_, r)| *r);
        let at = centre(music.expect("a Music tab"));
        assert_eq!(click(&mut menu, layout, at, &mut settings), Click::Back);
        assert_eq!(
            (menu.category, menu.tab_from, menu.tab_t),
            (Category::Music, Category::All, 0.0)
        );
        let s = scene(&menu, layout, &settings);
        assert_eq!(s.count, 1, "one poster: Lyrics");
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
        // The gear hands over to the classic list.
        assert_eq!(
            click(&mut menu, layout, centre(s.gear), &mut settings),
            Click::Changed
        );
        assert_eq!(
            settings.menu_preset,
            crate::settings::MenuPreset::Competitive
        );
    }
}
