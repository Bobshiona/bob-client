//! Native Right Shift mod drawer: warm charcoal, orange and cream. Favorites,
//! search and quick actions share a compact inventory; card bodies open real
//! settings, with the actual HUD visible behind them and a drag editor.
use crate::{
    settings::{CROSSHAIRS, HudKind, MenuPreset, Settings},
    style,
    sysfont::Weight,
    ui::{Canvas, Layout},
};

/// One card in the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    Hud(HudKind),
    Zoom,
    SmoothZoom,
    ToggleSprint,
    RawInput,
    KeepChunks,
    DynamicFov,
    Particles,
    Brightness,
    Mipmaps,
    Clouds,
    Fullbright,
    ScoreboardNumbers,
    Crosshair,
    BlockOutline,
    FpsLimit,
    MetalHud,
}

/// Frame caps the FPS card cycles through; 0 follows the display.
pub const FPS_LIMITS: [u32; 7] = [0, 60, 120, 144, 240, 360, u32::MAX];

fn entries() -> Vec<Entry> {
    let mut list: Vec<Entry> = HudKind::ALL.iter().map(|&k| Entry::Hud(k)).collect();
    list.extend([
        Entry::Zoom,
        Entry::SmoothZoom,
        Entry::ToggleSprint,
        Entry::RawInput,
        Entry::Fullbright,
        Entry::KeepChunks,
        Entry::DynamicFov,
        Entry::Particles,
        Entry::Brightness,
        Entry::Mipmaps,
        Entry::Clouds,
        Entry::ScoreboardNumbers,
        Entry::Crosshair,
        Entry::BlockOutline,
        Entry::FpsLimit,
        Entry::MetalHud,
    ]);
    list
}

/// The rail's groups.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Category {
    #[default]
    All,
    Favorites,
    Hud,
    Gameplay,
    Visual,
    General,
}

impl Category {
    pub const ALL: [Category; 6] = [
        Category::All,
        Category::Favorites,
        Category::Hud,
        Category::Gameplay,
        Category::Visual,
        Category::General,
    ];

    fn title(self) -> &'static str {
        match self {
            Category::All => "All",
            Category::Favorites => "Favorites",
            Category::Hud => "HUD",
            Category::Gameplay => "Gameplay",
            Category::Visual => "Visual",
            Category::General => "General",
        }
    }
}

impl Entry {
    /// Persisted identity, independent of display names and category order.
    pub fn id(self) -> &'static str {
        match self {
            Self::Hud(kind) => match kind {
                HudKind::Keystrokes => "hud_keystrokes",
                HudKind::Cps => "hud_cps",
                HudKind::Fps => "hud_fps",
                HudKind::Armor => "hud_armor",
                HudKind::Potions => "hud_potions",
                HudKind::Coordinates => "hud_coordinates",
                HudKind::Ping => "hud_ping",
            },
            Self::Zoom => "zoom",
            Self::SmoothZoom => "smooth_zoom",
            Self::ToggleSprint => "toggle_sprint",
            Self::RawInput => "raw_input",
            Self::KeepChunks => "keep_chunks",
            Self::DynamicFov => "dynamic_fov",
            Self::Particles => "particles",
            Self::Brightness => "brightness",
            Self::Mipmaps => "mipmaps",
            Self::Clouds => "clouds",
            Self::Fullbright => "fullbright",
            Self::ScoreboardNumbers => "scoreboard_numbers",
            Self::Crosshair => "crosshair",
            Self::BlockOutline => "block_outline",
            Self::FpsLimit => "fps_limit",
            Self::MetalHud => "metal_hud",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Entry::Hud(kind) => kind.title(),
            Entry::Zoom => "Zoom (C)",
            Entry::SmoothZoom => "Smooth Zoom",
            Entry::ToggleSprint => "Toggle Sprint",
            Entry::RawInput => "Raw Input",
            Entry::Fullbright => "Fullbright",
            Entry::KeepChunks => "Keep Chunks",
            Entry::DynamicFov => "Dynamic FOV",
            Entry::Particles => "Particles",
            Entry::Brightness => "Brightness",
            Entry::Mipmaps => "Mipmap Levels",
            Entry::Clouds => "Clouds",
            Entry::ScoreboardNumbers => "Scoreboard Numbers",
            Entry::Crosshair => "Crosshair",
            Entry::BlockOutline => "Block Outline",
            Entry::FpsLimit => "Frame Limit",
            Entry::MetalHud => "Metal HUD",
        }
    }

    pub fn category(self) -> Category {
        match self {
            Entry::Hud(_) => Category::Hud,
            Entry::Zoom | Entry::SmoothZoom | Entry::ToggleSprint | Entry::RawInput => {
                Category::Gameplay
            }
            Entry::Fullbright
            | Entry::KeepChunks
            | Entry::DynamicFov
            | Entry::Particles
            | Entry::Brightness
            | Entry::Mipmaps
            | Entry::Clouds
            | Entry::ScoreboardNumbers
            | Entry::Crosshair
            | Entry::BlockOutline => Category::Visual,
            Entry::FpsLimit | Entry::MetalHud => Category::General,
        }
    }

    /// Shown under the title: what the card is part of.
    fn note(self) -> &'static str {
        match self {
            Entry::Hud(_) => "HUD · drag in Edit HUD",
            Entry::FpsLimit => "Frames per second",
            Entry::RawInput => "No mouse acceleration",
            Entry::MetalHud => "GPU stats, next launch",
            Entry::KeepChunks => "Past the server's distance",
            Entry::DynamicFov => "Sprint, speed and bow zoom",
            Entry::Particles => "Fewer is faster",
            Entry::Brightness => "Moody to Bright",
            Entry::Mipmaps => "Smoother distant blocks",
            Entry::Clouds => "Off is faster",
            _ => self.category().title(),
        }
    }

    /// A switch state, or `None` for value cards (crosshair, outline, frame
    /// limit).
    pub fn enabled(self, settings: &Settings) -> Option<bool> {
        let t = &settings.toggles;
        Some(match self {
            Entry::Hud(kind) => settings.hud(kind).enabled,
            Entry::Zoom => t.zoom,
            Entry::SmoothZoom => t.smooth_zoom,
            Entry::ToggleSprint => t.toggle_sprint,
            Entry::RawInput => t.raw_input,
            Entry::Fullbright => t.fullbright,
            Entry::KeepChunks => t.keep_chunks,
            Entry::DynamicFov => t.dynamic_fov,
            Entry::ScoreboardNumbers => t.scoreboard_numbers,
            Entry::MetalHud => t.metal_hud,
            Entry::Crosshair
            | Entry::BlockOutline
            | Entry::FpsLimit
            | Entry::Particles
            | Entry::Brightness
            | Entry::Mipmaps
            | Entry::Clouds => {
                return None;
            }
        })
    }

    pub fn value(self, settings: &Settings) -> String {
        if self == Entry::BlockOutline {
            let styles = crate::outline::STYLES;
            return styles[usize::from(settings.toggles.outline) % styles.len()].to_owned();
        }
        if self == Entry::Brightness {
            // GameSettings.getKeyBinding for GAMMA.
            return match settings.video.gamma {
                g if g <= 0.0 => "Moody".to_owned(),
                g if g >= 1.0 => "Bright".to_owned(),
                g => format!("+{}%", (g * 100.0).round() as i32),
            };
        }
        if self == Entry::Clouds {
            return if settings.video.clouds == 0 {
                "OFF"
            } else {
                "Fast"
            }
            .to_owned();
        }
        if self == Entry::Mipmaps {
            return match settings.video.mipmaps {
                0 => "OFF".to_owned(),
                n => n.to_string(),
            };
        }
        if self == Entry::Particles {
            return ["All", "Decreased", "Minimal"][usize::from(settings.video.particles.min(2))]
                .to_owned();
        }
        if self == Entry::Crosshair {
            return CROSSHAIRS[usize::from(settings.toggles.crosshair) % CROSSHAIRS.len()]
                .to_owned();
        }
        match settings.toggles.fps_limit {
            0 => "Display".to_owned(),
            u32::MAX => "Unlimited".to_owned(),
            fps => format!("{fps} FPS"),
        }
    }

    /// Flip a switch or step the frame limit.
    pub fn activate(self, settings: &mut Settings) {
        let t = &mut settings.toggles;
        match self {
            Entry::Hud(kind) => {
                let hud = settings.hud_mut(kind);
                hud.enabled = !hud.enabled;
            }
            Entry::Zoom => t.zoom = !t.zoom,
            Entry::SmoothZoom => t.smooth_zoom = !t.smooth_zoom,
            Entry::ToggleSprint => t.toggle_sprint = !t.toggle_sprint,
            Entry::RawInput => t.raw_input = !t.raw_input,
            Entry::Fullbright => t.fullbright = !t.fullbright,
            Entry::KeepChunks => t.keep_chunks = !t.keep_chunks,
            Entry::DynamicFov => t.dynamic_fov = !t.dynamic_fov,
            Entry::Particles => settings.video.particles = (settings.video.particles + 1) % 3,
            Entry::Mipmaps => settings.video.mipmaps = (settings.video.mipmaps + 1) % 5,
            Entry::Clouds => settings.video.clouds = 1 - settings.video.clouds.min(1),
            Entry::Brightness => {
                // Moody, +25%, +50%, +75%, Bright.
                let step = (settings.video.gamma * 4.0).round() as i32 + 1;
                settings.video.gamma = (step % 5) as f32 / 4.0;
            }
            Entry::ScoreboardNumbers => t.scoreboard_numbers = !t.scoreboard_numbers,
            Entry::MetalHud => t.metal_hud = !t.metal_hud,
            Entry::Crosshair => t.crosshair = (t.crosshair + 1) % CROSSHAIRS.len() as u8,
            Entry::BlockOutline => {
                t.outline = (t.outline + 1) % crate::outline::STYLES.len() as u8;
            }
            Entry::FpsLimit => {
                let at = FPS_LIMITS
                    .iter()
                    .position(|&v| v == t.fps_limit)
                    .unwrap_or(0);
                t.fps_limit = FPS_LIMITS[(at + 1) % FPS_LIMITS.len()];
            }
        }
    }
}

