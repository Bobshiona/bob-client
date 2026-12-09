//! The game menu Escape opens in a world (`GuiIngameMenu`) and the video
//! and controls settings behind it: FOV, sensitivity and render distance
//! sliders, GUI scale, view bobbing and fullscreen. Settings apply as they
//! change and are saved by the caller.
//!
//! Two looks, switched by the "Vanilla Menu" setting: liquid-glass sheets,
//! or vanilla's own screens from widgets.png. The vanilla game menu is
//! `GuiIngameMenu` (`axp`) button for button; Achievements, Statistics and
//! Open to LAN show disabled, as this client has none of those screens. Its
//! options page lays this client's settings out on `GuiOptions`' grid.
use crate::{
    glass::Panel,
    hud::button_widget,
    menu::{button, ease, fade, switch},
    packs_screen,
    settings::{Settings, Video},
    sysfont::Weight,
    ui::WIDGETS,
    ui::{Canvas, Layout},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Closed,
    Menu,
    Settings,
    /// `GuiScreenResourcePacks`.
    Packs,
    /// `GuiScreenOptionsSounds`.
    Sounds,
    /// `GuiCustomizeSkin`.
    Skin,
    /// `GuiControls`.
    Controls,
    /// `GuiScreenChatOptions`.
    Chat,
    /// `GuiVideoSettings`.
    Video,
    /// `GuiStats`, General list.
    Stats,
}

/// What a click asked the app to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Resume,
    Mods,
    /// Disconnect (launcher sessions) or quit.
    Leave,
    /// A setting changed: apply and save.
    Changed,
    /// The pack stack changed on Done: save and reload resources.
    Packs,
    /// A skin part was toggled: save and tell the server (C15).
    SkinParts,
    /// Chat visibility or colours changed: save and tell the server (C15).
    ChatSettings,
    /// Open Resource Pack Folder.
    OpenFolder,
    /// Statistics opened: request them from the server (C16 action 1).
    Stats,
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slider {
    Fov,
    Sensitivity,
    Distance,
    /// Render scale: the world's resolution, 50 to 100%.
    Scale,
    /// `gammaSetting`, Moody to Bright.
    Gamma,
    /// `mipmapLevels`, OFF to 4.
    Mipmaps,
}

impl Slider {
    /// Position along the track, 0 to 1.
    fn get(self, video: &Video) -> f32 {
        match self {
            Slider::Fov => (video.fov - 30.0) / 80.0,
            Slider::Sensitivity => video.sensitivity,
            Slider::Distance => {
                f32::from(video.render_distance.saturating_sub(2))
                    / f32::from(crate::settings::MAX_RENDER_DISTANCE - 2)
            }
            Slider::Scale => f32::from(video.render_scale.saturating_sub(50)) / 50.0,
            Slider::Gamma => video.gamma,
            Slider::Mipmaps => f32::from(video.mipmaps) / 4.0,
        }
    }

    fn set(self, video: &mut Video, t: f32) {
        let t = t.clamp(0.0, 1.0);
        match self {
            Slider::Fov => video.fov = (30.0 + t * 80.0).round(),
            Slider::Sensitivity => video.sensitivity = (t * 200.0).round() / 200.0,
            Slider::Distance => {
                let span = f32::from(crate::settings::MAX_RENDER_DISTANCE - 2);
                video.render_distance = (2.0 + t * span).round() as u8;
            }
            Slider::Scale => {
                video.render_scale = crate::upscale::percent(50.0 + f64::from(t) * 50.0);
            }
            // GameSettings.Options.GAMMA: continuous, no step.
            Slider::Gamma => video.gamma = t,
            // MIPMAP_LEVELS: whole levels.
            Slider::Mipmaps => video.mipmaps = (t * 4.0).round() as u8,
        }
    }