/// Favorites lead each category in the player's persisted order.
fn shown(category: Category, query: &str, settings: &Settings) -> Vec<Entry> {
    let query = query.trim().to_lowercase();
    let mut list: Vec<_> = entries()
        .into_iter()
        .filter(|e| match category {
            Category::All => true,
            Category::Favorites => settings.is_favorite(e.id()),
            _ => e.category() == category,
        })
        .filter(|e| query.is_empty() || e.title().to_lowercase().contains(&query))
        .collect();
    list.sort_by_key(|e| {
        settings
            .favorite_mods
            .iter()
            .position(|id| id == e.id())
            .unwrap_or(usize::MAX)
    });
    list
}

/// Shared drawing and hit-test bounds in GUI pixels.
#[derive(Debug, PartialEq)]
pub struct Geometry {
    pub sheet: [f32; 4],
    pub search: [f32; 4],
    pub presets: [(MenuPreset, [f32; 4]); 2],
    pub rail: Vec<(Category, [f32; 4])>,
    pub content: [f32; 4],
    pub cards: Vec<(Entry, [f32; 4])>,
    pub rows: usize,
    pub visible: usize,
    pub edit: [f32; 4],
    pub packs: [f32; 4],
    pub done: [f32; 4],
}

const RAIL_W: f32 = 72.0;
const HEADER: f32 = 58.0;
const FOOTER: f32 = 32.0;
const PAD: f32 = 8.0;
const GAP: f32 = 4.0;
const BUTTON_W: f32 = 72.0;

pub fn geometry(
    layout: Layout,
    category: Category,
    query: &str,
    scroll: usize,
    settings: &Settings,
) -> Geometry {
    let bob = settings.menu_preset == MenuPreset::Bob;
    let width = (layout.width * if bob { 0.72 } else { 0.58 })
        .clamp(288.0, if bob { 520.0 } else { 420.0 })
        .min((layout.width - 16.0).max(0.0));
    let height = (layout.height - 16.0).clamp(208.0, 320.0);
    let x0 = 8.0;
    let y0 = ((layout.height - height) / 2.0).floor().max(0.0);
    let (x1, y1) = (x0 + width, y0 + height);
    let rail = Category::ALL
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let y = y0 + HEADER + 4.0 + i as f32 * 20.0;
            (c, [x0 + 4.0, y, x0 + RAIL_W - 4.0, y + 20.0])
        })
        .collect();
    let content = [
        x0 + RAIL_W + PAD,
        y0 + HEADER + PAD,
        x1 - PAD - 4.0,
        y1 - FOOTER - PAD,
    ];
    let cw = content[2] - content[0];
    let columns = (((cw + GAP) / (180.0 + GAP)).floor() as usize).clamp(1, 2);
    let card_w = (cw - GAP * (columns - 1) as f32) / columns as f32;
    let card_h = if settings.menu_preset == MenuPreset::Bob {
        44.0
    } else {
        32.0
    };
    let list = shown(category, query, settings);
    let rows = list.len().div_ceil(columns);
    let visible = (((content[3] - content[1] + GAP) / (card_h + GAP)).floor() as usize).max(1);
    let scroll = scroll.min(rows.saturating_sub(visible));
    let cards = list
        .into_iter()
        .enumerate()
        .filter_map(|(i, entry)| {
            let (column, row) = (i % columns, i / columns);
            let row = row.checked_sub(scroll).filter(|&r| r < visible)?;
            let x = content[0] + column as f32 * (card_w + GAP);
            let y = content[1] + row as f32 * (card_h + GAP);
            Some((entry, [x, y, x + card_w, y + card_h]))
        })
        .collect();
    let by = y1 - FOOTER + 6.0;
    let button = |x: f32| [x, by, x + BUTTON_W, by + 20.0];
    Geometry {
        sheet: [x0, y0, x1, y1],
        search: [x0 + PAD, y0 + 32.0, x1 - PAD, y0 + 52.0],
        presets: [
            (
                MenuPreset::Competitive,
                [x1 - PAD - 126.0, y0 + 6.0, x1 - PAD - 48.0, y0 + 26.0],
            ),
            (
                MenuPreset::Bob,
                [x1 - PAD - 44.0, y0 + 6.0, x1 - PAD, y0 + 26.0],
            ),
        ],
        rail,
        content,
        cards,
        rows,
        visible,
        edit: button(x0 + PAD),
        packs: button(x0 + PAD + BUTTON_W + GAP),
        done: button(x1 - PAD - BUTTON_W),
    }
}

/// Body, favorite and quick-action regions never overlap.
fn card_controls(r: [f32; 4]) -> ([f32; 4], [f32; 4], [f32; 4]) {
    let favorite = [r[2] - 58.0, r[1], r[2] - 34.0, r[3]];
    let action = [r[2] - 34.0, r[1], r[2], r[3]];
    ([r[0], r[1], favorite[0], r[3]], favorite, action)
}

struct Detail {
    back: [f32; 4],
    favorite: [f32; 4],
    action: [f32; 4],
    minus: [f32; 4],
    plus: [f32; 4],
}

impl Detail {
    fn new(r: [f32; 4]) -> Self {
        let [x, y, right, _] = r;
        Self {
            back: [x, y, x + 44.0, y + 20.0],
            favorite: [right - 84.0, y, right, y + 20.0],
            action: [x, y + 58.0, right, y + 80.0],
            minus: [right - 76.0, y + 88.0, right - 44.0, y + 110.0],
            plus: [right - 32.0, y + 88.0, right, y + 110.0],
        }
    }
}

fn inside(rect: [f32; 4], (x, y): (f32, f32)) -> bool {
    x >= rect[0] && x < rect[2] && y >= rect[1] && y < rect[3]
}

/// What a menu click asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Changed,
    EditHud,
    Close,
    ResourcePacks,
    /// Navigation changed without changing persisted settings.
    OpenSettings,
    Back,
    Nothing,
}

/// Seconds for the sheet to open or close, and for a switch to slide.
const OPEN_SECONDS: f32 = 0.18;
const SWITCH_SECONDS: f32 = 0.12;
/// HUD card sizes the editor's scroll wheel steps through.
const SCALE_STEP: f32 = 0.1;
const SCALE_RANGE: (f32, f32) = (0.5, 3.0);

fn approach(value: f32, target: f32, step: f32) -> f32 {
    if value < target {
        (value + step).min(target)
    } else {
        (value - step).max(target)
    }
}

/// Ease-out cubic: fast start, gentle landing.
pub(crate) fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// `color` with its alpha scaled by `amount`.
pub(crate) fn fade(color: u32, amount: f32) -> u32 {
    style::fade(color, amount)
}

#[derive(Default)]
pub struct Menu {
    pub open: bool,
    pub editing: bool,
    /// The card being dragged and the grab offset from its corner.
    drag: Option<(HudKind, (f32, f32))>,
    /// Sheet animation, 0 hidden to 1 shown, moving toward `open`.
    shown: f32,
    /// Each card's switch knob, 0 off to 1 on, in `entries` order.
    knobs: Vec<f32>,
    /// Settings are a nested view; search/category/scroll survive Back.
    pub selected: Option<Entry>,
    pub category: Category,
    /// Typed while the menu is open; filters the cards by title.
    pub query: String,
    /// Rows scrolled past.
    scroll: usize,
}

impl Menu {
    pub fn active(&self) -> bool {
        self.open || self.editing
    }

    /// The HUD card being dragged in the editor.
    pub fn dragging(&self) -> Option<HudKind> {
        self.drag.filter(|_| self.editing).map(|(kind, _)| kind)
    }

    /// The real HUD widget highlighted behind its settings view.
    pub fn selected_hud(&self) -> Option<HudKind> {
        match self.selected.filter(|_| self.open) {
            Some(Entry::Hud(kind)) => Some(kind),
            _ => None,
        }
    }

    /// Still drawn: open, editing, or animating closed.
    pub fn visible(&self) -> bool {
        self.active() || self.shown > 0.0
    }

    pub fn geometry(&self, layout: Layout, settings: &Settings) -> Geometry {
        let mut g = geometry(layout, self.category, &self.query, self.scroll, settings);
        // On a 320-wide GUI, reserve enough canvas for the default HUD
        // widget instead of letting the settings drawer cover its value.
        if self.selected_hud().is_some() && layout.width < 400.0 {
            let shrink = (g.sheet[2] - g.sheet[0] - 240.0).max(0.0);
            g.sheet[2] -= shrink;
            g.content[2] -= shrink;
            g.search[2] -= shrink;
            for (_, r) in &mut g.presets {
                r[0] -= shrink;
                r[2] -= shrink;
            }
            g.done[0] -= shrink;
            g.done[2] -= shrink;
        }
        // Put settings opposite a selected left-side HUD widget so its real
        // position and scale remain visible while changing it.
        if self
            .selected_hud()
            .is_some_and(|kind| settings.hud(kind).x < 0.5)
        {
            let dx = (layout.width - g.sheet[2] - 8.0).max(0.0);
            let shift = |r: &mut [f32; 4]| {
                r[0] += dx;
                r[2] += dx;
            };
            shift(&mut g.sheet);
            shift(&mut g.search);
            shift(&mut g.content);
            shift(&mut g.edit);
            shift(&mut g.packs);
            shift(&mut g.done);
            for (_, r) in &mut g.presets {
                shift(r);
            }
            for (_, r) in &mut g.rail {
                shift(r);
            }
            for (_, r) in &mut g.cards {
                shift(r);
            }
        }
        g
    }

    /// Advance the open/close and switch animations by `dt` seconds.
    pub fn step(&mut self, dt: f32, settings: &Settings) {
        let dt = dt.clamp(0.0, 0.1);
        let target = if self.open { 1.0 } else { 0.0 };
        self.shown = approach(self.shown, target, dt / OPEN_SECONDS);
        let list = entries();
        self.knobs.resize(list.len(), f32::NAN);
        for (knob, entry) in self.knobs.iter_mut().zip(list) {
            if let Some(on) = entry.enabled(settings) {
                let target = f32::from(u8::from(on));
                *knob = if knob.is_nan() {
                    target
                } else {
                    approach(*knob, target, dt / SWITCH_SECONDS)
                };
            }
        }
    }