    /// The slider's text, as `GameSettings.getKeyBinding` words it.
    fn label(self, video: &Video, translate: &dyn Fn(&str) -> String) -> String {
        match self {
            Slider::Fov => {
                let fov = video.fov.round() as i32;
                let value = match fov {
                    70 => translate("options.fov.min"),
                    110 => translate("options.fov.max"),
                    _ => fov.to_string(),
                };
                format!("{}: {value}", translate("options.fov"))
            }
            Slider::Sensitivity => {
                let value = match video.sensitivity {
                    s if s <= 0.0 => translate("options.sensitivity.min"),
                    s if s >= 1.0 => translate("options.sensitivity.max"),
                    s => format!("{}%", (s * 200.0).round() as i32),
                };
                format!("{}: {value}", translate("options.sensitivity"))
            }
            Slider::Distance => format!(
                "{}: {} chunks",
                translate("options.renderDistance"),
                video.render_distance
            ),
            Slider::Scale => format!("Render Scale: {}%", video.render_scale),
            Slider::Gamma => {
                let value = match video.gamma {
                    g if g <= 0.0 => translate("options.gamma.min"),
                    g if g >= 1.0 => translate("options.gamma.max"),
                    g => format!("+{}%", (g * 100.0) as i32),
                };
                format!("{}: {value}", translate("options.gamma"))
            }
            Slider::Mipmaps => {
                let value = match video.mipmaps {
                    0 => translate("options.off"),
                    n => n.to_string(),
                };
                format!("{}: {value}", translate("options.mipmapLevels"))
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Resume,
    Settings,
    Mods,
    Leave,
    Slider(Slider),
    GuiScale,
    Bobbing,
    Fullscreen,
    WindowSize,
    Vsync,
    /// Graphics: Fancy / Fast.
    Graphics,
    /// Glass or vanilla menus.
    MenuStyle,
    /// Resource Packs...
    ResourcePacks,
    /// Music & Sounds...
    Sounds,
    /// A `SoundCategory` level slider (`GuiScreenOptionsSounds.Button`).
    Volume(u8),
    /// Skin Customization...
    SkinCustomization,
    /// Controls...
    Controls,
    /// Chat Settings...
    ChatSettings,
    /// Video Settings...
    VideoSettings,
    /// Clouds: Fast / OFF.
    Clouds,
    /// Particles: All / Decreased / Minimal.
    Particles,
    /// Max Framerate (this client's frame cap steps).
    FpsLimit,
    /// Bob's two frames in flight, only available with Unlimited framerate.
    MaxFps,
    /// Entity Shadows: ON / OFF.
    EntityShadows,
    /// Fog Culling: ON / OFF.
    FogCulling,
    /// Statistics on the game menu.
    Stats,
    /// GuiStats' General tab: the only list this client draws.
    StatsGeneral,
    /// One of `GuiScreenChatOptions`' ten, by index in `CHAT_OPTIONS`.
    ChatOption(u8),
    /// An `EnumPlayerModelParts` toggle, by bit.
    SkinPart(u8),
    /// A vanilla button this client has nothing behind (translation key).
    Inert(&'static str),
    Done,
}

#[derive(Debug)]
struct Geometry {
    sheet: [f32; 4],
    targets: Vec<(Target, [f32; 4])>,
    /// The glass sheet's column left edges (labels start there).
    columns: Vec<f32>,
}

impl Geometry {
    /// Where a glass row's label starts: its column's left edge plus padding.
    fn label_x(&self, rect: [f32; 4]) -> f32 {
        self.columns
            .iter()
            .copied()
            .filter(|&x| x <= rect[0])
            .fold(self.sheet[0], f32::max)
            + PAD
    }
}

/// `GuiStats`' rows: the General list's slot height and length.
const STAT_SLOT: f32 = 10.0;
const STAT_ROWS: f32 = crate::stats::GENERAL.len() as f32;
/// `GuiScreen`'s searching dots, a frame each 150 ms.
const SEARCHING: [&str; 7] = [
    "oooooo", "Oooooo", "oOoooo", "ooOooo", "oooOoo", "ooooOo", "oooooO",
];

/// `GuiVideoSettings`' options this client has, in its order.
// GuiVideoSettings (ayb), verified against the owned 1.8.9 jar. Native
// extensions follow its options, except Max FPS directly follows its frame cap.
const VIDEO_ROWS: [Target; 20] = [
    Target::Graphics,
    Target::Slider(Slider::Distance),
    Target::Inert("options.ao"),
    Target::FpsLimit,
    Target::MaxFps,
    Target::Inert("options.anaglyph"),
    Target::Bobbing,
    Target::GuiScale,
    Target::Slider(Slider::Gamma),
    Target::Clouds,
    Target::Particles,
    Target::Fullscreen,
    Target::Vsync,
    Target::Slider(Slider::Mipmaps),
    Target::Inert("options.blockAlternatives"),
    Target::Inert("options.vbo"),
    Target::EntityShadows,
    Target::FogCulling,
    Target::Slider(Slider::Scale),
    Target::WindowSize,
];

/// Disabled native extensions use the same rule for painting and input.
fn target_enabled(target: Target, settings: &Settings) -> bool {
    !matches!(target, Target::Inert(_))
        && (target != Target::MaxFps || settings.toggles.fps_limit == u32::MAX)
}

const BUTTON_H: f32 = 20.0;
const ROW_H: f32 = 22.0;
const PAD: f32 = 12.0;
const TITLE: f32 = 9.5;
const BODY: f32 = 7.5;
const WHITE: u32 = 0xFFF7_F8FA;
const LABEL: u32 = 0xFFE6_E9EF;
const TRACK: f32 = 120.0;

fn centred(layout: Layout, width: f32, height: f32) -> [f32; 4] {
    let x0 = ((layout.width - width) / 2.0).floor().max(0.0);
    let y0 = ((layout.height - height) / 2.0).floor().max(0.0);
    [x0, y0, x0 + width, y0 + height]
}

/// `GuiScreen` sizes are whole GUI pixels.
fn gui_size(layout: Layout) -> (i32, i32) {
    (layout.width as i32, layout.height as i32)
}

fn vanilla_geometry(page: Page, layout: Layout) -> Geometry {
    let (w, h) = gui_size(layout);
    let rect =
        |x: i32, y: i32, width: i32| [x as f32, y as f32, (x + width) as f32, (y + 20) as f32];
    let mut targets = Vec::new();
    match page {
        Page::Settings => {
            // GuiOptions.initGui: FOV and the server-owned difficulty
            // at height/6 - 12, then the sub-screens two by two from
            // height/6 + 42; screens this client lacks are disabled.
            let (left, right) = (w / 2 - 155, w / 2 + 5);
            targets.push((Target::Slider(Slider::Fov), rect(left, h / 6 - 12, 150)));
            targets.push((
                Target::Inert("options.difficulty"),
                rect(right, h / 6 - 12, 150),
            ));
            let pairs = [
                (
                    Target::SkinCustomization,
                    Target::Inert("Super Secret Settings..."),
                ),
                (Target::Sounds, Target::Inert("options.stream")),
                (Target::VideoSettings, Target::Controls),
                (Target::Inert("options.language"), Target::ChatSettings),
                (Target::ResourcePacks, Target::Inert("options.snooper.view")),
            ];
            for (row, (a, b)) in pairs.into_iter().enumerate() {
                let y = h / 6 + 42 + 24 * row as i32;
                targets.push((a, rect(left, y, 150)));
                targets.push((b, rect(right, y, 150)));
            }
            targets.push((Target::Done, rect(w / 2 - 100, h / 6 + 168, 200)));
        }
        Page::Video => return vanilla_video_geometry(layout, 0),
        Page::Chat => {
            // GuiScreenChatOptions: ten options two by two, Done below.
            for option in 0..10u8 {
                let i = i32::from(option);
                targets.push((
                    Target::ChatOption(option),
                    rect(w / 2 - 155 + i % 2 * 160, h / 6 + 24 * (i >> 1), 150),
                ));
            }
            targets.push((Target::Done, rect(w / 2 - 100, h / 6 + 120, 200)));
        }
        Page::Skin => {
            // GuiCustomizeSkin: the seven parts two by two, Done below.
            for part in 0..7u8 {
                let i = i32::from(part);
                targets.push((
                    Target::SkinPart(part),
                    rect(w / 2 - 155 + i % 2 * 160, h / 6 + 24 * (i >> 1), 150),
                ));
            }
            targets.push((Target::Done, rect(w / 2 - 100, h / 6 + 24 * 4, 200)));
        }
        Page::Sounds => {
            // GuiScreenOptionsSounds: Master across both columns, then the
            // other categories two by two.
            targets.push((Target::Volume(0), rect(w / 2 - 155, h / 6 - 12, 310)));
            for category in 1..9u8 {
                let i = i32::from(category) + 1;
                targets.push((
                    Target::Volume(category),
                    rect(w / 2 - 155 + i % 2 * 160, h / 6 - 12 + 24 * (i >> 1), 150),
                ));
            }
            targets.push((Target::Done, rect(w / 2 - 100, h / 6 + 168, 200)));
        }
        Page::Stats => {
            // GuiStats.initButtons: Done, then the four tabs above it.
            targets.push((Target::Done, rect(w / 2 + 4, h - 28, 150)));
            targets.push((Target::StatsGeneral, rect(w / 2 - 160, h - 52, 80)));
            targets.push((
                Target::Inert("stat.blocksButton"),
                rect(w / 2 - 80, h - 52, 80),
            ));
            targets.push((Target::Inert("stat.itemsButton"), rect(w / 2, h - 52, 80)));
            targets.push((
                Target::Inert("stat.mobsButton"),
                rect(w / 2 + 80, h - 52, 80),
            ));
        }
        _ => {
            // GuiIngameMenu.initGui, with its -16 offset.
            let (left, right, top) = (w / 2 - 100, w / 2 + 2, h / 4 - 16);
            targets.push((Target::Resume, rect(left, top + 24, 200)));
            targets.push((Target::Inert("gui.achievements"), rect(left, top + 48, 98)));
            targets.push((Target::Stats, rect(right, top + 48, 98)));
            targets.push((Target::Settings, rect(left, top + 96, 98)));
            targets.push((Target::Inert("menu.shareToLan"), rect(right, top + 96, 98)));
            targets.push((Target::Leave, rect(left, top + 120, 200)));
        }
    }
    Geometry {
        sheet: [0.0, 0.0, w as f32, h as f32],
        targets,
        columns: vec![0.0],
    }
}

fn video_visible_rows(layout: Layout) -> usize {
    (((gui_size(layout).1 - 68).max(25)) / 25) as usize
}

fn vanilla_video_geometry(layout: Layout, scroll: usize) -> Geometry {
    let (w, h) = gui_size(layout);
    let rows = video_visible_rows(layout);
    let first = scroll.min(VIDEO_ROWS.len().div_ceil(2).saturating_sub(rows));
    let mut targets = Vec::new();
    for (i, target) in VIDEO_ROWS
        .iter()
        .copied()
        .enumerate()
        .skip(first * 2)
        .take(rows * 2)
    {
        let row = i / 2 - first;
        let x = w / 2 - 155 + (i % 2) as i32 * 160;
        let y = 36 + row as i32 * 25;
        targets.push((
            target,
            [x as f32, y as f32, (x + 150) as f32, (y + 20) as f32],
        ));
    }
    let x = w / 2 - 100;
    targets.push((
        Target::Done,
        [x as f32, (h - 27) as f32, (x + 200) as f32, (h - 7) as f32],
    ));
    Geometry {
        sheet: [0.0, 0.0, w as f32, h as f32],
        targets,
        columns: vec![0.0],
    }
}

fn geometry(page: Page, layout: Layout, vanilla: bool) -> Geometry {
    if vanilla || page == Page::Stats {
        return vanilla_geometry(page, layout);
    }
    match page {
        Page::Settings | Page::Sounds | Page::Skin | Page::Chat | Page::Video => {
            let rows: Vec<Target> = if page == Page::Sounds {
                (0..9).map(Target::Volume).collect()
            } else if page == Page::Chat {
                (0..10).map(Target::ChatOption).collect()
            } else if page == Page::Skin {
                (0..7).map(Target::SkinPart).collect()
            } else if page == Page::Video {
                VIDEO_ROWS.to_vec()
            } else {
                vec![
                    Target::Slider(Slider::Fov),
                    Target::Slider(Slider::Sensitivity),
                    Target::MenuStyle,
                    Target::VideoSettings,
                ]
            };
            // Rows tighten (never below the GUI-scale picker's 18) to fit short
            // windows; each control stays centred in its row. A list that still
            // does not fit splits into additional columns on a wider sheet.
            let fixed = 34.0 + 8.0 + BUTTON_H + PAD;
            let room = layout.height - 4.0 - fixed;
            let fitting = (room / 18.0).floor().max(1.0) as usize;
            let columns = rows.len().div_ceil(fitting);
            let per_column = rows.len().div_ceil(columns);
            let width = if columns > 1 { 560.0f32 } else { 300.0 }.min(layout.width - 8.0);
            let row_h = ROW_H.min(room / per_column as f32).max(18.0);
            let inset = (ROW_H - row_h) / 2.0;
            let height = fixed + per_column as f32 * row_h;
            let sheet = centred(layout, width, height);
            let column_w = (width - PAD * (columns as f32 - 1.0)) / columns as f32;
            let track = TRACK.min((column_w - 2.0 * PAD).max(18.0));
            let choice = 70.0f32.min((column_w - 2.0 * PAD).max(18.0));
            let lefts: Vec<f32> = (0..columns)
                .map(|c| sheet[0] + c as f32 * (column_w + PAD))
                .collect();
            let mut targets = Vec::new();
            for (index, target) in rows.into_iter().enumerate() {
                let (column, row) = (index / per_column, index % per_column);
                let right = lefts[column] + column_w;
                let y = sheet[1] + 34.0 + row as f32 * row_h;
                let y = y - inset;
                let rect = match target {
                    Target::Slider(_) | Target::Volume(_) => {
                        [right - PAD - track, y + 4.0, right - PAD, y + 18.0]
                    }
                    Target::ChatOption(option) if chat_slider(option) => {
                        [right - PAD - track, y + 4.0, right - PAD, y + 18.0]
                    }
                    Target::GuiScale
                    | Target::ChatOption(0)
                    | Target::VideoSettings
                    | Target::Clouds
                    | Target::Particles
                    | Target::FpsLimit => [right - PAD - choice, y + 2.0, right - PAD, y + 20.0],
                    _ => [right - PAD - 18.0, y + 5.0, right - PAD, y + 16.0],
                };
                targets.push((target, rect));
            }
            let bottom = sheet[3] - PAD - BUTTON_H;
            let mid = (sheet[0] + sheet[2]) / 2.0;
            if page != Page::Settings {
                targets.push((
                    Target::Done,
                    [mid - 60.0, bottom, mid + 60.0, bottom + BUTTON_H],
                ));
            } else {
                // The sub-screens' buttons beside Done: no rows of their
                // own, so short windows still fit.
                let buttons = [
                    Target::ResourcePacks,
                    Target::Sounds,
                    Target::SkinCustomization,
                    Target::Controls,
                    Target::ChatSettings,
                    Target::Done,
                ];
                let gap = 6.0;
                let count = buttons.len() as f32;
                let each =
                    ((sheet[2] - sheet[0] - 2.0 * PAD - gap * (count - 1.0)) / count).floor();
                let left = sheet[0] + PAD;
                for (index, target) in buttons.into_iter().enumerate() {
                    let x = left + index as f32 * (each + gap);
                    targets.push((target, [x, bottom, x + each, bottom + BUTTON_H]));
                }
            }
            Geometry {
                sheet,
                targets,
                columns: lefts,
            }
        }
        _ => {
            let buttons = [
                Target::Resume,
                Target::Settings,
                Target::Mods,
                Target::Leave,
            ];
            let width = 200.0f32.min(layout.width - 8.0);
            let height = 34.0 + buttons.len() as f32 * (BUTTON_H + 6.0) - 6.0 + PAD;
            let sheet = centred(layout, width, height);
            let targets = buttons
                .into_iter()
                .enumerate()
                .map(|(index, target)| {
                    let y = sheet[1] + 34.0 + index as f32 * (BUTTON_H + 6.0);
                    (target, [sheet[0] + PAD, y, sheet[2] - PAD, y + BUTTON_H])
                })
                .collect();
            Geometry {
                sheet,
                targets,
                columns: vec![sheet[0]],
            }
        }
    }
}

fn inside(rect: [f32; 4], (x, y): (f32, f32)) -> bool {
    x >= rect[0] && x < rect[2] && y >= rect[1] && y < rect[3]
}

#[derive(Default)]
pub struct Pause {
    page: Page,
    video_scroll: usize,
    /// The last S37 Statistics reply; `None` while downloading.
    pub stats: Option<std::sync::Arc<Vec<(String, i32)>>>,
    /// GUI pixels the General list is scrolled.
    stats_scroll: f32,
    video_drag: bool,
    packs: Option<packs_screen::Screen>,
    controls: Option<crate::controls_screen::Screen>,
    /// A button took the last press: `GuiButton.playPressSound`.
    pub pressed: bool,
    /// Open animation, 0 to 1.
    shown: f32,
    drag: Option<Slider>,
    /// The sound level slider being dragged.
    drag_volume: Option<u8>,
    /// The chat slider being dragged.
    drag_chat: Option<u8>,
    /// The second option leaves for the launcher rather than quitting.
    pub leave_to_launcher: bool,
}

impl Pause {
    fn geometry(&self, layout: Layout, vanilla: bool) -> Geometry {
        if self.page == Page::Video && vanilla {
            vanilla_video_geometry(layout, self.video_scroll)
        } else if self.page == Page::Stats && self.stats.is_none() {
            // GuiStats adds its buttons only once the statistics arrive.
            let mut g = geometry(self.page, layout, true);
            g.targets.clear();
            g
        } else {
            geometry(self.page, layout, vanilla)
        }
    }

    pub fn active(&self) -> bool {
        self.page != Page::Closed
    }

    pub fn open(&mut self) {
        self.page = Page::Menu;
        self.shown = 0.0;
    }

    /// Straight to the settings page (validation captures).
    pub fn open_settings(&mut self) {
        self.page = Page::Settings;
        self.shown = 0.0;
    }

    /// Straight to Chat Settings (validation captures).
    pub fn open_chat_settings(&mut self) {
        self.page = Page::Chat;
        self.shown = 1.0;
    }

    /// Straight to Statistics, downloading (validation captures).
    pub fn open_stats(&mut self) {
        self.page = Page::Stats;
        self.stats = None;
        self.stats_scroll = 0.0;
        self.shown = 1.0;
    }

    /// Straight to Video Settings (validation captures).
    pub fn open_video_settings(&mut self) {
        self.page = Page::Video;
        self.shown = 1.0;
    }

    /// Straight to Controls (validation captures).
    pub fn open_controls(&mut self) {
        self.page = Page::Controls;
        self.controls = Some(Default::default());
        self.shown = 1.0;
    }

    /// Straight to Skin Customization (validation captures).
    pub fn open_skin(&mut self) {
        self.page = Page::Skin;
        self.shown = 1.0;
    }

    /// Straight to Music & Sounds (validation captures).
    pub fn open_sounds(&mut self) {
        self.page = Page::Sounds;
        self.shown = 1.0;
    }

    /// `GuiScreenResourcePacks` over the packs folder as it is now.
    pub fn open_packs(&mut self, settings: &Settings) {
        let packs = crate::packs::directory()
            .map(|folder| horizon_assets_189::packs::discover(&folder))
            .unwrap_or_default();
        self.packs = Some(packs_screen::Screen::open(packs, &settings.resource_packs));
        self.page = Page::Packs;
        self.shown = 1.0;
    }

    pub fn close(&mut self) {
        self.page = Page::Closed;
        self.drag = None;
        self.packs = None;
        self.controls = None;
    }

    /// Escape: settings back to the menu, the menu back to the game.
    pub fn back(&mut self) {
        self.drag = None;
        self.drag_volume = None;
        self.page = match self.page {
            Page::Packs | Page::Sounds | Page::Skin | Page::Controls | Page::Chat | Page::Video => {
                Page::Settings
            }
            Page::Settings | Page::Stats => Page::Menu,
            _ => Page::Closed,
        };
        if self.page != Page::Packs {
            self.packs = None;
        }
        if self.page != Page::Controls {
            self.controls = None;
        }
    }

    /// A key while the menu is up: Controls takes it when waiting for one.
    /// True when used (then it is not Escape's to close with).
    pub fn key(&mut self, key: winit::keyboard::KeyCode, settings: &mut Settings) -> bool {
        if self.page == Page::Packs
            && let Some(screen) = self.packs.as_mut()
        {
            return screen.key(key);
        }
        self.controls
            .as_mut()
            .filter(|_| self.page == Page::Controls)
            .is_some_and(|screen| screen.key(key, settings))
    }

    fn controls_press(
        &mut self,
        layout: Layout,
        mouse: (f32, f32),
        settings: &mut Settings,
    ) -> Click {
        let screen = self.controls.get_or_insert_with(Default::default);
        match screen.press(layout, mouse, settings) {
            crate::controls_screen::Action::Changed => {
                self.pressed = true;
                Click::Changed
            }
            crate::controls_screen::Action::Done => {
                self.pressed = true;
                self.controls = None;
                self.page = Page::Settings;
                Click::Nothing
            }
            crate::controls_screen::Action::Nothing => Click::Nothing,
        }
    }

    /// The wheel: only the packs lists scroll.
    pub fn scroll(&mut self, layout: Layout, mouse: (f32, f32), notches: i32) {
        if self.page == Page::Stats {
            // GuiSlot: half a slot a notch, within the list's height.
            let (_, h) = gui_size(layout);
            let most = (STAT_ROWS * STAT_SLOT + 4.0 - (h as f32 - 96.0)).max(0.0);
            self.stats_scroll =
                (self.stats_scroll - notches as f32 * STAT_SLOT / 2.0).clamp(0.0, most);
            return;
        }
        if self.page == Page::Video {
            self.release();
            let max = VIDEO_ROWS
                .len()
                .div_ceil(2)
                .saturating_sub(video_visible_rows(layout));
            self.video_scroll =
                (self.video_scroll as i64 - i64::from(notches)).clamp(0, max as i64) as usize;
        }
        if let Some(screen) = self.packs.as_mut() {
            screen.scroll(layout, mouse, notches);
        }
        if let Some(screen) = self.controls.as_mut() {
            screen.scroll(layout, notches);
        }
    }

    fn packs_press(&mut self, layout: Layout, mouse: (f32, f32), settings: &mut Settings) -> Click {
        let Some(screen) = self.packs.as_mut() else {
            self.page = Page::Settings;
            return Click::Nothing;
        };
        let action = screen.press(layout, mouse);
        self.pressed = matches!(
            action,
            packs_screen::Action::OpenFolder | packs_screen::Action::Done
        );
        match action {
            packs_screen::Action::OpenFolder => Click::OpenFolder,
            packs_screen::Action::Done => {
                let selected = std::mem::take(&mut screen.selected);
                self.packs = None;
                self.page = Page::Settings;
                // GuiScreenResourcePacks.actionPerformed: reload only when
                // the stack changed.
                if selected == settings.resource_packs {
                    Click::Nothing
                } else {
                    settings.resource_packs = selected;
                    Click::Packs
                }
            }
            packs_screen::Action::Moved | packs_screen::Action::Nothing => Click::Nothing,
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.shown = (self.shown + dt.clamp(0.0, 0.1) / 0.18).min(1.0);
    }

    pub fn press(&mut self, layout: Layout, mouse: (f32, f32), settings: &mut Settings) -> Click {
        if self.page == Page::Packs {
            return self.packs_press(layout, mouse, settings);
        }
        if self.page == Page::Controls {
            return self.controls_press(layout, mouse, settings);
        }
        let (w, h) = gui_size(layout);
        if self.page == Page::Video
            && settings.toggles.vanilla_menu
            && VIDEO_ROWS.len().div_ceil(2) > video_visible_rows(layout)
            && inside([(w - 5) as f32, 32.0, w as f32, (h - 32) as f32], mouse)
        {
            self.video_drag = true;
            return self.moved(layout, mouse, settings);
        }
        let g = self.geometry(layout, settings.toggles.vanilla_menu);
        let Some(target) = g
            .targets
            .iter()
            .find(|(_, rect)| inside(*rect, mouse))
            .map(|(target, _)| *target)
        else {
            return Click::Nothing;
        };
        self.pressed = target_enabled(target, settings);
        if !self.pressed {
            return Click::Nothing;
        }
        let video = &mut settings.video;
        match target {
            Target::Resume => {
                self.close();
                Click::Resume
            }
            Target::Settings => {
                self.page = Page::Settings;
                Click::Nothing
            }
            Target::Mods => {
                self.close();
                Click::Mods
            }
            Target::Leave => {
                self.close();
                Click::Leave
            }
            Target::Done => {
                self.page = if matches!(
                    self.page,
                    Page::Sounds | Page::Skin | Page::Chat | Page::Video
                ) {
                    Page::Settings
                } else {
                    Page::Menu
                };
                Click::Nothing
            }
            Target::Sounds => {
                self.page = Page::Sounds;
                Click::Nothing
            }
            Target::SkinCustomization => {
                self.page = Page::Skin;
                Click::Nothing
            }
            Target::ChatSettings => {
                self.page = Page::Chat;
                Click::Nothing
            }
            Target::VideoSettings => {
                self.video_scroll = 0;
                self.page = Page::Video;
                Click::Nothing
            }
            Target::Clouds => {
                video.clouds = 1 - video.clouds.min(1);
                Click::Changed
            }
            Target::Particles => {
                video.particles = (video.particles + 1) % 3;
                Click::Changed
            }
            Target::MaxFps => {
                video.max_fps = !video.max_fps;
                Click::Changed
            }
            Target::FpsLimit => {
                let limits = crate::menu::FPS_LIMITS;
                let fps = &mut settings.toggles.fps_limit;
                let at = limits.iter().position(|v| v == fps).unwrap_or(0);
                *fps = limits[(at + 1) % limits.len()];
                Click::Changed
            }
            Target::ChatOption(option) if chat_slider(option) => {
                self.drag_chat = Some(option);
                self.moved(layout, mouse, settings)
            }
            Target::ChatOption(option) => {
                let chat = &mut settings.chat;
                match option {
                    0 => chat.visibility = (chat.visibility + 1) % 3,
                    1 => chat.colors = !chat.colors,
                    2 => chat.links = !chat.links,
                    4 => chat.links_prompt = !chat.links_prompt,
                    _ => chat.reduced_debug = !chat.reduced_debug,
                }
                Click::ChatSettings
            }
            Target::Controls => {
                self.page = Page::Controls;
                self.controls = Some(Default::default());
                Click::Nothing
            }
            Target::SkinPart(part) => {
                settings.skin_parts ^= 1 << part;
                Click::SkinParts
            }
            Target::Volume(category) => {
                self.drag_volume = Some(category);
                self.moved(layout, mouse, settings)
            }
            Target::Slider(slider) => {
                self.drag = Some(slider);
                self.moved(layout, mouse, settings)
            }
            Target::GuiScale => {
                video.gui_scale = (video.gui_scale + 1) % 5;
                Click::Changed
            }
            Target::Bobbing => {
                video.view_bobbing = !video.view_bobbing;
                Click::Changed
            }
            Target::Fullscreen => {
                video.fullscreen = !video.fullscreen;
                Click::Changed
            }
            Target::Vsync => {
                settings.toggles.fps_limit = if settings.toggles.fps_limit == 0 {
                    u32::MAX
                } else {
                    0
                };
                Click::Changed
            }
            Target::WindowSize => {
                const SIZES: [[u32; 2]; 4] = [[960, 600], [1280, 720], [1600, 900], [1920, 1080]];
                let next = SIZES
                    .iter()
                    .position(|size| *size == video.window_size)
                    .map_or(0, |i| (i + 1) % SIZES.len());
                video.window_size = SIZES[next];
                Click::Changed
            }
            Target::EntityShadows => {
                video.entity_shadows = !video.entity_shadows;
                Click::Changed
            }
            Target::FogCulling => {
                video.fog_culling = !video.fog_culling;
                Click::Changed
            }
            Target::Graphics => {
                video.fancy_graphics = !video.fancy_graphics;
                Click::Changed
            }
            Target::MenuStyle => {
                settings.toggles.vanilla_menu = !settings.toggles.vanilla_menu;
                Click::Changed
            }
            Target::ResourcePacks => {
                self.open_packs(settings);
                Click::Nothing
            }
            Target::Inert(_) | Target::StatsGeneral => Click::Nothing,
            Target::Stats => {
                self.page = Page::Stats;
                self.stats_scroll = 0.0;
                Click::Stats
            }
        }
    }

    /// Dragging a slider.
    pub fn moved(&mut self, layout: Layout, mouse: (f32, f32), settings: &mut Settings) -> Click {
        if self.video_drag && self.page == Page::Video {
            let h = gui_size(layout).1 as f32;
            let max = VIDEO_ROWS
                .len()
                .div_ceil(2)
                .saturating_sub(video_visible_rows(layout));
            let t = ((mouse.1 - 32.0) / (h - 64.0).max(1.0)).clamp(0.0, 1.0);
            self.video_scroll = (t * max as f32).round() as usize;
            return Click::Nothing;
        }
        if let Some(category) = self.drag_volume {
            return self.moved_volume(layout, mouse, settings, category);
        }
        if let Some(option) = self.drag_chat {
            let vanilla = settings.toggles.vanilla_menu;
            let g = self.geometry(layout, vanilla);
            let target = Target::ChatOption(option);
            let Some(&(_, rect)) = g.targets.iter().find(|(t, _)| *t == target) else {
                return Click::Nothing;
            };
            let t = if vanilla {
                (mouse.0 - (rect[0] + 4.0)) / (rect[2] - rect[0] - 8.0)
            } else {
                (mouse.0 - rect[0]) / (rect[2] - rect[0])
            };
            let value = chat_value(&mut settings.chat, option);
            let before = *value;
            *value = t.clamp(0.0, 1.0);
            return if *value == before {
                Click::Nothing
            } else {
                Click::Changed
            };
        }
        if let Some(screen) = self.controls.as_mut().filter(|s| s.dragging) {
            return match screen.drag(layout, mouse, settings) {
                crate::controls_screen::Action::Changed => Click::Changed,
                _ => Click::Nothing,
            };
        }
        let Some(slider) = self.drag else {
            return Click::Nothing;
        };
        let vanilla = settings.toggles.vanilla_menu;
        let g = self.geometry(layout, vanilla);
        let Some(&(_, rect)) = g.targets.iter().find(|(t, _)| *t == Target::Slider(slider)) else {
            return Click::Nothing;
        };
        let before = settings.video;
        // GuiOptionSlider: the knob's 8 pixels ride inside the button.
        let t = if vanilla {
            (mouse.0 - (rect[0] + 4.0)) / (rect[2] - rect[0] - 8.0)
        } else {
            (mouse.0 - rect[0]) / (rect[2] - rect[0])
        };
        slider.set(&mut settings.video, t);
        if settings.video == before {
            Click::Nothing
        } else {
            Click::Changed
        }
    }

    /// `GuiScreenOptionsSounds.Button.mouseDragged`.
    fn moved_volume(
        &mut self,
        layout: Layout,
        mouse: (f32, f32),
        settings: &mut Settings,
        category: u8,
    ) -> Click {
        let vanilla = settings.toggles.vanilla_menu;
        let g = self.geometry(layout, vanilla);
        let target = Target::Volume(category);
        let Some(&(_, rect)) = g.targets.iter().find(|(t, _)| *t == target) else {
            return Click::Nothing;
        };
        let t = if vanilla {
            (mouse.0 - (rect[0] + 4.0)) / (rect[2] - rect[0] - 8.0)
        } else {
            (mouse.0 - rect[0]) / (rect[2] - rect[0])
        };
        let level = &mut settings.sound[usize::from(category)];
        let before = *level;
        *level = t.clamp(0.0, 1.0);
        if *level == before {
            Click::Nothing
        } else {
            Click::Changed
        }
    }

    /// True when a slider drag ended (save now).
    pub fn release(&mut self) -> bool {
        self.video_drag = false;
        let volume = self.drag_volume.take().is_some()
            | self.drag_chat.take().is_some()
            | self
                .controls
                .as_mut()
                .is_some_and(|s| std::mem::take(&mut s.dragging));
        self.drag.take().is_some() || volume
    }

    /// A quiet footer on the game menu, away from its live buttons.
    pub fn draw_review(
        &self,
        canvas: &mut Canvas<'_>,
        settings: &Settings,
        review: &crate::fight_mode::review::Summary,
    ) {
        if self.page != Page::Menu {
            return;
        }
        let Some(rect) = self.review_rect(canvas.layout, settings) else {
            return;
        };
        canvas.art_slice(
            crate::art::Slice::of(crate::art::Theme::Paper, crate::art::Skin::Plate),
            rect,
            0.25,
            1.0,
        );
        let [x, y, right, bottom] = rect;
        let ink = 0xFF272328;
        let height = bottom - y;
        let title = if review.truncated {
            "horizon.review.partial"
        } else {
            "horizon.review.title"
        };
        canvas.system_text(
            canvas.res.translate(title),
            x + 8.0,
            y + 3.0,
            6.5,
            Weight::Label,
            ink,
        );
        let label = canvas.res.translate("horizon.review.average");
        canvas.system_text(label, x + 8.0, y + 12.0, 6.0, Weight::Body, ink);
        canvas.system_text(
            &review.values[0],
            x + 63.0,
            y + 11.0,
            7.0,
            Weight::Mono,
            ink,
        );
        canvas.system_text(
            canvas.res.translate("horizon.review.ratio"),
            x + 118.0,
            y + 3.0,
            5.5,
            Weight::Body,
            ink,
        );
        canvas.system_text(
            &review.values[1],
            x + 118.0,
            y + 12.0,
            6.0,
            Weight::Mono,
            ink,
        );
        for (i, label) in ["0–99 ms", "100–199", "200–399", "400–1000"]
            .iter()
            .enumerate()
        {
            let col = x + 8.0 + i as f32 * (right - x - 16.0) / 4.0;
            canvas.system_text(label, col, y + height - 17.0, 5.5, Weight::Body, ink);
            canvas.system_text(
                &review.values[i + 2],
                col,
                y + height - 9.0,
                6.0,
                Weight::Mono,
                ink,
            );
        }
    }
    fn review_rect(&self, layout: Layout, settings: &Settings) -> Option<[f32; 4]> {
        // Same bottom edge as geometry(), without allocating its button list.
        let bottom = if settings.toggles.vanilla_menu {
            (layout.height as i32 / 4 + 124) as f32
        } else {
            let height = 34.0 + 4.0 * (BUTTON_H + 6.0) - 6.0 + PAD;
            ((layout.height - height) / 2.0).floor().max(0.0) + height - PAD
        };
        let height = (layout.height - bottom - 8.0).min(48.0);
        if height < 38.0 {
            return None;
        }
        let width = (layout.width - 16.0).min(260.0);
        let left = (layout.width - width) / 2.0;
        Some([
            left,
            layout.height - height - 4.0,
            left + width,
            layout.height - 4.0,
        ])
    }

    pub fn draw(&self, canvas: &mut Canvas<'_>, settings: &Settings, mouse: (f32, f32)) {
        if !self.active() {
            return;
        }
        canvas.overlay();
        if let Some(screen) = self.packs.as_ref().filter(|_| self.page == Page::Packs) {
            screen.draw(canvas, mouse);
            return;
        }
        if let Some(screen) = self
            .controls
            .as_ref()
            .filter(|_| self.page == Page::Controls)
        {
            screen.draw(canvas, settings, mouse);
            return;
        }
        if settings.toggles.vanilla_menu || self.page == Page::Stats {
            self.draw_vanilla(canvas, settings, mouse);
            return;
        }
        let e = ease(self.shown);
        let (w, h) = (canvas.layout.width, canvas.layout.height);
        canvas.rect(0.0, 0.0, w, h, fade(0x5000_0000, e));
        let g = geometry(self.page, canvas.layout, false);
        let mut sheet = Panel::new(g.sheet[0], g.sheet[1], g.sheet[2], g.sheet[3]);
        sheet.radius = 14.0;
        sheet.shadow = 0.4;
        sheet.tint = [0.05, 0.06, 0.08, 0.46];
        sheet.opacity = e;
        canvas.glass(sheet);
        let res = canvas.res;
        let translate = |key: &str| res.translate(key).to_owned();
        let title = match self.page {
            Page::Settings => translate("options.title"),
            Page::Sounds => translate("options.sounds.title"),
            Page::Skin => translate("options.skinCustomisation.title"),
            Page::Chat => translate("options.chat.title"),
            Page::Video => translate("options.videoTitle"),
            _ => translate("menu.game"),
        };
        canvas.system_text(
            &title,
            g.sheet[0] + PAD,
            g.sheet[1] + 10.0,
            TITLE,
            Weight::Semibold,
            fade(WHITE, e),
        );
        let video = &settings.video;
        for &(target, rect) in &g.targets {
            let hover = inside(rect, mouse);
            match target {
                Target::Resume => button(
                    canvas,
                    rect,
                    &translate("menu.returnToGame"),
                    hover,
                    true,
                    e,
                ),
                Target::Settings => {
                    button(canvas, rect, &translate("menu.options"), hover, false, e)
                }
                Target::Mods => button(canvas, rect, "Mods", hover, false, e),
                // The statistics screen always draws the vanilla way.
                Target::Stats | Target::StatsGeneral => {
                    button(canvas, rect, &translate("gui.stats"), hover, false, e)
                }
                Target::Leave => {
                    let label = if self.leave_to_launcher {
                        translate("menu.disconnect")
                    } else {
                        translate("menu.quit")
                    };
                    button(canvas, rect, &label, hover, false, e);
                }
                Target::Done => button(canvas, rect, &translate("gui.done"), hover, true, e),
                Target::Slider(slider) => {
                    let label = slider.label(video, &translate);
                    glass_slider(
                        canvas,
                        g.label_x(rect) - PAD,
                        rect,
                        &label,
                        slider.get(video),
                        e,
                    );
                }
                Target::Volume(category) => {
                    let label = volume_label(settings, category, &translate);
                    let level = settings.sound[usize::from(category)];
                    glass_slider(canvas, g.label_x(rect) - PAD, rect, &label, level, e);
                }
                Target::Sounds => button(canvas, rect, "Sounds", hover, false, e),
                Target::SkinCustomization => button(canvas, rect, "Skin", hover, false, e),
                Target::Controls => button(canvas, rect, "Keys", hover, false, e),
                Target::ChatSettings => button(canvas, rect, "Chat", hover, false, e),
                Target::ChatOption(option) => {
                    let label = chat_label(&settings.chat, option, &translate);
                    let chat = settings.chat;
                    if chat_slider(option) {
                        let value = *chat_value(&mut settings.chat.clone(), option);
                        glass_slider(canvas, g.label_x(rect) - PAD, rect, &label, value, e);
                    } else if option == 0 {
                        let (name, value) = label.split_once(": ").unwrap_or((&label, ""));
                        row_label(canvas, g.label_x(rect), rect, name, e);
                        button(canvas, rect, value, hover, false, e);
                    } else {
                        let name = label.split_once(": ").map_or(label.as_str(), |(n, _)| n);
                        row_label(canvas, g.label_x(rect), rect, name, e);
                        let on = match option {
                            1 => chat.colors,
                            2 => chat.links,
                            4 => chat.links_prompt,
                            _ => chat.reduced_debug,
                        };
                        switch(
                            canvas,
                            rect[0],
                            rect[1],
                            if on { 1.0 } else { 0.0 },
                            if target_enabled(target, settings) {
                                e
                            } else {
                                e * 0.45
                            },
                        );
                    }
                }
                Target::SkinPart(part) => {
                    let label = translate(&format!(
                        "options.modelPart.{}",
                        SKIN_PARTS[usize::from(part)]
                    ));
                    row_label(canvas, g.label_x(rect), rect, &label, e);
                    let on = settings.skin_parts & (1 << part) != 0;
                    switch(
                        canvas,
                        rect[0],
                        rect[1],
                        if on { 1.0 } else { 0.0 },
                        if target_enabled(target, settings) {
                            e
                        } else {
                            e * 0.45
                        },
                    );
                }
                Target::GuiScale => {
                    row_label(
                        canvas,
                        g.label_x(rect),
                        rect,
                        &translate("options.guiScale"),
                        e,
                    );
                    let value = match video.gui_scale {
                        0 => translate("options.guiScale.auto"),
                        1 => translate("options.guiScale.small"),
                        2 => translate("options.guiScale.normal"),
                        3 => translate("options.guiScale.large"),
                        _ => "Huge".to_owned(),
                    };
                    button(canvas, rect, &value, hover, false, e);
                }
                Target::Bobbing
                | Target::MaxFps
                | Target::Fullscreen
                | Target::Vsync
                | Target::Graphics
                | Target::MenuStyle
                | Target::EntityShadows
                | Target::FogCulling => {
                    let (label, on) = match target {
                        Target::Bobbing => (translate("options.viewBobbing"), video.view_bobbing),
                        Target::MaxFps => (translate("horizon.options.maxFps"), video.max_fps),
                        Target::EntityShadows => {
                            (translate("options.entityShadows"), video.entity_shadows)
                        }
                        Target::FogCulling => {
                            (translate("horizon.options.fogCulling"), video.fog_culling)
                        }
                        Target::Fullscreen => (translate("options.fullscreen"), video.fullscreen),
                        Target::Vsync => {
                            (translate("options.vsync"), settings.toggles.fps_limit == 0)
                        }
                        Target::Graphics => (
                            format!(
                                "{}: {}",
                                translate("options.graphics"),
                                translate(if video.fancy_graphics {
                                    "options.graphics.fancy"
                                } else {
                                    "options.graphics.fast"
                                })
                            ),
                            video.fancy_graphics,
                        ),
                        _ => ("Vanilla Menu".to_owned(), settings.toggles.vanilla_menu),
                    };
                    row_label(canvas, g.label_x(rect), rect, &label, e);
                    switch(
                        canvas,
                        rect[0],
                        rect[1],
                        if on { 1.0 } else { 0.0 },
                        if target_enabled(target, settings) {
                            e
                        } else {
                            e * 0.45
                        },
                    );
                }
                Target::ResourcePacks => button(canvas, rect, "Packs", hover, false, e),
                Target::VideoSettings => {
                    row_label(
                        canvas,
                        g.label_x(rect),
                        rect,
                        &translate("options.videoTitle"),
                        e,
                    );
                    button(canvas, rect, "Open", hover, false, e);
                }
                Target::Clouds | Target::Particles | Target::FpsLimit | Target::WindowSize => {
                    let (name, value) = video_choice(target, settings, &translate);
                    row_label(canvas, g.label_x(rect), rect, &name, e);
                    button(canvas, rect, &value, hover, false, e);
                }
                Target::Inert(_) => {}
            }
        }
    }

    /// `GuiStats.drawScreen`: "Downloading" with the searching dots until
    /// the reply, then `StatsGeneral` rows in white and grey.
    fn draw_stats(&self, canvas: &mut Canvas<'_>, translate: &dyn Fn(&str) -> String) {
        let (w, h) = gui_size(canvas.layout);
        let centre = (w / 2) as f32;
        let Some(stats) = &self.stats else {
            let notice = translate("multiplayer.downloadingStats");
            canvas.centered(&notice, centre, (h / 2) as f32, 0xFFFF_FFFF, true);
            let dots = SEARCHING[(crate::models::millis() / 150 % SEARCHING.len() as u64) as usize];
            canvas.centered(dots, centre, (h / 2 + 18) as f32, 0xFFFF_FFFF, true);
            return;
        };
        let (top, bottom) = (32.0, h as f32 - 64.0);
        let left = (w / 2 - 110) as f32 + 2.0;
        for (i, (id, key, kind)) in crate::stats::GENERAL.iter().enumerate() {
            let y = top + 4.0 + i as f32 * STAT_SLOT - self.stats_scroll;
            if y < top || y + STAT_SLOT > bottom {
                continue;
            }
            let value = stats
                .iter()
                .find(|(name, _)| name == id)
                .map_or(0, |(_, v)| *v);
            let color = if i % 2 == 0 { 0xFFFF_FFFF } else { 0xFF90_9090 };
            canvas.text(&translate(key), left + 2.0, y + 1.0, color, true);
            let text = crate::stats::format(*kind, value);
            let width = canvas.res.width(&text) as f32;
            canvas.text(&text, left + 2.0 + 213.0 - width, y + 1.0, color, true);
        }
        // GuiSlot.drawScreen's scrollbar beside the list.
        let view = bottom - top;
        let most = STAT_ROWS * STAT_SLOT - (view - 4.0);
        if most > 0.0 {
            let thumb = (view * view / (STAT_ROWS * STAT_SLOT)).clamp(32.0, view - 8.0);
            let y = (self.stats_scroll * (view - thumb) / most + top).max(top);
            let x = (w / 2 + 124) as f32;
            canvas.rect(x, top, x + 6.0, bottom, 0xFF00_0000);
            canvas.rect(x, y, x + 6.0, y + thumb, 0xFF80_8080);
            canvas.rect(x, y, x + 5.0, y + thumb - 1.0, 0xFFC0_C0C0);
        }
    }

    /// `GuiIngameMenu` and `GuiOptions` as vanilla draws them: the dark
    /// default background, a white title, widgets.png buttons and sliders.
    fn draw_vanilla(&self, canvas: &mut Canvas<'_>, settings: &Settings, mouse: (f32, f32)) {
        let (w, h) = (canvas.layout.width, canvas.layout.height);
        if self.page == Page::Stats && self.stats.is_some() {
            canvas.dirt(0.0, 0.0, w, h, 64.0 / 255.0);
            canvas.dirt(0.0, 32.0, w, h - 64.0, 32.0 / 255.0);
            canvas.gradient(0.0, 32.0, w, 36.0, 0xFF00_0000, 0x0000_0000);
            canvas.gradient(0.0, h - 68.0, w, h - 64.0, 0x0000_0000, 0xFF00_0000);
        } else if self.page == Page::Video {
            // GuiSlot: the darker dirt list between two dirt bands.
            canvas.dirt(0.0, 0.0, w, h, 64.0 / 255.0);
            canvas.dirt(0.0, 32.0, w, h - 32.0, 32.0 / 255.0);
            canvas.gradient(0.0, 32.0, w, 36.0, 0xFF00_0000, 0x0000_0000);
            canvas.gradient(0.0, h - 36.0, w, h - 32.0, 0x0000_0000, 0xFF00_0000);
        } else {
            canvas.gradient(0.0, 0.0, w, h, 0xC010_1010, 0xD010_1010);
        }
        let res = canvas.res;
        let translate = |key: &str| res.translate(key).to_owned();
        let (title, title_y) = match self.page {
            Page::Settings => (translate("options.title"), 15.0),
            Page::Sounds => (translate("options.sounds.title"), 15.0),
            Page::Skin => (translate("options.skinCustomisation.title"), 20.0),
            Page::Chat => (translate("options.chat.title"), 20.0),
            Page::Video => (translate("options.videoTitle"), 5.0),
            Page::Stats => (translate("gui.stats"), 20.0),
            _ => (translate("menu.game"), 40.0),
        };
        let (gw, _) = gui_size(canvas.layout);
        // While downloading GuiStats draws only the notice and the dots.
        if self.page != Page::Stats || self.stats.is_some() {
            canvas.centered(&title, (gw / 2) as f32, title_y, 0xFFFF_FFFF, true);
        }
        let on_off = |on: bool| translate(if on { "options.on" } else { "options.off" });
        let video = &settings.video;
        let g = self.geometry(canvas.layout, true);
        if self.page == Page::Stats {
            self.draw_stats(canvas, &translate);
        }
        if self.page == Page::Video {
            let visible = video_visible_rows(canvas.layout);
            let total = VIDEO_ROWS.len().div_ceil(2);
            if total > visible {
                let (w, h) = gui_size(canvas.layout);
                let (x, top, bottom) = ((w - 4) as f32, 32.0, (h - 32) as f32);
                let track = bottom - top;
                let thumb = (track * visible as f32 / total as f32).max(8.0);
                let fraction =
                    self.video_scroll.min(total - visible) as f32 / (total - visible) as f32;
                let y = top + (track - thumb) * fraction;
                canvas.rect(x, top, x + 3.0, bottom, 0xFF00_0000);
                canvas.rect(x, y, x + 3.0, y + thumb, 0xFF80_8080);
            }
        }
        for &(target, rect) in &g.targets {
            let hover = inside(rect, mouse);
            let size = [rect[0], rect[1], rect[2] - rect[0], rect[3] - rect[1]];
            let label = match target {
                Target::Resume => translate("menu.returnToGame"),
                Target::Settings => translate("menu.options"),
                Target::Mods => "Mods".to_owned(),
                Target::Leave if self.leave_to_launcher => translate("menu.disconnect"),
                Target::Leave => translate("menu.quit"),
                Target::Done => translate("gui.done"),
                Target::Inert(key) => translate(key),
                Target::Stats => translate("gui.stats"),
                Target::StatsGeneral => translate("stat.generalButton"),
                Target::GuiScale => {
                    let value = match video.gui_scale {
                        0 => translate("options.guiScale.auto"),
                        1 => translate("options.guiScale.small"),
                        2 => translate("options.guiScale.normal"),
                        3 => translate("options.guiScale.large"),
                        _ => "Huge".to_owned(),
                    };
                    format!("{}: {value}", translate("options.guiScale"))
                }
                Target::Bobbing => format!(
                    "{}: {}",
                    translate("options.viewBobbing"),
                    on_off(video.view_bobbing)
                ),
                Target::Fullscreen => format!(
                    "{}: {}",
                    translate("options.fullscreen"),
                    on_off(video.fullscreen)
                ),
                Target::Vsync => format!(
                    "{}: {}",
                    translate("options.vsync"),
                    on_off(settings.toggles.fps_limit == 0)
                ),
                Target::MaxFps => format!(
                    "{}: {}",
                    translate("horizon.options.maxFps"),
                    on_off(video.max_fps)
                ),
                Target::EntityShadows => format!(
                    "{}: {}",
                    translate("options.entityShadows"),
                    on_off(video.entity_shadows)
                ),
                Target::FogCulling => format!(
                    "{}: {}",
                    translate("horizon.options.fogCulling"),
                    on_off(video.fog_culling)
                ),
                Target::Graphics => format!(
                    "{}: {}",
                    translate("options.graphics"),
                    translate(if video.fancy_graphics {
                        "options.graphics.fancy"
                    } else {
                        "options.graphics.fast"
                    })
                ),
                Target::MenuStyle => "Menu Style: Vanilla".to_owned(),
                Target::ResourcePacks => translate("options.resourcepack"),
                Target::VideoSettings => translate("options.video"),
                Target::Clouds | Target::Particles | Target::FpsLimit | Target::WindowSize => {
                    let (name, value) = video_choice(target, settings, &translate);
                    format!("{name}: {value}")
                }
                Target::Slider(slider) => {
                    let text = slider.label(video, &translate);
                    vanilla_slider(canvas, size, slider.get(video), &text, hover);
                    continue;
                }
                Target::Volume(category) => {
                    let text = volume_label(settings, category, &translate);
                    let level = settings.sound[usize::from(category)];
                    vanilla_slider(canvas, size, level, &text, hover);
                    continue;
                }
                Target::Sounds => translate("options.sounds"),
                Target::SkinCustomization => translate("options.skinCustomisation"),
                Target::Controls => translate("options.controls"),
                Target::ChatSettings => {
                    translate("options.chat.title")
                        .trim_end_matches('.')
                        .to_owned()
                        + "..."
                }
                Target::ChatOption(option) if chat_slider(option) => {
                    let text = chat_label(&settings.chat, option, &translate);
                    let value = *chat_value(&mut settings.chat.clone(), option);
                    vanilla_slider(canvas, size, value, &text, hover);
                    continue;
                }
                Target::ChatOption(option) => chat_label(&settings.chat, option, &translate),
                Target::SkinPart(part) => format!(
                    "{}: {}",
                    translate(&format!(
                        "options.modelPart.{}",
                        SKIN_PARTS[usize::from(part)]
                    )),
                    on_off(settings.skin_parts & (1 << part) != 0)
                ),
            };
            let enabled = target_enabled(target, settings);
            button_widget(canvas, &label, size, enabled, hover && enabled);
        }
    }
}

/// A liquid-glass slider row: its label, the track, the filled part and
/// the knob.
fn glass_slider(
    canvas: &mut Canvas<'_>,
    sheet_x: f32,
    rect: [f32; 4],
    label: &str,
    value: f32,
    e: f32,
) {
    row_label(canvas, sheet_x + PAD, rect, label, e);
    let mut track = Panel::new(rect[0], rect[1] + 4.0, rect[2], rect[3] - 4.0);
    track.radius = 3.0;
    track.shadow = 0.0;
    track.tint = [0.42, 0.44, 0.50, 0.70];
    track.opacity = e;
    canvas.glass(track);
    let t = value.clamp(0.0, 1.0);
    let x = rect[0] + t * (rect[2] - rect[0]);
    let mut fill = Panel::new(rect[0], rect[1] + 4.0, x.max(rect[0] + 6.0), rect[3] - 4.0);
    fill.radius = 3.0;
    fill.shadow = 0.0;
    fill.tint = [0.04, 0.47, 1.0, 0.9];
    fill.opacity = e;
    canvas.glass(fill);
    let mut knob = Panel::new(x - 5.0, rect[1] - 1.0, x + 5.0, rect[3] + 1.0);
    knob.radius = 5.0;
    knob.shadow = 0.25;
    knob.highlight = 0.2;
    knob.tint = [1.0, 1.0, 1.0, 0.96];
    knob.opacity = e;
    canvas.glass(knob);
}

/// `GuiOptionSlider` from widgets.png: the disabled texture behind, the
/// knob, then the text.
fn vanilla_slider(canvas: &mut Canvas<'_>, size: [f32; 4], value: f32, text: &str, hover: bool) {
    let [x, y, width, height] = size;
    let half = (width / 2.0).floor();
    let white = [1.0; 4];
    canvas.sprite(WIDGETS, x, y, 0.0, 46.0, half, height, white);
    canvas.sprite(
        WIDGETS,
        x + half,
        y,
        200.0 - half,
        46.0,
        half,
        height,
        white,
    );
    let knob = x + (value.clamp(0.0, 1.0) * (width - 8.0)).floor();
    canvas.sprite(WIDGETS, knob, y, 0.0, 66.0, 4.0, 20.0, white);
    canvas.sprite(WIDGETS, knob + 4.0, y, 196.0, 66.0, 4.0, 20.0, white);
    let color = if hover { 0xFFFF_FFA0 } else { 0xFFE0_E0E0 };
    canvas.centered(text, x + half, y + 6.0, color, true);
}

/// `GuiScreenOptionsSounds.Button`: "Master Volume: 100%", or Off.
fn volume_label(settings: &Settings, category: u8, translate: &dyn Fn(&str) -> String) -> String {
    let name = crate::audio::CATEGORIES[usize::from(category)];
    let level = settings.sound[usize::from(category)];
    let value = if level <= 0.0 {
        translate("options.off")
    } else {
        format!("{}%", (level * 100.0) as i32)
    };
    format!("{}: {value}", translate(&format!("soundCategory.{name}")))
}

/// A Video Settings choice's name and value, as `GameSettings.getKeyBinding`
/// words them.
fn video_choice(
    target: Target,
    settings: &Settings,
    translate: &dyn Fn(&str) -> String,
) -> (String, String) {
    let video = &settings.video;
    match target {
        Target::WindowSize => (
            translate("horizon.options.windowSize"),
            format!(
                "{} x {}",
                settings.video.window_size[0], settings.video.window_size[1]
            ),
        ),
        Target::Clouds => (
            translate("options.renderClouds"),
            translate(if video.clouds == 0 {
                "options.off"
            } else {
                "options.graphics.fast"
            }),
        ),
        Target::Particles => (
            translate("options.particles"),
            translate(match video.particles {
                0 => "options.particles.all",
                1 => "options.particles.decreased",
                _ => "options.particles.minimal",
            }),
        ),
        _ => (
            translate("options.framerateLimit"),
            match settings.toggles.fps_limit {
                0 => "VSync".to_owned(),
                u32::MAX => translate("options.framerateLimit.max"),
                fps => format!("{fps} fps"),
            },
        ),
    }
}

/// `GuiScreenChatOptions`' options in order; 3, 5, 6, 7 and 8 slide.
fn chat_slider(option: u8) -> bool {
    matches!(option, 3 | 5..=8)
}

/// The value a chat slider moves.
fn chat_value(chat: &mut crate::settings::ChatOptions, option: u8) -> &mut f32 {
    match option {
        3 => &mut chat.opacity,
        5 => &mut chat.scale,
        6 => &mut chat.focused,
        7 => &mut chat.unfocused,
        _ => &mut chat.width,
    }
}

/// `GameSettings.getKeyBinding` for the chat options.
fn chat_label(
    chat: &crate::settings::ChatOptions,
    option: u8,
    translate: &dyn Fn(&str) -> String,
) -> String {
    let on_off = |on: bool| translate(if on { "options.on" } else { "options.off" });
    let named = |key: &str, value: String| format!("{}: {value}", translate(key));
    let height = |f: f32| format!("{}px", (f * 160.0 + 20.0).floor() as i32);
    match option {
        0 => named(
            "options.chat.visibility",
            translate(match chat.visibility {
                0 => "options.chat.visibility.full",
                1 => "options.chat.visibility.system",
                _ => "options.chat.visibility.hidden",
            }),
        ),
        1 => named("options.chat.color", on_off(chat.colors)),
        2 => named("options.chat.links", on_off(chat.links)),
        3 => named(
            "options.chat.opacity",
            if chat.opacity <= 0.0 {
                translate("options.off")
            } else {
                format!("{}%", (chat.opacity * 90.0 + 10.0) as i32)
            },
        ),
        4 => named("options.chat.links.prompt", on_off(chat.links_prompt)),
        5 => named(
            "options.chat.scale",
            if chat.scale <= 0.0 {
                translate("options.off")
            } else {
                format!("{}%", (chat.scale * 100.0) as i32)
            },
        ),
        6 => named("options.chat.height.focused", height(chat.focused)),
        7 => named("options.chat.height.unfocused", height(chat.unfocused)),
        8 => named("options.chat.width", format!("{}px", chat.box_width())),
        _ => named("options.reducedDebugInfo", on_off(chat.reduced_debug)),
    }
}

/// `EnumPlayerModelParts` by bit, as their translation keys name them.
const SKIN_PARTS: [&str; 7] = [
    "cape",
    "jacket",
    "left_sleeve",
    "right_sleeve",
    "left_pants_leg",
    "right_pants_leg",
    "hat",
];

fn row_label(canvas: &mut Canvas<'_>, x: f32, rect: [f32; 4], label: &str, opacity: f32) {
    let y = (rect[1] + rect[3]) / 2.0 - BODY / 2.0;
    canvas.system_text(label, x, y, BODY, Weight::Regular, fade(LABEL, opacity));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legacy_settings() -> Settings {
        let mut settings = Settings::default();
        settings.toggles.vanilla_menu = false;
        settings
    }

    fn centre(r: [f32; 4]) -> (f32, f32) {
        ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0)
    }

    fn rect(page: Page, layout: Layout, target: Target) -> [f32; 4] {
        geometry(page, layout, false)
            .targets
            .into_iter()
            .find(|(t, _)| *t == target)
            .unwrap()
            .1
    }

    #[test]
    fn review_footer_clears_buttons_at_minimum_and_large_gui_sizes() {
        let pause = Pause::default();
        for (w, h) in [(320, 240), (480, 300), (640, 400), (836, 471)] {
            let layout = Layout::new((w, h), 1.0, 1);
            for vanilla in [false, true] {
                let mut settings = Settings::default();
                settings.toggles.vanilla_menu = vanilla;
                let footer = pause.review_rect(layout, &settings).unwrap();
                assert!(footer[1] >= 0.0 && footer[3] <= layout.height);
                for (_, r) in geometry(Page::Menu, layout, vanilla).targets {
                    assert!(r[3] + 4.0 <= footer[1]);
                }
            }
        }
    }

    #[test]
    fn max_fps_requires_unlimited_and_preserves_its_saved_value() {
        let layout = Layout::new((960, 600), 1.0, 2);
        let mut pause = Pause::default();
        pause.open_video_settings();
        let mut settings = Settings::parse(
            r#"{"video":{"max_fps":true,"gamma":0.72,"mipmaps":3,"clouds":0,"particles":2},"toggles":{"fps_limit":144}}"#,
        );
        let rows = &VIDEO_ROWS;
        let cap = rows.iter().position(|t| *t == Target::FpsLimit).unwrap();
        assert_eq!(rows[cap + 1], Target::MaxFps);
        let button = pause
            .geometry(layout, true)
            .targets
            .into_iter()
            .find(|(t, _)| *t == Target::MaxFps)
            .unwrap()
            .1;
        for limit in [0, 60, 144, 360] {
            settings.toggles.fps_limit = limit;
            assert!(!target_enabled(Target::MaxFps, &settings));
            assert_eq!(
                pause.press(layout, centre(button), &mut settings),
                Click::Nothing
            );
            assert!(!pause.pressed);
            assert!(settings.video.max_fps);
        }
        settings.toggles.fps_limit = u32::MAX;
        assert!(target_enabled(Target::MaxFps, &settings));
        assert_eq!(
            pause.press(layout, centre(button), &mut settings),
            Click::Changed
        );
        assert!(!settings.video.max_fps);
        pause.press(layout, centre(button), &mut settings);
        settings.toggles.fps_limit = 144;
        let loaded = Settings::parse(&settings.to_json());
        assert!(loaded.video.max_fps);
        assert_eq!(loaded.toggles.fps_limit, 144);
        assert_eq!(loaded.video.gamma, 0.72);
        assert_eq!(loaded.video.mipmaps, 3);
        assert_eq!(loaded.video.clouds, 0);
        assert_eq!(loaded.video.particles, 2);
    }

    #[test]
    fn vanilla_video_scroll_reaches_window_size_and_disabled_slots_do_nothing() {
        let layout = Layout::new((640, 480), 1.0, 2);
        let mut settings = Settings::default();
        settings.toggles.vanilla_menu = true;
        let mut pause = Pause::default();
        pause.open_video_settings();
        let first = pause.geometry(layout, true);
        let ao = first
            .targets
            .iter()
            .find(|(t, _)| *t == Target::Inert("options.ao"))
            .unwrap()
            .1;
        let before = settings.clone();
        assert_eq!(
            pause.press(layout, centre(ao), &mut settings),
            Click::Nothing
        );
        assert_eq!(settings, before);
        pause.scroll(layout, (0.0, 0.0), -100);
        let last = pause.geometry(layout, true);
        let window = last
            .targets
            .iter()
            .find(|(t, _)| *t == Target::WindowSize)
            .unwrap()
            .1;
        for (_, r) in &last.targets {
            assert!(r[1] >= 32.0 && r[3] <= layout.height);
        }
        let done = last
            .targets
            .iter()
            .find(|(t, _)| *t == Target::Done)
            .unwrap()
            .1;
        assert!(window[3] < done[1]);
        assert_eq!(
            pause.press(layout, centre(window), &mut settings),
            Click::Changed
        );
        assert_eq!(settings.video.window_size, [1280, 720]);
        assert_eq!(
            Settings::parse(&settings.to_json()).video.window_size,
            [1280, 720]
        );
        let saved = settings.clone();
        pause.scroll(layout, (0.0, 0.0), 100);
        assert_eq!(pause.video_scroll, 0);
        pause.press(
            layout,
            (layout.width - 2.0, layout.height - 33.0),
            &mut settings,
        );
        assert!(pause.video_scroll > 0);
        pause.moved(layout, (layout.width - 2.0, 32.0), &mut settings);
        assert_eq!(pause.video_scroll, 0);
        pause.release();
        assert_eq!(settings, saved);
        // The extra Max FPS option shifts VSync onto the next scroll row.
        pause.scroll(layout, (0.0, 0.0), -1);
        let g = pause.geometry(layout, true);
        let vsync = g
            .targets
            .iter()
            .find(|(t, _)| *t == Target::Vsync)
            .unwrap()
            .1;
        assert_eq!(
            pause.press(layout, centre(vsync), &mut settings),
            Click::Changed
        );
        assert_eq!(settings.toggles.fps_limit, u32::MAX);
        assert_eq!(
            pause.press(layout, centre(vsync), &mut settings),
            Click::Changed
        );
        assert_eq!(settings.toggles.fps_limit, 0);
    }

    #[test]
    fn escape_walks_back_and_buttons_route() {
        let layout = Layout::new((1440, 900), 1.0, 2);
        let mut settings = legacy_settings();
        let mut pause = Pause::default();
        assert!(!pause.active());
        pause.open();
        let settings_button = rect(Page::Menu, layout, Target::Settings);
        assert_eq!(
            pause.press(layout, centre(settings_button), &mut settings),
            Click::Nothing
        );
        assert_eq!(pause.page, Page::Settings);
        pause.back();
        assert_eq!(pause.page, Page::Menu);
        let leave = rect(Page::Menu, layout, Target::Leave);
        assert_eq!(
            pause.press(layout, centre(leave), &mut settings),
            Click::Leave
        );
        assert!(!pause.active());
        pause.open();
        pause.back();
        assert!(!pause.active());
    }

    #[test]
    fn sliders_and_switches_change_video_settings() {
        let layout = Layout::new((1440, 900), 1.0, 2);
        let mut settings = legacy_settings();
        let mut pause = Pause {
            page: Page::Settings,
            ..Pause::default()
        };
        let fov = rect(Page::Settings, layout, Target::Slider(Slider::Fov));
        // Dragging to the far right is Quake Pro (110), the left end 30.
        assert_eq!(
            pause.press(layout, (fov[0] + 1.0, fov[1] + 2.0), &mut settings),
            Click::Changed
        );
        assert_eq!(settings.video.fov, 31.0);
        assert_eq!(
            pause.moved(layout, (fov[2] + 40.0, fov[1]), &mut settings),
            Click::Changed
        );
        assert_eq!(settings.video.fov, 110.0);
        assert!(pause.release());
        assert_eq!(
            pause.moved(layout, (fov[0], fov[1]), &mut settings),
            Click::Nothing
        );
        // The rest live on Video Settings, reached from the options.
        let open = rect(Page::Settings, layout, Target::VideoSettings);
        assert_eq!(
            pause.press(layout, centre(open), &mut settings),
            Click::Nothing
        );
        assert_eq!(pause.page, Page::Video);
        let distance = rect(Page::Video, layout, Target::Slider(Slider::Distance));
        pause.press(layout, (distance[0], distance[1] + 2.0), &mut settings);
        assert_eq!(settings.video.render_distance, 2);
        // The right end is OptiFine's 32 chunks.
        pause.moved(layout, (distance[2] + 40.0, distance[1]), &mut settings);
        assert_eq!(settings.video.render_distance, 32);
        pause.release();
        // Render scale: the left end is 50%, the middle 75%, steps of 5.
        let world = rect(Page::Video, layout, Target::Slider(Slider::Scale));
        pause.press(layout, (world[0], world[1] + 2.0), &mut settings);
        assert_eq!(settings.video.render_scale, 50);
        pause.moved(
            layout,
            ((world[0] + world[2]) / 2.0, world[1]),
            &mut settings,
        );
        assert_eq!(settings.video.render_scale, 75);
        pause.release();
        assert_eq!(
            Slider::Scale.label(&settings.video, &|key: &str| key.to_owned()),
            "Render Scale: 75%"
        );
        let bobbing = rect(Page::Video, layout, Target::Bobbing);
        pause.press(layout, centre(bobbing), &mut settings);
        assert!(!settings.video.view_bobbing);
        let scale = rect(Page::Video, layout, Target::GuiScale);
        for expected in [1, 2, 3, 4, 0] {
            pause.press(layout, centre(scale), &mut settings);
            assert_eq!(settings.video.gui_scale, expected);
        }
        // Brightness slides freely; Mipmap Levels snaps to whole levels.
        let gamma = rect(Page::Video, layout, Target::Slider(Slider::Gamma));
        pause.press(layout, (gamma[0], gamma[1] + 2.0), &mut settings);
        assert_eq!(settings.video.gamma, 0.0);
        pause.release();
        let mipmaps = rect(Page::Video, layout, Target::Slider(Slider::Mipmaps));
        pause.press(
            layout,
            (
                mipmaps[0] + (mipmaps[2] - mipmaps[0]) * 0.3,
                mipmaps[1] + 2.0,
            ),
            &mut settings,
        );
        assert_eq!(settings.video.mipmaps, 1);
        pause.release();
        // Clouds, Particles and Max Framerate cycle.
        pause.press(
            layout,
            centre(rect(Page::Video, layout, Target::Clouds)),
            &mut settings,
        );
        assert_eq!(settings.video.clouds, 0);
        let particles = rect(Page::Video, layout, Target::Particles);
        for expected in [1, 2, 0] {
            pause.press(layout, centre(particles), &mut settings);
            assert_eq!(settings.video.particles, expected);
        }
        let fps = rect(Page::Video, layout, Target::FpsLimit);
        pause.press(layout, centre(fps), &mut settings);
        assert_eq!(settings.toggles.fps_limit, 60);
        // Escape goes back to the options.
        pause.back();
        assert_eq!(pause.page, Page::Settings);
        let words = |key: &str| key.to_owned();
        let mut video = Video::default();
        assert_eq!(
            Slider::Fov.label(&video, &words),
            "options.fov: options.fov.min"
        );
        // GameSettings.getKeyBinding: GAMMA truncates to whole percent.
        video.gamma = 0.505;
        assert_eq!(Slider::Gamma.label(&video, &words), "options.gamma: +50%");
        video.gamma = 1.0;
        assert_eq!(
            Slider::Gamma.label(&video, &words),
            "options.gamma: options.gamma.max"
        );
        video.mipmaps = 0;
        assert_eq!(
            Slider::Mipmaps.label(&video, &words),
            "options.mipmapLevels: options.off"
        );
        assert_eq!(
            Slider::Sensitivity.label(&video, &words),
            "options.sensitivity: 100%"
        );
        video.sensitivity = 1.0;
        assert_eq!(
            Slider::Sensitivity.label(&video, &words),
            "options.sensitivity: options.sensitivity.max"
        );
    }

    #[test]
    fn statistics_follow_gui_stats() {
        // 1920x1080 at GUI scale 4: a 480 x 270 screen.
        let layout = Layout::new((1920, 1080), 1.0, 4);
        let mut settings = legacy_settings();
        let mut pause = Pause::default();
        pause.open();
        // The game menu's Statistics opens the screen from either style.
        let stats = |pause: &Pause| {
            let g = pause.geometry(layout, true);
            g.targets
                .iter()
                .find(|(t, _)| *t == Target::Stats)
                .map(|(_, r)| *r)
        };
        settings.toggles.vanilla_menu = true;
        let r = stats(&pause).unwrap();
        let centre = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
        assert_eq!(pause.press(layout, centre, &mut settings), Click::Stats);
        assert_eq!(pause.page, Page::Stats);
        // Downloading: GuiStats has no buttons until the reply.
        assert!(pause.geometry(layout, false).targets.is_empty());
        pause.stats = Some(std::sync::Arc::new(vec![("stat.jump".into(), 3)]));
        let g = pause.geometry(layout, false);
        let at = |target| g.targets.iter().find(|(t, _)| *t == target).unwrap().1;
        // GuiStats.initButtons at 480 x 270.
        assert_eq!(at(Target::Done), [244.0, 242.0, 394.0, 262.0]);
        assert_eq!(at(Target::StatsGeneral), [80.0, 218.0, 160.0, 238.0]);
        assert_eq!(
            at(Target::Inert("stat.mobsButton")),
            [320.0, 218.0, 400.0, 238.0]
        );
        // Half a slot a notch, clamped to 48 rows in a 174 px list.
        pause.scroll(layout, (240.0, 100.0), -1);
        assert_eq!(pause.stats_scroll, 5.0);
        pause.scroll(layout, (240.0, 100.0), -1000);
        assert_eq!(pause.stats_scroll, 480.0 + 4.0 - 174.0);
        pause.scroll(layout, (240.0, 100.0), 1000);
        assert_eq!(pause.stats_scroll, 0.0);
        pause.back();
        assert_eq!(pause.page, Page::Menu);
    }

    #[test]
    fn the_vanilla_menu_preserves_disabled_server_difficulty() {
        // 1920x1080 at GUI scale 4: a 480 x 270 screen.
        let layout = Layout::new((1920, 1080), 1.0, 4);
        let mut settings = legacy_settings();
        settings.toggles.vanilla_menu = true;
        let g = geometry(Page::Menu, layout, true);
        let at = |target| g.targets.iter().find(|(t, _)| *t == target).unwrap().1;
        // height/4 - 16 = 51; width/2 - 100 = 140.
        assert_eq!(at(Target::Resume), [140.0, 75.0, 340.0, 95.0]);
        assert_eq!(
            at(Target::Inert("gui.achievements")),
            [140.0, 99.0, 238.0, 119.0]
        );
        assert_eq!(at(Target::Stats), [242.0, 99.0, 340.0, 119.0]);
        assert_eq!(at(Target::Settings), [140.0, 147.0, 238.0, 167.0]);
        assert_eq!(
            at(Target::Inert("menu.shareToLan")),
            [242.0, 147.0, 340.0, 167.0]
        );
        assert_eq!(at(Target::Leave), [140.0, 171.0, 340.0, 191.0]);
        let mut pause = Pause::default();
        pause.open();
        let lan = at(Target::Inert("menu.shareToLan"));
        assert_eq!(
            pause.press(layout, centre(lan), &mut settings),
            Click::Nothing
        );
        assert!(pause.active(), "disabled buttons do nothing");
        pause.press(layout, centre(at(Target::Settings)), &mut settings);
        assert_eq!(pause.page, Page::Settings);
        // GuiOptions.initGui: FOV and server difficulty on top, then the sub-screens.
        let options = geometry(Page::Settings, layout, true);
        let row = |target| {
            options
                .targets
                .iter()
                .find(|(t, _)| *t == target)
                .unwrap()
                .1
        };
        assert_eq!(row(Target::Slider(Slider::Fov)), [85.0, 33.0, 235.0, 53.0]);
        assert_eq!(
            row(Target::Inert("options.difficulty")),
            [245.0, 33.0, 395.0, 53.0]
        );
        // height/6 + 90: Video Settings... and Controls...
        assert_eq!(row(Target::VideoSettings), [85.0, 135.0, 235.0, 155.0]);
        assert_eq!(row(Target::Controls), [245.0, 135.0, 395.0, 155.0]);
        assert_eq!(
            row(Target::Inert("options.language")),
            [85.0, 159.0, 235.0, 179.0]
        );
        assert_eq!(row(Target::Done), [140.0, 213.0, 340.0, 233.0]);
        // GuiVideoSettings: slots of 25 from 36, Done at height - 27.
        pause.press(layout, centre(row(Target::VideoSettings)), &mut settings);
        assert_eq!(pause.page, Page::Video);
        let video = geometry(Page::Video, layout, true);
        let slot = |target| video.targets.iter().find(|(t, _)| *t == target).unwrap().1;
        assert_eq!(slot(Target::Graphics), [85.0, 36.0, 235.0, 56.0]);
        assert_eq!(
            slot(Target::Slider(Slider::Distance)),
            [245.0, 36.0, 395.0, 56.0]
        );
        assert_eq!(slot(Target::MaxFps), [85.0, 86.0, 235.0, 106.0]);

        assert_eq!(slot(Target::Done), [140.0, 243.0, 340.0, 263.0]);
        // Graphics flips Fancy and Fast; Done returns to the options.
        assert!(settings.video.fancy_graphics);
        assert_eq!(
            pause.press(layout, centre(slot(Target::Graphics)), &mut settings),
            Click::Changed
        );
        assert!(!settings.video.fancy_graphics);
        pause.press(layout, centre(slot(Target::Done)), &mut settings);
        assert_eq!(pause.page, Page::Settings);
        // The vanilla slider's knob rides 4 pixels in from each end.
        let fov = row(Target::Slider(Slider::Fov));
        pause.press(layout, (fov[0] + 4.0, fov[1] + 5.0), &mut settings);
        assert_eq!(settings.video.fov, 30.0);
        pause.moved(layout, (fov[2] - 4.0, fov[1]), &mut settings);
        assert_eq!(settings.video.fov, 110.0);
        pause.release();
        // Server-owned difficulty occupies its vanilla slot and cannot
        // change this client's presentation or send an unsupported action.
        assert_eq!(
            pause.press(
                layout,
                centre(row(Target::Inert("options.difficulty"))),
                &mut settings
            ),
            Click::Nothing
        );
        assert!(settings.toggles.vanilla_menu);
    }

    #[test]
    fn sheets_fit_small_and_large_windows() {
        for size in [(640, 480), (1440, 900), (2880, 1864)] {
            let layout = Layout::new(size, 1.0, 0);
            for page in [Page::Menu, Page::Settings, Page::Video, Page::Chat] {
                let g = geometry(page, layout, false);
                assert!(g.sheet[2] <= layout.width + 0.5 && g.sheet[3] <= layout.height + 0.5);
                for (_, r) in &g.targets {
                    assert!(r[0] >= g.sheet[0] && r[2] <= g.sheet[2] && r[3] <= g.sheet[3]);
                }
            }
        }
    }

    #[test]
    fn music_and_sounds_lays_out_like_gui_screen_options_sounds() {
        let layout = Layout::new((854, 480), 1.0, 2);
        let mut settings = legacy_settings();
        settings.toggles.vanilla_menu = true;
        let mut pause = Pause::default();
        pause.open_settings();
        let g = geometry(Page::Settings, layout, true);
        let (_, sounds) = *g
            .targets
            .iter()
            .find(|(t, _)| *t == Target::Sounds)
            .unwrap();
        assert_eq!(sounds, [58.0, 106.0, 208.0, 126.0]);
        pause.press(layout, centre(sounds), &mut settings);
        assert_eq!(pause.page, Page::Sounds);
        let g = geometry(Page::Sounds, layout, true);
        let at = |c: u8| {
            g.targets
                .iter()
                .find(|(t, _)| *t == Target::Volume(c))
                .unwrap()
                .1
        };
        assert_eq!(at(0), [58.0, 28.0, 368.0, 48.0]);
        assert_eq!(at(1), [58.0, 52.0, 208.0, 72.0]);
        assert_eq!(at(2), [218.0, 52.0, 368.0, 72.0]);
        assert_eq!(at(8), [218.0, 124.0, 368.0, 144.0]);
        // Dragging Master to the knob's left end turns it off.
        let master = at(0);
        assert_eq!(
            pause.press(layout, (master[0] + 4.0, master[1] + 5.0), &mut settings),
            Click::Changed
        );
        assert_eq!(settings.sound[0], 0.0);
        let words = |key: &str| key.to_owned();
        assert_eq!(
            volume_label(&settings, 0, &words),
            "soundCategory.master: options.off"
        );
        pause.moved(layout, (master[2] - 4.0, master[1] + 5.0), &mut settings);
        assert_eq!(settings.sound[0], 1.0);
        assert_eq!(
            volume_label(&settings, 0, &words),
            "soundCategory.master: 100%"
        );
        assert!(pause.release());
        // Escape and Done both lead back to the options.
        pause.back();
        assert_eq!(pause.page, Page::Settings);
        let glass = geometry(Page::Settings, layout, false);
        for target in [Target::ResourcePacks, Target::Sounds, Target::Done] {
            let rect = glass.targets.iter().find(|(t, _)| *t == target).unwrap().1;
            assert!(rect[0] >= glass.sheet[0] && rect[2] <= glass.sheet[2]);
        }
    }

    #[test]
    fn skin_customization_toggles_parts_like_gui_customize_skin() {
        let layout = Layout::new((854, 480), 1.0, 2);
        let mut settings = legacy_settings();
        settings.toggles.vanilla_menu = true;
        let mut pause = Pause::default();
        pause.open_settings();
        let g = geometry(Page::Settings, layout, true);
        let (_, skin) = *g
            .targets
            .iter()
            .find(|(t, _)| *t == Target::SkinCustomization)
            .unwrap();
        assert_eq!(skin, [58.0, 82.0, 208.0, 102.0]);
        pause.press(layout, centre(skin), &mut settings);
        assert_eq!(pause.page, Page::Skin);
        let g = geometry(Page::Skin, layout, true);
        let at = |t: Target| g.targets.iter().find(|(x, _)| *x == t).unwrap().1;
        assert_eq!(at(Target::SkinPart(0)), [58.0, 40.0, 208.0, 60.0]);
        assert_eq!(at(Target::SkinPart(6)), [58.0, 112.0, 208.0, 132.0]);
        assert_eq!(at(Target::Done), [113.0, 136.0, 313.0, 156.0]);
        // The hat (bit 6) off and on again.
        let hat = at(Target::SkinPart(6));
        assert_eq!(
            pause.press(layout, centre(hat), &mut settings),
            Click::SkinParts
        );
        assert_eq!(settings.skin_parts, 0x3f);
        assert_eq!(Settings::parse(&settings.to_json()).skin_parts, 0x3f);
        pause.press(layout, centre(hat), &mut settings);
        assert_eq!(settings.skin_parts, 0x7f);
        pause.press(layout, centre(at(Target::Done)), &mut settings);
        assert_eq!(pause.page, Page::Settings);
        // The glass row of sub-screens stays inside its sheet.
        let glass = geometry(Page::Settings, layout, false);
        let skin = glass
            .targets
            .iter()
            .find(|(t, _)| *t == Target::SkinCustomization)
            .unwrap()
            .1;
        assert!(skin[0] >= glass.sheet[0] && skin[2] <= glass.sheet[2]);
    }

    #[test]
    fn chat_settings_follow_gui_screen_chat_options() {
        let layout = Layout::new((854, 480), 1.0, 2);
        let mut settings = legacy_settings();
        settings.toggles.vanilla_menu = true;
        let mut pause = Pause::default();
        pause.open_settings();
        let g = geometry(Page::Settings, layout, true);
        let chat = g
            .targets
            .iter()
            .find(|(t, _)| *t == Target::ChatSettings)
            .unwrap()
            .1;
        pause.press(layout, centre(chat), &mut settings);
        assert_eq!(pause.page, Page::Chat);
        let g = geometry(Page::Chat, layout, true);
        let at = |t: Target| g.targets.iter().find(|(x, _)| *x == t).unwrap().1;
        assert_eq!(at(Target::ChatOption(0)), [58.0, 40.0, 208.0, 60.0]);
        assert_eq!(at(Target::ChatOption(9)), [218.0, 136.0, 368.0, 156.0]);
        assert_eq!(at(Target::Done), [113.0, 160.0, 313.0, 180.0]);
        // Visibility cycles Shown, Commands Only, Hidden.
        let words = |key: &str| key.to_owned();
        assert_eq!(
            chat_label(&settings.chat, 0, &words),
            "options.chat.visibility: options.chat.visibility.full"
        );
        let visibility = at(Target::ChatOption(0));
        assert_eq!(
            pause.press(layout, centre(visibility), &mut settings),
            Click::ChatSettings
        );
        assert_eq!(settings.chat.visibility, 1);
        // Width at its left end: 40 pixels.
        let width = at(Target::ChatOption(8));
        pause.press(layout, (width[0] + 4.0, width[1] + 5.0), &mut settings);
        assert_eq!(settings.chat.box_width(), 40);
        assert_eq!(
            chat_label(&settings.chat, 8, &words),
            "options.chat.width: 40px"
        );
        assert!(pause.release());
        // The default unfocused height is vanilla's 90 pixels, ten lines.
        let d = crate::settings::ChatOptions::default();
        assert_eq!(
            chat_label(&d, 7, &words),
            "options.chat.height.unfocused: 90px"
        );
        assert_eq!((d.lines(false), d.lines(true)), (10, 20));
        let back = Settings::parse(&settings.to_json());
        assert_eq!(back.chat, settings.chat);
    }
}