    /// Editor: the scroll wheel resizes the card under the mouse; true when
    /// settings changed.
    pub fn scroll(
        &mut self,
        mouse: (f32, f32),
        notches: i32,
        cards: &[(HudKind, [f32; 4])],
        settings: &mut Settings,
    ) -> bool {
        if !self.editing || notches == 0 {
            return false;
        }
        let Some(&(kind, _)) = cards.iter().rev().find(|(_, r)| inside(*r, mouse)) else {
            return false;
        };
        let hud = settings.hud_mut(kind);
        let scale = ((hud.scale + SCALE_STEP * notches as f32) / SCALE_STEP).round() * SCALE_STEP;
        let scale = scale.clamp(SCALE_RANGE.0, SCALE_RANGE.1);
        let changed = (scale - hud.scale).abs() > 1e-4;
        hud.scale = scale;
        changed
    }

    /// The open menu: the wheel scrolls the cards a row per notch (up is
    /// positive).
    pub fn wheel(&mut self, layout: Layout, notches: i32, settings: &Settings) {
        if !self.open || self.selected.is_some() {
            return;
        }
        let g = self.geometry(layout, settings);
        let most = g.rows.saturating_sub(g.visible);
        let next = self.scroll.min(most) as i64 - i64::from(notches);
        self.scroll = next.clamp(0, most as i64) as usize;
    }

    /// A key while the menu is open: typing searches, Backspace deletes (a
    /// word with Option, everything with Command, as macOS text fields do) and
    /// Escape returns from settings, then clears search before closing.
    /// True when the menu used the key.
    pub fn key(
        &mut self,
        key: winit::keyboard::KeyCode,
        typed: Option<&str>,
        modifiers: winit::keyboard::ModifiersState,
    ) -> bool {
        use winit::keyboard::KeyCode;
        if !self.open {
            return false;
        }
        if self.selected.is_some() {
            if key == KeyCode::Escape {
                self.selected = None;
            }
            return true;
        }
        match key {
            KeyCode::Escape if !self.query.is_empty() => self.query.clear(),
            KeyCode::Backspace if modifiers.super_key() => self.query.clear(),
            KeyCode::Backspace if modifiers.alt_key() => {
                let kept = self.query.trim_end().len();
                let start = self.query[..kept].rfind(' ').map_or(0, |space| space + 1);
                self.query.truncate(start);
            }
            KeyCode::Backspace => {
                self.query.pop();
            }
            _ if modifiers.super_key() || modifiers.control_key() => return false,
            _ => {
                let text: String = typed
                    .unwrap_or("")
                    .chars()
                    .filter(|c| c.is_alphanumeric() || *c == ' ')
                    .collect();
                if text.is_empty() || self.query.chars().count() >= 24 {
                    return false;
                }
                let remaining = 24 - self.query.chars().count();
                self.query.extend(text.chars().take(remaining));
            }
        }
        self.scroll = 0;
        true
    }

    pub fn toggle(&mut self) {
        if self.editing {
            self.editing = false;
            self.open = true;
        } else {
            self.open = !self.open;
        }
        self.drag = None;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.editing = false;
        self.drag = None;
        self.query.clear();
        self.scroll = 0;
        self.selected = None;
    }

    pub fn click(&mut self, layout: Layout, mouse: (f32, f32), settings: &mut Settings) -> Click {
        if !self.open {
            return Click::Nothing;
        }
        let g = self.geometry(layout, settings);
        for (preset, rect) in g.presets {
            if inside(rect, mouse) {
                if settings.menu_preset == preset {
                    return Click::Nothing;
                }
                settings.menu_preset = preset;
                return Click::Changed;
            }
        }
        if let Some(entry) = self.selected {
            let d = Detail::new(g.content);
            if inside(d.back, mouse) {
                self.selected = None;
                return Click::Back;
            }
            if inside(d.favorite, mouse) {
                return if settings.toggle_favorite(entry.id()) {
                    Click::Changed
                } else {
                    Click::Nothing
                };
            }
            if inside(d.action, mouse) {
                entry.activate(settings);
                return Click::Changed;
            }
            if let Entry::Hud(kind) = entry {
                let step = if inside(d.minus, mouse) {
                    -SCALE_STEP
                } else if inside(d.plus, mouse) {
                    SCALE_STEP
                } else {
                    0.0
                };
                if step != 0.0 {
                    let hud = settings.hud_mut(kind);
                    let next = ((hud.scale + step) * 10.0).round() / 10.0;
                    let next = next.clamp(SCALE_RANGE.0, SCALE_RANGE.1);
                    if (next - hud.scale).abs() > 1e-4 {
                        hud.scale = next;
                        return Click::Changed;
                    }
                }
            }
        } else {
            for (entry, rect) in &g.cards {
                let (body, favorite, action) = card_controls(*rect);
                if inside(favorite, mouse) {
                    return if settings.toggle_favorite(entry.id()) {
                        Click::Changed
                    } else {
                        Click::Nothing
                    };
                }
                if inside(action, mouse) {
                    entry.activate(settings);
                    return Click::Changed;
                }
                if inside(body, mouse) {
                    self.selected = Some(*entry);
                    return Click::OpenSettings;
                }
            }
        }
        if let Some((category, _)) = g.rail.iter().find(|(_, r)| inside(*r, mouse)) {
            self.category = *category;
            self.selected = None;
            self.scroll = 0;
            return Click::Back;
        }
        if inside(g.edit, mouse) {
            self.open = false;
            self.editing = true;
            return Click::EditHud;
        }
        if inside(g.packs, mouse) {
            self.close();
            return Click::ResourcePacks;
        }
        if inside(g.done, mouse) || !inside(g.sheet, mouse) {
            self.close();
            return Click::Close;
        }
        Click::Nothing
    }

    /// Editor: start dragging the card under the mouse.
    pub fn press(&mut self, mouse: (f32, f32), cards: &[(HudKind, [f32; 4])]) {
        if !self.editing {
            return;
        }
        self.drag = cards
            .iter()
            .rev()
            .find(|(_, r)| inside(*r, mouse))
            .map(|&(kind, r)| (kind, (mouse.0 - r[0], mouse.1 - r[1])));
    }

    /// Editor: move the dragged card; true when settings changed.
    pub fn moved(&mut self, layout: Layout, mouse: (f32, f32), settings: &mut Settings) -> bool {
        let Some((kind, (dx, dy))) = self.drag.filter(|_| self.editing) else {
            return false;
        };
        let hud = settings.hud_mut(kind);
        hud.x = ((mouse.0 - dx) / layout.width.max(1.0)).clamp(0.0, 1.0);
        hud.y = ((mouse.1 - dy) / layout.height.max(1.0)).clamp(0.0, 1.0);
        true
    }

    /// Editor: drop the card; true when a drag ended (save now).
    pub fn release(&mut self) -> bool {
        self.drag.take().is_some()
    }

    pub fn draw(&self, canvas: &mut Canvas<'_>, settings: &Settings, mouse: (f32, f32)) {
        if self.editing {
            let w = canvas.layout.width;
            let label = "Drag to move  ·  Scroll to resize  ·  Right Shift to finish";
            let hint = [8.0, 6.0, w - 8.0, 26.0];
            style::panel(canvas, hint, style::SURFACE, style::EDGE);
            fit_text(
                canvas,
                label,
                inset(hint, 6.0),
                BODY,
                Weight::Regular,
                style::TEXT,
            );
            return;
        }
        if self.shown <= 0.0 {
            return;
        }
        let e = ease(self.shown);
        let c = |color: u32| style::fade(color, e);
        let g = self.geometry(canvas.layout, settings);
        let [x0, y0, x1, y1] = g.sheet;
        let hover = |r| self.open && inside(r, mouse);
        // No blurred backdrop. The world and its actual HUD stay visible.
        style::panel(canvas, g.sheet, c(style::SURFACE), c(style::EDGE));
        let bob = settings.menu_preset == MenuPreset::Bob;
        canvas.rect(
            x0,
            y0,
            x0 + if bob { 4.0 } else { 2.0 },
            y1,
            c(style::ACCENT),
        );
        fit_text(
            canvas,
            "Bob Mods",
            [x0 + PAD, y0 + 9.0, g.presets[0].1[0] - 8.0, y0 + 25.0],
            if bob { TITLE + 3.0 } else { TITLE },
            Weight::Semibold,
            c(style::TEXT),
        );
        for (preset, rect) in g.presets {
            flat_button(
                canvas,
                rect,
                if preset == MenuPreset::Bob {
                    "Bob"
                } else {
                    "Competitive"
                },
                hover(rect),
                settings.menu_preset == preset,
                e,
            );
        }
        style::panel(canvas, g.search, c(style::BASE), c(style::EDGE));
        let search = if self.selected.is_some() {
            "Mod settings".to_owned()
        } else if self.query.is_empty() {
            "Type to search".to_owned()
        } else {
            format!("{}|", self.query)
        };
        fit_text(
            canvas,
            &search,
            inset(g.search, 6.0),
            BODY,
            Weight::Regular,
            c(style::MUTED),
        );
        canvas.rect(x0, y0 + HEADER - 1.0, x1, y0 + HEADER, c(style::EDGE));
        canvas.rect(x0, y1 - FOOTER, x1, y1 - FOOTER + 1.0, c(style::EDGE));
        for (category, rect) in &g.rail {
            if self.category == *category || hover(*rect) {
                canvas.rect(rect[0], rect[1], rect[2], rect[3], c(style::CARD));
            }
            if self.category == *category {
                canvas.rect(
                    rect[0],
                    rect[1] + 4.0,
                    rect[0] + 2.0,
                    rect[3] - 4.0,
                    c(style::ACCENT),
                );
            }
            fit_text(
                canvas,
                category.title(),
                inset(*rect, 5.0),
                BODY,
                Weight::Semibold,
                c(if self.category == *category {
                    style::TEXT
                } else {
                    style::MUTED
                }),
            );
        }
        if let Some(entry) = self.selected {
            let d = Detail::new(g.content);
            flat_button(canvas, d.back, "Back", hover(d.back), false, e);
            flat_button(
                canvas,
                d.favorite,
                if settings.is_favorite(entry.id()) {
                    "Unfavorite"
                } else {
                    "Favorite"
                },
                hover(d.favorite),
                false,
                e,
            );
            let [x, y, right, _] = g.content;
            fit_text(
                canvas,
                entry.title(),
                [x, y + 25.0, right, y + 37.0],
                TITLE,
                Weight::Semibold,
                c(style::TEXT),
            );
            fit_text(
                canvas,
                entry.note(),
                [x, y + 40.0, right, y + 52.0],
                BODY,
                Weight::Regular,
                c(style::MUTED),
            );
            let label = match entry.enabled(settings) {
                Some(on) => format!("Enabled: {}", if on { "ON" } else { "OFF" }),
                None => format!("{}  >", entry.value(settings)),
            };
            flat_button(canvas, d.action, &label, hover(d.action), false, e);
            if let Entry::Hud(kind) = entry {
                let scale = settings.hud(kind).scale;
                fit_text(
                    canvas,
                    &format!("Scale: {:.0}%", scale * 100.0),
                    [x, y + 88.0, d.minus[0] - 4.0, y + 110.0],
                    BODY,
                    Weight::Regular,
                    c(style::TEXT),
                );
                flat_button(
                    canvas,
                    d.minus,
                    "-",
                    hover(d.minus) && scale > SCALE_RANGE.0,
                    false,
                    e,
                );
                flat_button(
                    canvas,
                    d.plus,
                    "+",
                    hover(d.plus) && scale < SCALE_RANGE.1,
                    false,
                    e,
                );
            }
        } else {
            for (entry, rect) in &g.cards {
                let (body, favorite, action) = card_controls(*rect);
                style::panel(
                    canvas,
                    *rect,
                    c(if hover(body) {
                        style::HOVER
                    } else {
                        style::CARD
                    }),
                    c(style::EDGE),
                );
                fit_text(
                    canvas,
                    entry.title(),
                    [body[0] + 6.0, body[1] + 4.0, body[2] - 4.0, body[1] + 15.0],
                    BODY,
                    Weight::Semibold,
                    c(style::TEXT),
                );
                let state = if bob {
                    entry.note().to_owned()
                } else {
                    match entry.enabled(settings) {
                        Some(on) => {
                            if on {
                                "ON".to_owned()
                            } else {
                                "OFF".to_owned()
                            }
                        }
                        None => entry.value(settings),
                    }
                };
                fit_text(
                    canvas,
                    &state,
                    [body[0] + 6.0, body[1] + 18.0, body[2] - 4.0, body[3] - 3.0],
                    SMALL,
                    Weight::Regular,
                    c(style::MUTED),
                );
                flat_button(
                    canvas,
                    inset(favorite, 2.0),
                    if settings.is_favorite(entry.id()) {
                        "*"
                    } else {
                        "+"
                    },
                    hover(favorite),
                    settings.is_favorite(entry.id()),
                    e,
                );
                if let Some(on) = entry.enabled(settings) {
                    if hover(action) {
                        canvas.rect(action[0], action[1], action[2], action[3], c(style::HOVER));
                    }
                    let index = entries().iter().position(|x| x == entry).unwrap_or(0);
                    let knob = self
                        .knobs
                        .get(index)
                        .copied()
                        .filter(|k| !k.is_nan())
                        .unwrap_or(f32::from(u8::from(on)));
                    square_switch(
                        canvas,
                        action[0] + 8.0,
                        (action[1] + action[3]) / 2.0 - 5.0,
                        ease(knob),
                        e,
                    );
                } else {
                    flat_button(canvas, inset(action, 2.0), ">", hover(action), false, e);
                }
            }
            if g.cards.is_empty() {
                fit_text(
                    canvas,
                    if self.category == Category::Favorites && self.query.is_empty() {
                        "Use + on a mod to favorite it"
                    } else {
                        "No matching mods"
                    },
                    g.content,
                    BODY,
                    Weight::Regular,
                    c(style::MUTED),
                );
            }
            if g.rows > g.visible {
                let [_, top, right, bottom] = g.content;
                let track = bottom - top;
                let thumb = (track * g.visible as f32 / g.rows as f32).max(8.0);
                let most = (g.rows - g.visible) as f32;
                let at = top + (track - thumb) * (self.scroll as f32).min(most) / most;
                canvas.rect(right + 2.0, top, right + 3.0, bottom, c(style::EDGE));
                canvas.rect(right + 1.5, at, right + 3.5, at + thumb, c(style::MUTED));
            }
        }
        flat_button(canvas, g.edit, "Edit HUD", hover(g.edit), false, e);
        flat_button(canvas, g.packs, "Packs", hover(g.packs), false, e);
        flat_button(canvas, g.done, "Done", hover(g.done), true, e);
    }
}

fn inset(r: [f32; 4], pad: f32) -> [f32; 4] {
    [r[0] + pad, r[1], r[2] - pad, r[3]]
}

/// Fit measured native text to its own region, including fallback fonts.
fn fit_text(
    canvas: &mut Canvas<'_>,
    text: &str,
    rect: [f32; 4],
    size: f32,
    weight: Weight,
    color: u32,
) {
    let width = (rect[2] - rect[0]).max(0.0);
    let mut fitted = text.to_owned();
    if canvas.system_width(&fitted, size, weight) > width {
        while !fitted.is_empty() && canvas.system_width(&format!("{fitted}…"), size, weight) > width
        {
            fitted.pop();
        }
        fitted.push('…');
    }
    if canvas.system_width(&fitted, size, weight) <= width {
        canvas.system_text(
            &fitted,
            rect[0],
            rect[1] + (rect[3] - rect[1] - size) / 2.0,
            size,
            weight,
            color,
        );
    }
}

/// System-font sizes (line box height in GUI pixels).
const TITLE: f32 = 10.0;
const BODY: f32 = 7.0;
const SMALL: f32 = 6.0;

/// A square monochrome switch, 18x10: a hollow track with a muted knob
/// when off, a filled track with a dark knob when on; `on` slides the knob.
fn square_switch(canvas: &mut Canvas<'_>, x: f32, y: f32, on: f32, opacity: f32) {
    let c = |color: u32| style::fade(color, opacity);
    let track = [x, y, x + 18.0, y + 10.0];
    if on >= 0.5 {
        canvas.rect(track[0], track[1], track[2], track[3], c(style::TEXT));
    } else {
        style::panel(canvas, track, c(style::BASE), c(style::MUTED));
    }
    let kx = x + 2.0 + 8.0 * on;
    let knob = if on >= 0.5 { style::BASE } else { style::MUTED };
    canvas.rect(kx, y + 2.0, kx + 6.0, y + 8.0, c(knob));
}

/// A footer button: graphite, or light for the primary action.
fn flat_button(
    canvas: &mut Canvas<'_>,
    r: [f32; 4],
    label: &str,
    hover: bool,
    primary: bool,
    opacity: f32,
) {
    let c = |color: u32| style::fade(color, opacity);
    let (fill, text) = match (primary, hover) {
        (true, false) => (style::TEXT, style::BASE),
        (true, true) => (0xFFFF_FFFF, style::BASE),
        (false, false) => (style::CARD, style::TEXT),
        (false, true) => (style::HOVER, style::TEXT),
    };
    style::panel(
        canvas,
        r,
        c(fill),
        c(if primary { fill } else { style::EDGE }),
    );
    let w = canvas.system_width(label, BODY - 0.5, Weight::Semibold);
    let mut text_rect = inset(r, 4.0);
    text_rect[0] = text_rect[0].max(((r[0] + r[2] - w) / 2.0).floor());
    fit_text(
        canvas,
        label,
        text_rect,
        BODY - 0.5,
        Weight::Semibold,
        c(text),
    );
}

/// Body size for the alternate pause/options controls.
const CONTROL_BODY: f32 = 7.5;

/// A flat track with a sliding square thumb, sharing Bob's state colours.
pub(crate) fn switch(canvas: &mut Canvas<'_>, x: f32, y: f32, on: f32, opacity: f32) {
    let on = on.clamp(0.0, 1.0);
    let c = |colour| fade(colour, opacity);
    style::panel(
        canvas,
        [x, y, x + 18.0, y + 11.0],
        c(style::BASE),
        c(style::EDGE),
    );
    canvas.rect(
        x + 1.0,
        y + 1.0,
        x + 17.0,
        y + 10.0,
        fade(style::ACCENT, opacity * on),
    );
    let kx = x + 1.0 + 7.0 * on;
    canvas.rect(kx, y + 1.0, kx + 9.0, y + 10.0, c(style::TEXT));
}

pub(crate) fn button(
    canvas: &mut Canvas<'_>,
    rect: [f32; 4],
    label: &str,
    hover: bool,
    primary: bool,
    opacity: f32,
) {
    let fill = if primary {
        style::ACCENT
    } else if hover {
        style::HOVER
    } else {
        style::CARD
    };
    let edge = if hover { style::TEXT } else { style::EDGE };
    style::panel(canvas, rect, fade(fill, opacity), fade(edge, opacity));
    let w = canvas.system_width(label, CONTROL_BODY, Weight::Semibold);
    canvas.system_text(
        label,
        (rect[0] + (rect[2] - rect[0] - w) / 2.0).floor(),
        rect[1] + (rect[3] - rect[1] - CONTROL_BODY) / 2.0,
        CONTROL_BODY,
        Weight::Semibold,
        fade(if primary { style::BASE } else { style::TEXT }, opacity),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::{KeyCode, ModifiersState};

    fn centre(r: [f32; 4]) -> (f32, f32) {
        ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0)
    }

    fn card(g: &Geometry, entry: Entry) -> [f32; 4] {
        g.cards
            .iter()
            .find(|(e, _)| *e == entry)
            .unwrap_or_else(|| panic!("{entry:?} not on screen"))
            .1
    }

    fn contains(outer: [f32; 4], inner: [f32; 4]) -> bool {
        inner[0] >= outer[0]
            && inner[1] >= outer[1]
            && inner[2] <= outer[2] + 0.01
            && inner[3] <= outer[3] + 0.01
    }

    fn separate(a: [f32; 4], b: [f32; 4]) -> bool {
        a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1]
    }

    #[test]
    fn geometry_fits_minimum_gui_and_separates_all_hit_regions() {
        for (size, scale) in [
            ((640, 480), 2),
            ((1440, 900), 2),
            ((2880, 1800), 4),
            ((1920, 1080), 3),
            ((1920, 1200), 0),
        ] {
            let layout = Layout::new(size, 1.0, scale);
            for preset in [MenuPreset::Competitive, MenuPreset::Bob] {
                let mut settings = Settings::default();
                settings.menu_preset = preset;
                for category in Category::ALL {
                    for scroll in [0, 1, 99] {
                        let g = geometry(layout, category, "", scroll, &settings);
                        assert!(contains([0.0, 0.0, layout.width, layout.height], g.sheet));
                        assert_eq!(g.sheet[0], 8.0);
                        let width = g.sheet[2] - g.sheet[0];
                        assert!((288.0..=520.0).contains(&width));
                        if layout.width >= 480.0 {
                            assert!(layout.width - g.sheet[2] >= layout.width * 0.25);
                        }
                        if layout.width == 320.0 && layout.height == 240.0 {
                            assert_eq!(g.sheet, [8.0, 8.0, 296.0, 232.0]);
                            assert!(g.cards.iter().all(|(_, r)| r[0] == g.content[0]));
                        }
                        let mut controls = vec![g.edit, g.packs, g.done, g.search];
                        controls.extend(g.presets.iter().map(|(_, r)| *r));
                        controls.extend(g.rail.iter().map(|(_, r)| *r));
                        for (_, r) in &g.cards {
                            assert!(contains(g.content, *r));
                            let (body, favorite, action) = card_controls(*r);
                            for rect in [body, favorite, action] {
                                assert!(contains(*r, rect));
                                assert!(rect[2] - rect[0] >= 24.0 && rect[3] - rect[1] >= 20.0);
                                controls.push(rect);
                            }
                        }
                        for (i, a) in controls.iter().enumerate() {
                            assert!(contains(g.sheet, *a));
                            assert!(a[3] - a[1] >= 20.0);
                            for b in &controls[i + 1..] {
                                assert!(separate(*a, *b), "{a:?} overlaps {b:?}");
                            }
                        }
                        let d = Detail::new(g.content);
                        let details = [d.back, d.favorite, d.action, d.minus, d.plus];
                        for (i, a) in details.iter().enumerate() {
                            assert!(contains(g.content, *a));
                            for b in &details[i + 1..] {
                                assert!(separate(*a, *b));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn card_body_favorite_and_quick_action_are_distinct() {
        let layout = Layout::new((640, 480), 1.0, 2);
        let mut settings = Settings::default();
        let mut menu = Menu::default();
        menu.toggle();
        menu.category = Category::Gameplay;
        menu.query = "sprint".into();
        let g = menu.geometry(layout, &settings);
        let (body, favorite, action) = card_controls(card(&g, Entry::ToggleSprint));
        let original = settings.clone();
        assert_eq!(
            menu.click(layout, centre(body), &mut settings),
            Click::OpenSettings
        );
        assert_eq!(menu.selected, Some(Entry::ToggleSprint));
        assert_eq!(settings, original);
        let detail = Detail::new(g.content);
        assert_eq!(
            menu.click(layout, centre(detail.back), &mut settings),
            Click::Back
        );
        assert_eq!(menu.query, "sprint");
        assert_eq!(
            menu.click(layout, centre(favorite), &mut settings),
            Click::Changed
        );
        assert!(settings.is_favorite("toggle_sprint"));
        assert!(!settings.toggles.toggle_sprint);
        assert_eq!(menu.selected, None);
        assert_eq!(
            menu.click(layout, centre(action), &mut settings),
            Click::Changed
        );
        assert!(settings.toggles.toggle_sprint);
        assert_eq!(menu.selected, None);
        assert_eq!(
            menu.click(layout, centre(body), &mut settings),
            Click::OpenSettings
        );
        assert_eq!(
            menu.click(layout, centre(detail.action), &mut settings),
            Click::Changed
        );
        assert!(!settings.toggles.toggle_sprint);
        assert_eq!(
            menu.click(layout, centre(detail.favorite), &mut settings),
            Click::Changed
        );
        assert!(!settings.is_favorite("toggle_sprint"));
        assert!(menu.key(KeyCode::Escape, None, ModifiersState::empty()));
        assert_eq!(menu.selected, None);
        assert_eq!(menu.query, "sprint");
        assert!(menu.key(KeyCode::Escape, None, ModifiersState::empty()));
        assert!(menu.query.is_empty() && menu.open);
        assert!(!menu.key(KeyCode::Escape, None, ModifiersState::empty()));
    }

    #[test]
    fn favorites_lead_categories_and_keep_saved_order_through_search() {
        let mut settings = Settings::default();
        for id in ["toggle_sprint", "hud_fps", "crosshair", "future_mod"] {
            assert!(settings.toggle_favorite(id));
        }
        let settings = Settings::parse(&settings.to_json());
        assert_eq!(
            shown(Category::Favorites, "", &settings),
            [
                Entry::ToggleSprint,
                Entry::Hud(HudKind::Fps),
                Entry::Crosshair
            ]
        );
        assert_eq!(
            &shown(Category::All, "", &settings)[..3],
            &[
                Entry::ToggleSprint,
                Entry::Hud(HudKind::Fps),
                Entry::Crosshair
            ]
        );
        assert_eq!(
            shown(Category::Favorites, "FPS", &settings),
            [Entry::Hud(HudKind::Fps)]
        );
        assert_eq!(shown(Category::Visual, "", &settings)[0], Entry::Crosshair);
        assert_eq!(
            shown(Category::Hud, "", &settings)[0],
            Entry::Hud(HudKind::Fps)
        );
        let ids: Vec<_> = entries().into_iter().map(Entry::id).collect();
        for (i, id) in ids.iter().enumerate() {
            assert!(!ids[i + 1..].contains(id));
        }
    }

    #[test]
    fn value_settings_cycle_and_hud_scale_is_bounded_and_editable() {
        let layout = Layout::new((640, 480), 1.0, 2);
        let mut settings = Settings::default();
        let mut menu = Menu::default();
        menu.toggle();
        menu.category = Category::Visual;
        menu.query = "crosshair".into();
        let g = menu.geometry(layout, &settings);
        let (body, _, action) = card_controls(card(&g, Entry::Crosshair));
        assert_eq!(
            menu.click(layout, centre(action), &mut settings),
            Click::Changed
        );
        assert_eq!(settings.toggles.crosshair, 1);
        assert_eq!(
            menu.click(layout, centre(body), &mut settings),
            Click::OpenSettings
        );
        let d = Detail::new(g.content);
        assert_eq!(
            menu.click(layout, centre(d.action), &mut settings),
            Click::Changed
        );
        assert_eq!(settings.toggles.crosshair, 2);
        menu.key(KeyCode::Escape, None, ModifiersState::empty());
        menu.query = "fps".into();
        menu.category = Category::Hud;
        let g = menu.geometry(layout, &settings);
        let (body, _, _) = card_controls(card(&g, Entry::Hud(HudKind::Fps)));
        menu.click(layout, centre(body), &mut settings);
        assert_eq!(menu.selected_hud(), Some(HudKind::Fps));
        let minimum = Layout::new((640, 480), 1.0, 2);
        let narrow = menu.geometry(minimum, &settings);
        assert_eq!(narrow.sheet[0], 72.0);
        assert_eq!(narrow.sheet[2] - narrow.sheet[0], 240.0);
        assert!(contains(narrow.content, Detail::new(narrow.content).plus));

        let g = menu.geometry(layout, &settings);
        let d = Detail::new(g.content);
        menu.click(layout, centre(d.plus), &mut settings);
        assert!((settings.hud(HudKind::Fps).scale - 1.1).abs() < 1e-5);
        for _ in 0..40 {
            menu.click(layout, centre(d.minus), &mut settings);
        }
        assert_eq!(settings.hud(HudKind::Fps).scale, 0.5);
        assert_eq!(
            menu.click(layout, centre(d.minus), &mut settings),
            Click::Nothing
        );
        for _ in 0..40 {
            menu.click(layout, centre(d.plus), &mut settings);
        }
        assert_eq!(settings.hud(HudKind::Fps).scale, 3.0);
        assert_eq!(
            menu.click(layout, centre(d.plus), &mut settings),
            Click::Nothing
        );
        assert_eq!(
            menu.click(layout, centre(g.edit), &mut settings),
            Click::EditHud
        );
        assert!(menu.editing && !menu.open);
        let cards = [(HudKind::Fps, [10.0, 10.0, 50.0, 26.0])];
        menu.press((20.0, 15.0), &cards);
        assert_eq!(menu.dragging(), Some(HudKind::Fps));
        assert!(menu.moved(layout, (120.0, 65.0), &mut settings));
        let hud = settings.hud(HudKind::Fps);
        assert_eq!((hud.x, hud.y), (110.0 / layout.width, 60.0 / layout.height));
        assert!(menu.release());
        assert!(menu.scroll((20.0, 15.0), -1, &cards, &mut settings));
        assert!((settings.hud(HudKind::Fps).scale - 2.9).abs() < 1e-5);
        menu.toggle();
        assert_eq!(menu.selected_hud(), Some(HudKind::Fps));
        assert!(menu.open && !menu.editing);
    }

    #[test]
    fn preset_picker_only_changes_presentation_and_packs_is_a_real_action() {
        let layout = Layout::new((640, 480), 1.0, 2);
        let mut settings = Settings::default();
        settings.toggles.toggle_sprint = true;
        settings.hud_mut(HudKind::Ping).scale = 1.5;
        settings.toggle_favorite("hud_ping");
        let original = settings.clone();
        let mut menu = Menu::default();
        menu.toggle();
        let g = menu.geometry(layout, &settings);
        assert_eq!(
            menu.click(layout, centre(g.presets[1].1), &mut settings),
            Click::Changed
        );
        assert_eq!(settings.menu_preset, MenuPreset::Bob);
        let mut comparison = settings.clone();
        comparison.menu_preset = MenuPreset::Competitive;
        assert_eq!(comparison, original);
        assert_eq!(
            menu.click(layout, centre(g.presets[1].1), &mut settings),
            Click::Nothing
        );
        assert_eq!(
            menu.click(layout, centre(g.presets[0].1), &mut settings),
            Click::Changed
        );
        assert_eq!(settings, original);
        assert_eq!(
            menu.click(layout, centre(g.packs), &mut settings),
            Click::ResourcePacks
        );
        assert!(!menu.active());
        assert_eq!(settings, original);
        menu.toggle();
        assert_eq!(
            menu.click(layout, centre(g.done), &mut settings),
            Click::Close
        );
        menu.toggle();
        assert_eq!(menu.click(layout, (0.0, 0.0), &mut settings), Click::Close);
    }

    #[test]
    fn search_and_scroll_stay_bounded_and_settings_ignore_search_typing() {
        let layout = Layout::new((640, 480), 1.0, 2);
        let mut menu = Menu::default();
        let settings = Settings::default();
        let none = ModifiersState::empty();
        assert!(!menu.key(KeyCode::KeyZ, Some("z"), none));
        menu.toggle();
        menu.key(KeyCode::KeyZ, Some("Zo"), none);
        assert_eq!(
            shown(Category::All, &menu.query, &settings),
            [Entry::Zoom, Entry::SmoothZoom]
        );
        menu.key(KeyCode::Backspace, None, none);
        assert_eq!(menu.query, "Z");
        menu.query = "smooth zoom".into();
        menu.key(KeyCode::Backspace, None, ModifiersState::ALT);
        assert_eq!(menu.query, "smooth ");
        menu.key(KeyCode::Backspace, None, ModifiersState::SUPER);
        assert!(menu.query.is_empty());
        assert!(!menu.key(KeyCode::KeyA, Some("a"), ModifiersState::SUPER));
        menu.key(KeyCode::KeyZ, Some(&"z".repeat(100)), none);
        assert_eq!(menu.query.len(), 24);
        menu.key(KeyCode::Escape, None, none);
        let g = menu.geometry(layout, &settings);
        menu.wheel(layout, -99, &settings);
        assert_eq!(menu.scroll, g.rows - g.visible);
        assert!(
            menu.geometry(layout, &settings)
                .cards
                .iter()
                .any(|(e, _)| *e == Entry::MetalHud)
        );
        menu.wheel(layout, 99, &settings);
        assert_eq!(menu.scroll, 0);
        menu.selected = Some(Entry::Zoom);
        menu.key(KeyCode::KeyA, Some("a"), none);
        menu.wheel(layout, -99, &settings);
        assert!(menu.query.is_empty());
        assert_eq!(menu.scroll, 0);
    }

    #[test]
    fn closing_animation_and_editor_scale_behavior_remain_functional() {
        let mut settings = Settings::default();
        let mut menu = Menu::default();
        menu.toggle();
        menu.step(0.05, &settings);
        assert!(menu.shown > 0.0 && menu.shown < 1.0);
        for _ in 0..10 {
            menu.step(0.05, &settings);
        }
        assert_eq!(menu.shown, 1.0);
        let sprint = entries()
            .iter()
            .position(|&e| e == Entry::ToggleSprint)
            .unwrap();
        assert_eq!(menu.knobs[sprint], 0.0);
        settings.toggles.toggle_sprint = true;
        menu.step(0.04, &settings);
        assert!(menu.knobs[sprint] > 0.0 && menu.knobs[sprint] < 1.0);
        menu.close();
        menu.step(0.05, &settings);
        assert!(!menu.active() && menu.visible());
        for _ in 0..10 {
            menu.step(0.05, &settings);
        }
        assert!(!menu.visible());
        let cards = [(HudKind::Fps, [10.0, 10.0, 60.0, 26.0])];
        menu.editing = true;
        assert!(!menu.scroll((200.0, 15.0), 1, &cards, &mut settings));
        assert!(menu.scroll((20.0, 15.0), -40, &cards, &mut settings));
        assert_eq!(settings.hud(HudKind::Fps).scale, 0.5);
        assert!(!menu.scroll((20.0, 15.0), -1, &cards, &mut settings));
        menu.scroll((20.0, 15.0), 99, &cards, &mut settings);
        assert_eq!(settings.hud(HudKind::Fps).scale, 3.0);
    }
}
