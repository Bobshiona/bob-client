//! The native record-library launcher: authored sleeves, catalogue navigation
//! and live account/server controls. Page entrances reuse the layout-sensitive
//! opening timestamp; do not add or remove fields without a coordinated A/B.
use crate::{
    settings::{CROSSHAIRS, HudKind, Settings},
    status::{Pinger, State},
    ui::{Canvas, Layout},
    updater::Status,
};
use horizon_auth::Session;
use std::sync::{Arc, Mutex};

/// The Microsoft account as the launcher shows it.
#[derive(Clone)]
pub enum Account {
    Checking,
    SignedOut,
    /// Device-code sign-in: where to go and the code to enter.
    Waiting {
        uri: String,
        code: String,
    },
    SignedIn(Arc<Session>),
    Failed(String),
}

/// What a click or key on the launcher asks the app to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Start the game on a server: host and port.
    Play(String, u16),
    /// Reopen the launcher on an installed update.
    Restart,
}

/// Split `host[:port]`; the port defaults to 25565.
pub fn address(text: &str) -> Option<(String, u16)> {
    let text = text.trim();
    let (host, port) = match text.rsplit_once(':') {
        Some((host, port)) => (host, port.parse().ok()?),
        None => (text, 25565),
    };
    let valid = !host.is_empty()
        && host.len() <= 253
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    (valid && port != 0).then(|| (host.to_ascii_lowercase(), port))
}

/// Servers on this Mac accept an offline name when nobody is signed in.
pub fn local(host: &str) -> bool {
    host == "localhost"
        || host
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Servers,
    News,
    Mods,
    Settings,
}

impl Page {
    pub const ALL: [Page; 5] = [
        Page::Home,
        Page::Servers,
        Page::News,
        Page::Mods,
        Page::Settings,
    ];

    fn label(self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::Servers => "Servers",
            Page::News => "News",
            Page::Mods => "Mods",
            Page::Settings => "Settings",
        }
    }
}

/// A mod the Mods page switches or cycles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mod {
    Hud(HudKind),
    Zoom,
    SmoothZoom,
    ToggleSprint,
    Fullbright,
    ScoreboardNumbers,
    AdvancedTooltips,
    Crosshair,
    Outline,
}

const MODS: [Mod; 15] = [
    Mod::Hud(HudKind::Keystrokes),
    Mod::Hud(HudKind::Cps),
    Mod::Hud(HudKind::Fps),
    Mod::Hud(HudKind::Armor),
    Mod::Hud(HudKind::Potions),
    Mod::Hud(HudKind::Coordinates),
    Mod::Hud(HudKind::Ping),
    Mod::Zoom,
    Mod::SmoothZoom,
    Mod::ToggleSprint,
    Mod::Fullbright,
    Mod::ScoreboardNumbers,
    Mod::AdvancedTooltips,
    Mod::Crosshair,
    Mod::Outline,
];

/// What a card shows on its right.
enum Value {
    Switch(bool),
    Choice(String),
}

impl Mod {
    fn title(self) -> &'static str {
        match self {
            Mod::Hud(kind) => kind.title(),
            Mod::Zoom => "Zoom",
            Mod::SmoothZoom => "Smooth Zoom",
            Mod::ToggleSprint => "Toggle Sprint",
            Mod::Fullbright => "Fullbright",
            Mod::ScoreboardNumbers => "Scoreboard Numbers",
            Mod::AdvancedTooltips => "Advanced Tooltips",
            Mod::Crosshair => "Crosshair",
            Mod::Outline => "Block Outline",
        }
    }

    fn value(self, settings: &Settings) -> Value {
        let t = &settings.toggles;
        Value::Switch(match self {
            Mod::Hud(kind) => settings.hud(kind).enabled,
            Mod::Zoom => t.zoom,
            Mod::SmoothZoom => t.smooth_zoom,
            Mod::ToggleSprint => t.toggle_sprint,
            Mod::Fullbright => t.fullbright,
            Mod::ScoreboardNumbers => t.scoreboard_numbers,
            Mod::AdvancedTooltips => t.advanced_tooltips,
            Mod::Crosshair => {
                let name = CROSSHAIRS.get(usize::from(t.crosshair)).unwrap_or(&"");
                return Value::Choice((*name).to_owned());
            }
            Mod::Outline => {
                let name = crate::outline::STYLES
                    .get(usize::from(t.outline))
                    .unwrap_or(&"");
                return Value::Choice((*name).to_owned());
            }
        })
    }

    fn click(self, settings: &mut Settings) {
        let flip = |value: &mut bool| *value = !*value;
        if let Mod::Hud(kind) = self {
            flip(&mut settings.hud_mut(kind).enabled);
            return;
        }
        let t = &mut settings.toggles;
        match self {
            Mod::Hud(_) => {}
            Mod::Zoom => flip(&mut t.zoom),
            Mod::SmoothZoom => flip(&mut t.smooth_zoom),
            Mod::ToggleSprint => flip(&mut t.toggle_sprint),
            Mod::Fullbright => flip(&mut t.fullbright),
            Mod::ScoreboardNumbers => flip(&mut t.scoreboard_numbers),
            Mod::AdvancedTooltips => flip(&mut t.advanced_tooltips),
            Mod::Crosshair => t.crosshair = (t.crosshair + 1) % CROSSHAIRS.len() as u8,
            Mod::Outline => t.outline = (t.outline + 1) % crate::outline::STYLES.len() as u8,
        }
    }
}

/// A display or control option on the Settings page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Setting {
    Fov,
    Sensitivity,
    RenderDistance,
    GuiScale,
    FrameLimit,
    Fullscreen,
    ViewBobbing,
    Scene,
}

const SETTINGS: [Setting; 8] = [
    Setting::Fov,
    Setting::Sensitivity,
    Setting::RenderDistance,
    Setting::GuiScale,
    Setting::FrameLimit,
    Setting::Fullscreen,
    Setting::ViewBobbing,
    Setting::Scene,
];

/// Frame caps the Settings page steps through; 0 follows the display.
const FRAME_LIMITS: [u32; 6] = [0, 60, 120, 144, 240, u32::MAX];

impl Setting {
    fn title(self) -> &'static str {
        match self {
            Setting::Fov => "Field of View",
            Setting::Sensitivity => "Sensitivity",
            Setting::RenderDistance => "Render Distance",
            Setting::GuiScale => "GUI Scale",
            Setting::FrameLimit => "Frame Limit",
            Setting::Fullscreen => "Fullscreen",
            Setting::ViewBobbing => "View Bobbing",
            Setting::Scene => "Launcher Scene",
        }
    }

    /// On or off, flipped by a click anywhere on the card.
    fn switch(self) -> bool {
        matches!(self, Setting::Fullscreen | Setting::ViewBobbing)
    }

    fn value(self, settings: &Settings) -> Value {
        let v = &settings.video;
        Value::Choice(match self {
            Setting::Fov => format!("{:.0}°", v.fov),
            Setting::Sensitivity => format!("{:.0}%", v.sensitivity * 200.0),
            Setting::RenderDistance => format!("{} chunks", v.render_distance),
            Setting::GuiScale if v.gui_scale == 0 => "Auto".to_owned(),
            Setting::GuiScale => v.gui_scale.to_string(),
            Setting::FrameLimit => match settings.toggles.fps_limit {
                0 => "Display".to_owned(),
                u32::MAX => "Unlimited".to_owned(),
                fps => fps.to_string(),
            },
            Setting::Scene => crate::settings::LAUNCHER_SCENES
                [usize::from(settings.toggles.launcher_scene)]
            .to_owned(),
            Setting::Fullscreen => return Value::Switch(v.fullscreen),
            Setting::ViewBobbing => return Value::Switch(v.view_bobbing),
        })
    }

    /// Step by `direction` (-1 or 1); switches flip on any click.
    fn step(self, settings: &mut Settings, direction: i8) {
        let d = f32::from(direction);
        let v = &mut settings.video;
        match self {
            Setting::Fov => v.fov = (v.fov + 5.0 * d).clamp(30.0, 110.0),
            Setting::Sensitivity => {
                v.sensitivity = ((v.sensitivity + 0.05 * d) * 20.0).round().clamp(0.0, 20.0) / 20.0;
            }
            Setting::RenderDistance => {
                v.render_distance = (i16::from(v.render_distance) + i16::from(direction))
                    .clamp(2, i16::from(crate::settings::MAX_RENDER_DISTANCE))
                    as u8;
            }
            Setting::GuiScale => {
                v.gui_scale = (i64::from(v.gui_scale) + i64::from(direction)).clamp(0, 4) as u32;
            }
            Setting::FrameLimit => {
                let limit = &mut settings.toggles.fps_limit;
                let at = FRAME_LIMITS.iter().position(|l| l == limit).unwrap_or(0) as i64;
                let next = (at + i64::from(direction)).clamp(0, FRAME_LIMITS.len() as i64 - 1);
                *limit = FRAME_LIMITS[next as usize];
            }
            Setting::Fullscreen => v.fullscreen = !v.fullscreen,
            Setting::ViewBobbing => v.view_bobbing = !v.view_bobbing,
            Setting::Scene => {
                let n = crate::settings::LAUNCHER_SCENES.len() as i16;
                let scene = &mut settings.toggles.launcher_scene;
                *scene = (i16::from(*scene) + i16::from(direction)).rem_euclid(n) as u8;
            }
        }
    }
}

/// One entry of the News page.
#[derive(Debug, PartialEq)]
struct Entry {
    title: String,
    lines: Vec<String>,
}

/// `NEWS.md`: `## ` titles, each with `- ` lines, newest first.
fn news(text: &str) -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    for line in text.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            entries.push(Entry {
                title: title.trim().to_owned(),
                lines: Vec::new(),
            });
        } else if let (Some(item), Some(entry)) = (line.strip_prefix("- "), entries.last_mut()) {
            entry.lines.push(item.trim().to_owned());
        }
    }
    entries
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Nav(Page),
    Account,
    Copy,
    Play,
    Server(usize),
    Remove(usize),
    Field,
    Add,
    NewsBack,
    NewsNext,
    Mod(usize),
    /// A setting and the step: -1 or 1 for the halves of a stepper's
    /// button, 0 for a switch.
    Setting(usize, i8),
    Restart,
    /// Home's settings gear, top right.
    Gear,
    /// The account menu's Sign out.
    SignOut,
}

/// Home, sharing the poster menu's artwork and control surfaces: the hero
/// illustration on the left, an ink panel with the account's state, Launch,
/// the server, the update line and Mods and Settings on the right.
struct Home {
    hero: [f32; 4],
    launch: [f32; 4],
    server: [f32; 4],
    update: [f32; 4],
    mods: [f32; 4],
    settings: [f32; 4],
    account: [f32; 4],
    gear: [f32; 4],
    copy: [f32; 4],
    sign_out: [f32; 4],
}

fn home_layout(view: View) -> Home {
    let k = (view.width / 1671.0).min(view.height / 941.0);
    let (ox, oy) = (
        (view.width - 1671.0 * k) / 2.0,
        (view.height - 941.0 * k) / 2.0,
    );
    let r = |[x0, y0, x1, y1]: [f32; 4]| [ox + x0 * k, oy + y0 * k, ox + x1 * k, oy + y1 * k];
    Home {
        hero: r([286.0, 193.0, 882.0, 864.0]),
        launch: r([1130.0, 455.0, 1612.0, 584.0]),
        server: r([1135.0, 355.0, 1611.0, 416.0]),
        update: r([1135.0, 824.0, 1611.0, 862.0]),
        mods: r([1135.0, 667.0, 1611.0, 728.0]),
        settings: r([1135.0, 728.0, 1611.0, 788.0]),
        account: r([1450.0, 24.0, 1611.0, 82.0]),
        gear: r([1370.0, 35.0, 1410.0, 75.0]),
        copy: r([1430.0, 595.0, 1611.0, 633.0]),
        sign_out: r([1400.0, 104.0, 1611.0, 150.0]),
    }
}

/// The launcher's design space, at least 480x300 units. One unit is a whole
/// number of physical pixels, so Minecraft's font and sprites stay crisp.
#[derive(Clone, Copy, Debug, PartialEq)]
struct View {
    scale: f32,
    width: f32,
    height: f32,
}

fn view(layout: Layout) -> View {
    let factor = layout.factor.max(0.25) as f32;
    let (pw, ph) = (layout.width * factor, layout.height * factor);
    let pixels = (pw / 480.0).min(ph / 300.0).floor().max(1.0);
    let scale = pixels / factor;
    View {
        scale,
        width: layout.width / scale,
        height: layout.height / scale,
    }
}

const LEFT: f32 = 16.0;
/// The right-hand column's width.
/// Mods and settings rows, and their buttons' widths.
const MOD_BUTTON: f32 = 46.0;
const SETTING_BUTTON: f32 = 66.0;

fn inside(rect: [f32; 4], (x, y): (f32, f32)) -> bool {
    x >= rect[0] && x < rect[2] && y >= rect[1] && y < rect[3]
}

/// The same 1671 × 941 catalogue space used by Home, fitted to the window.
#[derive(Clone, Copy)]
struct Library {
    k: f32,
    x: f32,
    y: f32,
}
impl Library {
    fn new(v: View) -> Self {
        let k = (v.width / 1671.0).min(v.height / 941.0);
        Self {
            k,
            x: (v.width - 1671.0 * k) / 2.0,
            y: (v.height - 941.0 * k) / 2.0,
        }
    }
    fn r(self, [a, b, c, d]: [f32; 4]) -> [f32; 4] {
        [
            self.x + a * self.k,
            self.y + b * self.k,
            self.x + c * self.k,
            self.y + d * self.k,
        ]
    }
    fn text(
        self,
        c: &mut Canvas<'_>,
        t: &str,
        x: f32,
        y: f32,
        size: f32,
        w: crate::sysfont::Weight,
        color: u32,
    ) {
        c.system_text(
            t,
            self.x + x * self.k,
            self.y + y * self.k,
            size * self.k,
            w,
            color,
        );
    }
}
fn nav(index: usize, view: View) -> [f32; 4] {
    Library::new(view).r([
        50.0,
        565.0 + index as f32 * 54.0,
        380.0,
        611.0 + index as f32 * 54.0,
    ])
}
fn rows(_view: View) -> usize {
    6
}
fn first_row(selected: usize, rows: usize) -> usize {
    (selected + 1).saturating_sub(rows)
}
fn sheet(view: View) -> [f32; 4] {
    Library::new(view).r([460.0, 225.0, 1615.0, 850.0])
}
fn line(s: [f32; 4], index: usize, rows: usize, _button: f32) -> ([f32; 4], [f32; 4]) {
    let k = (s[2] - s[0]) / 1155.0;
    let width = (s[2] - s[0] - 104.0 * k) / 2.0;
    let x = s[0] + 32.0 * k + (index / rows) as f32 * (width + 40.0 * k);
    let y = s[1] + 32.0 * k + (index % rows) as f32 * (if rows == 4 { 112.0 } else { 62.0 }) * k;
    let r = [x, y, x + width, y + 50.0 * k];
    let bw = if rows == 4 { 205.0 } else { 112.0 };
    (r, [r[2] - bw * k, y + 5.0 * k, r[2], y + 45.0 * k])
}
fn library_control(c: &mut Canvas<'_>, src: [u32; 4], r: [f32; 4], k: f32) {
    let [x, y, w, h] = src;
    let e = 12.0_f32.min(w as f32 / 3.0).min(h as f32 / 3.0);
    c.art_slice(
        crate::art::Slice {
            layer: 16,
            us: [x as f32, x as f32 + e, (x + w) as f32 - e, (x + w) as f32],
            vs: [y as f32, y as f32 + e, (y + h) as f32 - e, (y + h) as f32],
            edges: [e; 4],
        },
        r,
        k * 0.5,
        1.0,
    );
}
fn geometry(page: Page, view: View, servers: usize, first: usize) -> Vec<(Target, [f32; 4])> {
    let home = home_layout(view);
    let l = Library::new(view);
    if page == Page::Home {
        return vec![
            (Target::SignOut, home.sign_out),
            (Target::Account, home.account),
            (Target::Gear, home.gear),
            (Target::Copy, home.copy),
            (Target::Play, home.launch),
            (Target::Play, home.hero),
            (Target::Nav(Page::Servers), home.server),
            (Target::Restart, home.update),
            (Target::Nav(Page::Mods), home.mods),
            (Target::Nav(Page::Settings), home.settings),
        ];
    }
    let mut out: Vec<_> = Page::ALL
        .iter()
        .enumerate()
        .map(|(i, &p)| (Target::Nav(p), nav(i, view)))
        .collect();
    out.push((Target::Account, home.account));
    out.push((Target::Copy, l.r([1110.0, 30.0, 1410.0, 82.0])));
    match page {
        Page::Servers => {
            for (row, i) in (first..servers).take(rows(view)).enumerate() {
                let y = 250.0 + row as f32 * 72.0;
                out.push((Target::Remove(i), l.r([1555.0, y + 8.0, 1590.0, y + 34.0])));
                out.push((Target::Server(i), l.r([492.0, y, 1590.0, y + 66.0])));
            }
            out.push((Target::Field, l.r([492.0, 731.0, 1470.0, 775.0])));
            out.push((Target::Add, l.r([1490.0, 731.0, 1590.0, 775.0])));
            out.push((Target::Play, l.r([1285.0, 791.0, 1590.0, 838.0])));
        }
        Page::News => {
            out.push((Target::NewsBack, l.r([1450.0, 788.0, 1510.0, 833.0])));
            out.push((Target::NewsNext, l.r([1530.0, 788.0, 1590.0, 833.0])));
        }
        Page::Mods => {
            for i in 0..MODS.len() {
                out.push((Target::Mod(i), line(sheet(view), i, 8, MOD_BUTTON).0));
            }
        }
        Page::Settings => {
            for (i, setting) in SETTINGS.iter().enumerate() {
                let (r, b) = line(sheet(view), i, 4, SETTING_BUTTON);
                if setting.switch() {
                    out.push((Target::Setting(i, 0), r));
                } else {
                    let mid = (b[0] + b[2]) / 2.0;
                    out.push((Target::Setting(i, -1), [r[0], r[1], mid, r[3]]));
                    out.push((Target::Setting(i, 1), [mid, r[1], r[2], r[3]]));
                }
            }
            out.push((Target::Restart, l.r([1410.0, 788.0, 1590.0, 833.0])));
        }
        Page::Home => {}
    }
    out
}

pub struct Launcher {
    account: Arc<Mutex<Account>>,
    page: Page,
    selected: usize,
    /// The address being typed, when the field has focus.
    field: Option<String>,
    message: Option<String>,
    pinger: Pinger,
    news: Vec<Entry>,
    news_page: usize,
    /// Page entrance start; becomes ui_motion::IDLE after settling. Kept in place:
    /// `App` holds `Option<Launcher>` inline, and removing these 16 bytes
    /// shifted `App`'s layout enough to double the in-game CPU frame-time
    /// tail (p99) in the trace bench without running any launcher code.
    /// See HANDOFF 155 before changing this struct's size.
    started: std::time::Instant,
    /// Home's account menu (Sign out) is open.
    account_menu: bool,
}

impl Launcher {
    fn with(account: Account) -> Self {
        crate::ui_motion::refresh();
        Self {
            account: Arc::new(Mutex::new(account)),
            page: Page::Home,
            selected: 0,
            field: None,
            message: None,
            pinger: Pinger::default(),
            news: news(include_str!("../NEWS.md")),
            news_page: 0,
            started: *crate::ui_motion::PENDING,
            account_menu: false,
        }
    }

    /// Start with the saved sign-in, checked in the background.
    pub fn new() -> Self {
        let launcher = Self::with(Account::Checking);
        launcher.spawn(|client| match horizon_auth::saved::load(client) {
            Ok(Some(token)) => match horizon_auth::refresh(client, &token) {
                Ok(session) => {
                    crate::options::remember(client, &session);
                    Account::SignedIn(Arc::new(session))
                }
                Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
                    let _ = horizon_auth::saved::forget(client);
                    Account::SignedOut
                }
                Err(_) => Account::Failed("Couldn't reach Microsoft".into()),
            },
            _ => Account::SignedOut,
        });
        launcher
    }

    /// Validation captures: signed out, never touching the saved sign-in,
    /// opened on `page`.
    pub fn preview(page: Page) -> Self {
        let mut launcher = Self::with(Account::SignedOut);
        launcher.page = page;
        launcher
    }

    fn spawn(&self, work: impl FnOnce(&str) -> Account + Send + 'static) {
        let account = self.account.clone();
        let _ = std::thread::Builder::new()
            .name("Sign-in".into())
            .spawn(move || {
                let next = work(&crate::options::client_id());
                if let Ok(mut account) = account.lock() {
                    *account = next;
                }
            });
    }

    fn account(&self) -> Account {
        self.account
            .lock()
            .map_or(Account::Failed("Sign-in state lost".into()), |a| a.clone())
    }

    /// The signed-in session, if any.
    pub fn session(&self) -> Option<Arc<Session>> {
        match self.account() {
            Account::SignedIn(session) => Some(session),
            _ => None,
        }
    }

    /// The open page.
    pub fn page(&self) -> Page {
        self.page
    }

    /// Show a one-line message, such as why the game didn't start.
    pub fn notice(&mut self, message: impl Into<String>) {
        self.message = Some(message.into());
    }

    fn sign_in(&self) {
        if let Ok(mut account) = self.account.lock() {
            *account = Account::Checking;
        }
        let shared = self.account.clone();
        self.spawn(move |client| {
            let code = match horizon_auth::begin(client) {
                Ok(code) => code,
                Err(_) => return Account::Failed("Couldn't reach Microsoft".into()),
            };
            if let Ok(mut account) = shared.lock() {
                *account = Account::Waiting {
                    uri: code.verification_uri.clone(),
                    code: code.user_code.clone(),
                };
            }
            let _ = std::process::Command::new("/usr/bin/open")
                .arg(&code.verification_uri)
                .spawn();
            match horizon_auth::finish(client, code) {
                Ok(session) => {
                    crate::options::remember(client, &session);
                    Account::SignedIn(Arc::new(session))
                }
                Err(_) => Account::Failed("Sign-in didn't finish".into()),
            }
        });
    }

    fn sign_out(&self) {
        let _ = horizon_auth::saved::forget(&crate::options::client_id());
        if let Ok(mut account) = self.account.lock() {
            *account = Account::SignedOut;
        }
    }

    /// Whether typed keys belong to the address field.
    #[cfg(test)]
    fn typing(&self) -> bool {
        self.field.is_some()
    }

    fn targets(&self, view: View, settings: &Settings) -> Vec<(Target, [f32; 4])> {
        let first = first_row(self.selected, rows(view));
        geometry(self.page, view, settings.servers.len(), first)
    }

    pub fn click(
        &mut self,
        layout: Layout,
        mouse: (f32, f32),
        settings: &mut Settings,
        update: &Status,
    ) -> Option<Action> {
        let view = view(layout);
        // The first draw starts the entrance. Input before that draw still
        // uses the untransformed layout and must not start an unseen motion.
        let dy = if self.started == *crate::ui_motion::PENDING {
            0.0
        } else {
            self.entrance_offset(settings)
        };
        let mouse = (mouse.0 / view.scale, mouse.1 / view.scale - dy);
        let target = self
            .targets(view, settings)
            .into_iter()
            .filter(|(target, _)| self.live(*target, update))
            .find(|(_, rect)| inside(*rect, mouse))
            .map(|(target, _)| target);
        let menu = std::mem::take(&mut self.account_menu);
        if target != Some(Target::Field) && target != Some(Target::Add) {
            self.field = None;
        }
        self.message = None;
        match target? {
            Target::Nav(page) => self.change_page(page),
            Target::Account if self.page == Page::Home => match self.account() {
                // Signed in, the chip opens a menu rather than signing out.
                Account::SignedIn(_) => self.account_menu = !menu,
                Account::SignedOut | Account::Failed(_) => self.sign_in(),
                Account::Checking | Account::Waiting { .. } => {}
            },
            Target::SignOut => self.sign_out(),
            Target::Gear => self.change_page(Page::Settings),
            Target::Account => match self.account() {
                Account::SignedIn(_) => self.sign_out(),
                Account::SignedOut | Account::Failed(_) => self.sign_in(),
                Account::Checking | Account::Waiting { .. } => {}
            },
            Target::Copy => {
                if let Account::Waiting { code, .. } = self.account() {
                    copy(&code);
                    self.message = Some("Code copied".into());
                }
            }
            Target::Server(row) => {
                if row == self.selected && row < settings.servers.len() {
                    return self.play(settings);
                }
                self.selected = row;
            }
            Target::Remove(row) => {
                if row == self.selected && row < settings.servers.len() {
                    settings.servers.remove(row);
                    self.selected = self.selected.min(settings.servers.len().saturating_sub(1));
                } else {
                    self.selected = row;
                }
            }
            Target::Field => {
                self.field.get_or_insert_with(String::new);
            }
            Target::Add => self.add(settings),
            Target::Play => return self.play(settings),
            Target::NewsBack => self.news_page = self.news_page.saturating_sub(1),
            Target::NewsNext => {
                self.news_page = (self.news_page + 1).min(self.news.len().saturating_sub(1));
            }
            Target::Mod(index) => MODS[index].click(settings),
            Target::Setting(index, step) => SETTINGS[index].step(settings, step),
            Target::Restart => {
                if matches!(update, Status::Ready(_)) {
                    return Some(Action::Restart);
                }
            }
        }
        None
    }

    /// Whether `target` takes clicks now: Home's state-dependent controls
    /// exist only while they are drawn.
    fn live(&self, target: Target, update: &Status) -> bool {
        if target == Target::Copy {
            return matches!(self.account(), Account::Waiting { .. });
        }
        if target == Target::Restart {
            return matches!(update, Status::Ready(_));
        }
        if self.page != Page::Home {
            return true;
        }
        match target {
            Target::SignOut => self.account_menu,
            Target::Copy => matches!(self.account(), Account::Waiting { .. }),
            Target::Restart => matches!(update, Status::Ready(_)),
            _ => true,
        }
    }

    fn add(&mut self, settings: &mut Settings) {
        let Some(text) = self.field.take() else {
            self.field = Some(String::new());
            return;
        };
        match address(&text) {
            Some(_) if settings.servers.len() >= 32 => {
                self.message = Some("The list is full".into());
            }
            Some((host, port)) => {
                let shown = if port == 25565 {
                    host
                } else {
                    format!("{host}:{port}")
                };
                settings.servers.push((shown.clone(), shown));
                self.selected = settings.servers.len() - 1;
            }
            None if text.trim().is_empty() => {}
            None => {
                self.message = Some("That isn't a server address".into());
                self.field = Some(text);
            }
        }
    }

    fn play(&mut self, settings: &Settings) -> Option<Action> {
        let Some((_, text)) = settings.servers.get(self.selected) else {
            self.message = Some("Add a server first".into());
            return None;
        };
        let Some((host, port)) = address(text) else {
            self.message = Some("That isn't a server address".into());
            return None;
        };
        if self.session().is_none() && !local(&host) {
            self.message = Some("Sign in with Microsoft to join this server".into());
            return None;
        }
        Some(Action::Play(host, port))
    }

    /// A key while the launcher shows; returns an action for Enter.
    pub fn key(
        &mut self,
        key: winit::keyboard::KeyCode,
        typed: Option<&str>,
        settings: &mut Settings,
    ) -> Option<Action> {
        use winit::keyboard::KeyCode;
        if let Some(field) = &mut self.field {
            match key {
                KeyCode::Enter | KeyCode::NumpadEnter => self.add(settings),
                KeyCode::Escape => self.field = None,
                KeyCode::Backspace => {
                    field.pop();
                }
                _ => {
                    for c in typed.unwrap_or("").chars() {
                        if (c.is_ascii_alphanumeric() || ".-:".contains(c)) && field.len() < 64 {
                            field.push(c);
                        }
                    }
                }
            }
            return None;
        }
        match key {
            KeyCode::Enter | KeyCode::NumpadEnter => self.play(settings),
            KeyCode::ArrowDown => {
                self.selected = (self.selected + 1).min(settings.servers.len().saturating_sub(1));
                None
            }
            KeyCode::ArrowUp => {
                self.selected = self.selected.saturating_sub(1);
                None
            }
            // The hotbar's keys pick pages.
            KeyCode::Digit1
            | KeyCode::Digit2
            | KeyCode::Digit3
            | KeyCode::Digit4
            | KeyCode::Digit5 => {
                let digit = typed.and_then(|t| t.chars().next()?.to_digit(10));
                if let Some(page) = digit.and_then(|d| Page::ALL.get(d as usize - 1)) {
                    self.change_page(*page);
                }
                None
            }
            _ => None,
        }
    }

    /// The live status of the server at `index` in the list.
    fn state(&self, settings: &Settings, index: usize) -> Option<State> {
        let (_, text) = settings.servers.get(index)?;
        let (host, port) = address(text)?;
        Some(self.pinger.get(&host, port))
    }

    fn change_page(&mut self, page: Page) {
        if self.page != page {
            self.page = page;
            crate::ui_motion::refresh();
            self.started = *crate::ui_motion::PENDING;
        }
    }

    fn entrance_offset(&mut self, settings: &Settings) -> f32 {
        if self.started == *crate::ui_motion::IDLE {
            return 0.0;
        }
        if crate::ui_motion::reduced(settings) {
            self.started = *crate::ui_motion::IDLE;
            return 0.0;
        }
        if self.started == *crate::ui_motion::PENDING {
            self.started = std::time::Instant::now();
        }
        let age = self.started.elapsed().as_secs_f32();
        if age >= crate::ui_motion::SECONDS {
            self.started = *crate::ui_motion::IDLE;
            return 0.0;
        }
        crate::ui_motion::offset(age)
    }

    pub fn draw(
        &mut self,
        canvas: &mut Canvas<'_>,
        skin: &dyn Fn(u128) -> Option<u32>,
        settings: &Settings,
        update: &Status,
        mouse: (f32, f32),
    ) {
        let view = view(canvas.layout);
        canvas.scale = view.scale;
        let dy = self.entrance_offset(settings);
        let mouse = (mouse.0 / view.scale, mouse.1 / view.scale - dy);
        let shift = canvas.shift;
        // The ink ground remains stationary throughout the content entrance.
        let island = settings.toggles.launcher_scene != 0;
        canvas.rect(
            0.0,
            0.0,
            view.width,
            view.height,
            if island { 0xED13_1313 } else { 0xFF13_1313 },
        );
        if dy != 0.0 {
            canvas.shift[1] += dy * view.scale;
        }
        if self.page == Page::Home {
            self.home_poster(canvas, view, skin, settings, update, mouse);
            self.notice_line(canvas, view);
            canvas.shift = shift;
            canvas.scale = 1.0;
            return;
        }
        self.library_page(canvas, view, skin, settings, update, mouse);
        self.notice_line(canvas, view);
        canvas.shift = shift;
        canvas.scale = 1.0;
    }

    /// The one-line notice, such as why the game didn't start.
    fn notice_line(&self, canvas: &mut Canvas<'_>, view: View) {
        if let Some(message) = &self.message {
            // Keep errors above the footer and within the window, including
            // unbroken server addresses and OAuth diagnostics.
            let lines = wrap(canvas, message, view.width - 2.0 * LEFT - 12.0);
            let shown = lines.len().min(3);
            let y = view.height - 29.0 - shown as f32 * 11.0;
            panel(
                canvas,
                [LEFT, y - 5.0, view.width - LEFT, y + shown as f32 * 11.0],
            );
            for (i, line) in lines.iter().take(shown).enumerate() {
                let line = fit(canvas, line, view.width - 2.0 * LEFT - 12.0, 1.0);
                mc(
                    canvas,
                    &line,
                    LEFT + 6.0,
                    y + i as f32 * 11.0,
                    1.0,
                    0xFFF2_E3C0,
                );
            }
        }
    }

    /// The record-library home: authored sleeves, quiet editorial navigation,
    /// and a single paper Play ticket. Values and click targets remain live.
    fn home_poster(
        &self,
        canvas: &mut Canvas<'_>,
        view: View,
        skin: &dyn Fn(u128) -> Option<u32>,
        settings: &Settings,
        update: &Status,
        mouse: (f32, f32),
    ) {
        use crate::art::{Image, Skin, Slice, Theme};
        use crate::sysfont::Weight;
        const CREAM: u32 = 0xFFF2_E3C0;
        const QUIET: u32 = 0xFFB9_AD94;
        const INK: u32 = 0xFF1B_1B19;
        let home = home_layout(view);
        let k = (view.width / 1671.0).min(view.height / 941.0);
        let (ox, oy) = (
            (view.width - 1671.0 * k) / 2.0,
            (view.height - 941.0 * k) / 2.0,
        );
        let p = |[x, y]: [f32; 2]| [ox + x * k, oy + y * k];
        let text = |c: &mut Canvas<'_>,
                    value: &str,
                    at: [f32; 2],
                    size: f32,
                    weight: Weight,
                    color: u32| {
            let [x, y] = p(at);
            c.system_text(value, x, y, size * k, weight, color);
        };
        let rule = |c: &mut Canvas<'_>, y: f32| {
            let [x0, y0] = p([1135.0, y]);
            let [x1, _] = p([1611.0, y]);
            c.rect(x0, y0, x1, y0 + k, 0x99F2_E3C0);
        };
        let over = |r| inside(r, mouse);
        let [bx, by] = p([68.0, 29.0]);
        canvas.art(Image::Mark, [bx, by, bx + 55.0 * k, by + 49.0 * k], 1.0);
        text(
            canvas,
            "BOB CLIENT",
            [174.0, 24.0],
            52.0,
            Weight::Display,
            CREAM,
        );
        text(canvas, "/ 1.8.9", [398.0, 39.0], 24.0, Weight::Mono, CREAM);
        let [rx, ry] = p([50.0, 97.0]);
        let [rr, _] = p([1621.0, 97.0]);
        canvas.rect(rx, ry, rr, ry + k, 0x99F2_E3C0);
        // Real isolated covers, not a screenshot of a library or blank squares.
        for (image, corners) in [
            (
                Image::LaunchSleeve(0),
                [[94.0, 292.0], [337.0, 263.0], [300.0, 837.0], [31.0, 808.0]],
            ),
            (
                Image::LaunchSleeve(1),
                [
                    [824.0, 280.0],
                    [1043.0, 323.0],
                    [1082.0, 806.0],
                    [858.0, 827.0],
                ],
            ),
            (
                Image::Hero,
                [
                    [307.0, 193.0],
                    [848.0, 224.0],
                    [882.0, 848.0],
                    [286.0, 863.0],
                ],
            ),
        ] {
            let lift = if image == Image::Hero && over(home.hero) {
                2.0
            } else {
                0.0
            };
            canvas.art_corners(image, corners.map(|[x, y]| p([x, y - lift])), 1.0);
        }
        text(
            canvas,
            "MINECRAFT JAVA",
            [1138.0, 160.0],
            23.0,
            Weight::Mono,
            CREAM,
        );
        text(
            canvas,
            "1.8.9",
            [1138.0, 178.0],
            166.0,
            Weight::Display,
            CREAM,
        );
        rule(canvas, 355.0);
        rule(canvas, 416.0);
        text(canvas, "SERVER", [1147.0, 374.0], 22.0, Weight::Mono, QUIET);
        let server = settings
            .servers
            .get(self.selected)
            .map_or("Add a server", |(name, _)| name.as_str());
        let font = 42.0 * k;
        let width = canvas.system_width(server, font, Weight::Display);
        let size = font.min(235.0 * k / width.max(1.0) * font);
        let [sx, sy] = p([1300.0, 363.0]);
        canvas.system_text(
            server,
            sx,
            sy,
            size,
            Weight::Display,
            if over(home.server) {
                0xFF7B_94FF
            } else {
                CREAM
            },
        );
        text(canvas, "→", [1576.0, 367.0], 31.0, Weight::Mono, CREAM);
        let mut launch = home.launch;
        if over(launch) {
            launch[1] -= 2.0 * k;
            launch[3] -= 2.0 * k;
        }
        canvas.art(Image::PlayTicket, launch, 1.0);
        let account = self.account();
        let account_label = match &account {
            Account::SignedIn(session) => session.profile.username.as_str(),
            Account::Checking => "Checking...",
            Account::Waiting { .. } => "Signing in...",
            _ => "Sign in",
        };
        if let Account::SignedIn(session) = &account
            && let Some(layer) = skin(session.profile.uuid)
        {
            face(
                canvas,
                layer,
                home.account[0] - 27.0 * k,
                home.account[1] + 20.0 * k,
                22.0 * k,
            );
        }
        let account_size = 22.0 * k;
        let account_width = canvas.system_width(account_label, account_size, Weight::Mono);
        canvas.system_text(
            account_label,
            home.account[2] - account_width.min(home.account[2] - home.account[0]),
            home.account[1] + 16.0 * k,
            account_size
                .min((home.account[2] - home.account[0]) / account_width.max(1.0) * account_size),
            Weight::Mono,
            if over(home.account) {
                0xFF7B_94FF
            } else {
                CREAM
            },
        );
        text(canvas, "···", [1374.0, 41.0], 25.0, Weight::Mono, QUIET);
        let state = match &account {
            Account::SignedIn(session) => format!("Signed in as {}", session.profile.username),
            Account::SignedOut => "Sign in for online play".to_owned(),
            Account::Checking => "Checking your account...".to_owned(),
            Account::Waiting { code, .. } => format!("Enter {code}"),
            Account::Failed(_) => "Sign-in problem — try again".to_owned(),
        };
        text(canvas, &state, [1147.0, 605.0], 21.0, Weight::Mono, QUIET);
        if self.live(Target::Copy, update) {
            text(
                canvas,
                "Copy code →",
                [1435.0, 605.0],
                18.0,
                Weight::Mono,
                0xFF7B_94FF,
            );
        }
        let detail = match &account {
            Account::Waiting { uri, .. } => Some(uri.trim_start_matches("https://").to_owned()),
            Account::Failed(reason) => Some(reason.clone()),
            _ => None,
        };
        if let Some(detail) = detail {
            let font = 18.0 * k;
            let width = canvas.system_width(&detail, font, Weight::Mono);
            let [x, y] = p([1147.0, 638.0]);
            canvas.system_text(
                &detail,
                x,
                y,
                font.min(450.0 * k / width.max(1.0) * font),
                Weight::Mono,
                QUIET,
            );
        }
        rule(canvas, 667.0);
        rule(canvas, 728.0);
        rule(canvas, 788.0);
        for (r, y, index, label) in [
            (home.mods, 676.0, "02", "MODS"),
            (home.settings, 737.0, "03", "SETTINGS"),
        ] {
            let color = if over(r) { 0xFF7B_94FF } else { CREAM };
            text(canvas, index, [1147.0, y + 8.0], 24.0, Weight::Mono, QUIET);
            text(canvas, label, [1215.0, y], 37.0, Weight::Display, color);
            text(canvas, "→", [1576.0, y + 5.0], 30.0, Weight::Mono, color);
        }
        let label = update.label();
        let size = 19.0 * k;
        let width = canvas.system_width(&label, size, Weight::Mono);
        let [ux, uy] = p([1147.0, 837.0]);
        canvas.system_text(
            &label,
            ux,
            uy,
            size.min(450.0 * k / width.max(1.0) * size),
            Weight::Mono,
            QUIET,
        );
        if self.account_menu {
            canvas.art_slice(
                Slice::of(Theme::Paper, Skin::Plate),
                home.sign_out,
                0.3,
                1.0,
            );
            let r = home.sign_out;
            canvas.system_text(
                "Sign out →",
                r[0] + 12.0 * k,
                r[1] + 9.0 * k,
                22.0 * k,
                Weight::Body,
                INK,
            );
        }
    }

    fn library_page(
        &self,
        c: &mut Canvas<'_>,
        view: View,
        skin: &dyn Fn(u128) -> Option<u32>,
        settings: &Settings,
        update: &Status,
        mouse: (f32, f32),
    ) {
        use crate::art::{Image, Slice};
        use crate::menu::poster::controls as kit;
        use crate::sysfont::Weight as W;
        const CREAM: u32 = 0xFFF2_E3C0;
        const INK: u32 = 0xFF2A_2118;
        const MUTED: u32 = 0xFF776B58;
        const BLUE: u32 = 0xFF2645D9;
        let l = Library::new(view);
        let k = l.k;
        let targets = self.targets(view, settings);
        let rect = |t| targets.iter().find(|(v, _)| *v == t).map(|(_, r)| *r);
        let over = |r| inside(r, mouse);
        c.art(Image::Mark, l.r([68.0, 29.0, 123.0, 78.0]), 1.0);
        l.text(c, "BOB CLIENT", 174.0, 24.0, 52.0, W::Display, CREAM);
        l.text(c, "/ 1.8.9", 398.0, 39.0, 24.0, W::Mono, CREAM);
        let r = l.r([50.0, 97.0, 1621.0, 98.0]);
        c.rect(r[0], r[1], r[2], r[3], 0x99F2E3C0);
        let account = self.account();
        let label = match &account {
            Account::SignedIn(_) => "Sign out",
            Account::Checking => "Checking...",
            Account::Waiting { .. } => "Waiting...",
            Account::Failed(_) => "Retry sign in",
            _ => "Sign in",
        };
        let a = home_layout(view).account;
        let font = 22.0 * k;
        let width = c.system_width(label, font, W::Mono);
        c.system_text(label, a[2] - width, a[1] + 16.0 * k, font, W::Mono, CREAM);
        if let Account::SignedIn(session) = &account
            && let Some(layer) = skin(session.profile.uuid)
        {
            face(c, layer, a[0] - 30.0 * k, a[1] + 17.0 * k, 24.0 * k);
        }
        if let Account::Waiting { code, .. } = &account
            && let Some(r) = rect(Target::Copy)
        {
            c.system_text(
                &format!("Copy {code} →"),
                r[0],
                r[1] + 15.0 * k,
                19.0 * k,
                W::Mono,
                CREAM,
            );
        }
        let account_detail = match &account {
            Account::Waiting { uri, .. } => {
                Some((uri.trim_start_matches("https://").to_owned(), CREAM))
            }
            Account::Failed(reason) => Some((reason.clone(), 0xFFE0432B)),
            _ => None,
        };
        if let Some((mut detail, color)) = account_detail {
            let font = 16.0 * k;
            if c.system_width(&detail, font, W::Mono) > 500.0 * k {
                while !detail.is_empty()
                    && c.system_width(&format!("{detail}…"), font, W::Mono) > 500.0 * k
                {
                    detail.pop();
                }
                detail.push('…');
            }
            l.text(c, &detail, 1110.0, 108.0, 16.0, W::Mono, color);
        }
        c.art_fit(
            Image::Library(self.page as u8 - 1),
            l.r([75.0, 142.0, 367.0, 537.0]),
            1.0,
        );
        for (i, page) in Page::ALL.iter().enumerate() {
            let r = nav(i, view);
            let on = *page == self.page;
            let color = if on || over(r) { CREAM } else { 0xFFA89C87 };
            let y = r[1] + 9.0 * k;
            c.system_text(&format!("{:02}", i + 1), r[0], y, 19.0 * k, W::Mono, color);
            c.system_text(
                page.label(),
                r[0] + 55.0 * k,
                y - 4.0 * k,
                30.0 * k,
                W::Display,
                color,
            );
            if on {
                c.art(
                    Image::Refined(crate::art::refinements::KEYS[3]),
                    [
                        r[0] + 55.0 * k,
                        r[3] - 5.0 * k,
                        r[2] - 10.0 * k,
                        r[3] - 2.0 * k,
                    ],
                    1.0,
                );
            }
        }
        l.text(
            c,
            &self.page.label().to_uppercase(),
            460.0,
            134.0,
            64.0,
            W::Display,
            CREAM,
        );
        let paper = sheet(view);
        c.art_slice(
            Slice {
                layer: 15,
                us: [0.0, 80.0, 944.0, 1024.0],
                vs: [0.0, 80.0, 915.0, 995.0],
                edges: [80.0; 4],
            },
            paper,
            k * 0.5,
            1.0,
        );
        let row_rule = |c: &mut Canvas<'_>, r: [f32; 4]| {
            c.rect(r[0], r[3] + 3.0 * k, r[2], r[3] + 4.0 * k, 0x302A2118)
        };
        match self.page {
            Page::Servers => {
                for &(target, r) in &targets {
                    let Target::Server(i) = target else { continue };
                    let (name, address) = &settings.servers[i];
                    let on = i == self.selected;
                    let color = if on { BLUE } else { INK };
                    c.system_text(
                        name,
                        r[0] + 16.0 * k,
                        r[1] + 3.0 * k,
                        28.0 * k,
                        W::Label,
                        color,
                    );
                    c.system_text(
                        address,
                        r[0] + 16.0 * k,
                        r[1] + 36.0 * k,
                        18.0 * k,
                        W::Mono,
                        MUTED,
                    );
                    let state = self.state(settings, i);
                    let status = match state {
                        Some(State::Online(info)) => {
                            format!("{} players · {} ms", thousands(info.online), info.ping_ms)
                        }
                        Some(State::Pinging) => "Connecting...".to_owned(),
                        _ => "Unavailable".to_owned(),
                    };
                    let font = 17.0 * k;
                    let width = c.system_width(&status, font, W::Mono);
                    c.system_text(
                        &status,
                        r[2] - 70.0 * k - width,
                        r[1] + 24.0 * k,
                        font,
                        W::Mono,
                        MUTED,
                    );
                    if (on || over(r))
                        && let Some(remove) = rect(Target::Remove(i))
                    {
                        c.system_text("×", remove[0] + 5.0 * k, remove[1], 24.0 * k, W::Body, INK);
                    }
                    if on {
                        let x = r[0] + 2.0 * k;
                        c.rect(x, r[1] + 4.0 * k, x + 3.0 * k, r[3] - 4.0 * k, BLUE);
                    }
                    row_rule(c, r);
                }
                if let Some(r) = rect(Target::Field) {
                    library_control(c, kit::VALUE_BOX, r, k);
                    let value = self
                        .field
                        .as_ref()
                        .map_or("Add a server address".to_owned(), |s| format!("{s}|"));
                    let font = 21.0 * k;
                    let width = c.system_width(&value, font, W::Mono);
                    c.system_text(
                        &value,
                        r[0] + 12.0 * k,
                        r[1] + 11.0 * k,
                        font.min((r[2] - r[0] - 24.0 * k) / width.max(1.0) * font),
                        W::Mono,
                        INK,
                    );
                }
                for (t, label) in [(Target::Add, "Add"), (Target::Play, "PLAY")] {
                    if let Some(r) = rect(t) {
                        library_control(
                            c,
                            if t == Target::Play {
                                kit::POSITION_BUTTON
                            } else {
                                kit::RESET_BUTTON
                            },
                            r,
                            k,
                        );
                        let font = if t == Target::Play { 30.0 } else { 22.0 } * k;
                        let w = c.system_width(label, font, W::Label);
                        c.system_text(
                            label,
                            (r[0] + r[2] - w) / 2.0,
                            r[1] + 9.0 * k,
                            font,
                            W::Label,
                            if t == Target::Play { CREAM } else { INK },
                        );
                        if t == Target::Play {
                            c.system_text(
                                "→",
                                r[2] - 40.0 * k,
                                r[1] + 9.0 * k,
                                27.0 * k,
                                W::Mono,
                                CREAM,
                            );
                        }
                    }
                }
            }
            Page::Mods | Page::Settings => {
                let mods = self.page == Page::Mods;
                let count = if mods { MODS.len() } else { SETTINGS.len() };
                for i in 0..count {
                    let (r, control) = line(
                        paper,
                        i,
                        if mods { 8 } else { 4 },
                        if mods { MOD_BUTTON } else { SETTING_BUTTON },
                    );
                    let (title, value) = if mods {
                        (MODS[i].title(), MODS[i].value(settings))
                    } else {
                        (SETTINGS[i].title(), SETTINGS[i].value(settings))
                    };
                    c.system_text(title, r[0], r[1] + 12.0 * k, 23.0 * k, W::Label, INK);
                    match value {
                        Value::Switch(on) => {
                            let w = 57.0 * k;
                            let h = 29.0 * k;
                            let mid = (r[1] + r[3]) / 2.0;
                            c.art(
                                Image::Poster(8, if on { kit::TOGGLE_ON } else { kit::TOGGLE_OFF }),
                                [control[2] - w, mid - h / 2.0, control[2], mid + h / 2.0],
                                1.0,
                            );
                            let diameter = 24.0 * k;
                            let thumb_x = if on {
                                control[2] - 2.5 * k - diameter
                            } else {
                                control[2] - w + 2.5 * k
                            };
                            c.art(
                                Image::Poster(8, kit::TOGGLE_KNOB),
                                [
                                    thumb_x,
                                    mid - diameter / 2.0,
                                    thumb_x + diameter,
                                    mid + diameter / 2.0,
                                ],
                                1.0,
                            );
                        }
                        Value::Choice(value) => {
                            library_control(c, kit::VALUE_BOX, control, k);
                            let font = 21.0 * k;
                            let width = c.system_width(&value, font, W::Body);
                            let font = font
                                .min((control[2] - control[0] - 35.0 * k) / width.max(1.0) * font);
                            let width = c.system_width(&value, font, W::Body);
                            c.system_text(
                                &value,
                                (control[0] + control[2] - width) / 2.0,
                                control[1] + 9.0 * k,
                                font,
                                W::Body,
                                INK,
                            );
                            if !mods {
                                c.system_text(
                                    "‹",
                                    control[0] + 6.0 * k,
                                    control[1] + 6.0 * k,
                                    24.0 * k,
                                    W::Body,
                                    INK,
                                );
                                c.system_text(
                                    "›",
                                    control[2] - 15.0 * k,
                                    control[1] + 6.0 * k,
                                    24.0 * k,
                                    W::Body,
                                    INK,
                                );
                            }
                        }
                    }
                    row_rule(c, r);
                }
                if mods {
                    l.text(
                        c,
                        "All 53 records · Right Shift in game",
                        493.0,
                        805.0,
                        19.0,
                        W::Mono,
                        MUTED,
                    );
                } else {
                    l.text(c, &update.label(), 493.0, 800.0, 18.0, W::Mono, MUTED);
                    if matches!(update, Status::Ready(_))
                        && let Some(r) = rect(Target::Restart)
                    {
                        library_control(c, kit::RESET_BUTTON, r, k);
                        c.system_text(
                            "Restart",
                            r[0] + 24.0 * k,
                            r[1] + 11.0 * k,
                            22.0 * k,
                            W::Body,
                            INK,
                        );
                    }
                }
            }
            Page::News => {
                let index = self.news_page.min(self.news.len().saturating_sub(1));
                if let Some(entry) = self.news.get(index) {
                    let x = paper[0] + 34.0 * k;
                    let room = paper[2] - x - 40.0 * k;
                    let title_size = 38.0 * k;
                    let tw = c.system_width(&entry.title, title_size, W::Display);
                    c.system_text(
                        &entry.title,
                        x,
                        paper[1] + 30.0 * k,
                        title_size.min(room / tw.max(1.0) * title_size),
                        W::Display,
                        INK,
                    );
                    let mut y = paper[1] + 95.0 * k;
                    for para in &entry.lines {
                        let mut line = String::new();
                        for word in para.split_whitespace() {
                            let candidate = if line.is_empty() {
                                word.to_owned()
                            } else {
                                format!("{line} {word}")
                            };
                            if c.system_width(&candidate, 24.0 * k, W::Body) > room
                                && !line.is_empty()
                            {
                                if y < paper[3] - 85.0 * k {
                                    c.system_text(&line, x, y, 24.0 * k, W::Body, INK);
                                }
                                y += 32.0 * k;
                                line = word.to_owned();
                            } else {
                                line = candidate;
                            }
                        }
                        if !line.is_empty() && y < paper[3] - 85.0 * k {
                            c.system_text(&line, x, y, 24.0 * k, W::Body, INK);
                        }
                        y += 50.0 * k;
                    }
                }
                l.text(
                    c,
                    &format!("{:02} / {:02}", index + 1, self.news.len().max(1)),
                    493.0,
                    800.0,
                    20.0,
                    W::Mono,
                    MUTED,
                );
                for (t, label) in [(Target::NewsBack, "←"), (Target::NewsNext, "→")] {
                    if let Some(r) = rect(t) {
                        library_control(c, kit::RESET_BUTTON, r, k);
                        c.system_text(
                            label,
                            r[0] + 17.0 * k,
                            r[1] + 8.0 * k,
                            24.0 * k,
                            W::Mono,
                            INK,
                        );
                    }
                }
            }
            Page::Home => {}
        }
    }
}

/// Bundled poster typography for launcher notices.
fn mc(canvas: &mut Canvas<'_>, text: &str, x: f32, y: f32, size: f32, color: u32) -> f32 {
    let font = 8.0 * size;
    canvas.system_text(text, x, y, font, crate::sysfont::Weight::Body, color);
    canvas.system_width(text, font, crate::sysfont::Weight::Body)
}

/// Fit dynamic labels without shrinking the pixel font or splitting UTF-8.
fn fit(canvas: &Canvas<'_>, text: &str, width: f32, size: f32) -> String {
    if mc_width(canvas, text, size) <= width {
        return text.to_owned();
    }
    let suffix = "...";
    if mc_width(canvas, suffix, size) > width {
        return String::new();
    }
    let mut label = text.to_owned();
    while !label.is_empty() && mc_width(canvas, &(label.clone() + suffix), size) > width {
        label.pop();
    }
    label.push_str(suffix);
    label
}

fn mc_width(canvas: &Canvas<'_>, text: &str, size: f32) -> f32 {
    canvas.system_width(text, 8.0 * size, crate::sysfont::Weight::Body)
}

/// Printed stock behind a launcher notice.
fn panel(canvas: &mut Canvas<'_>, r: [f32; 4]) {
    canvas.art_frame(crate::art::Control::Panel, inset(r, -6.0), 10.0, 1.0);
}

/// `12345` as `12,345`.
fn thousands(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Split `text` into lines no wider than `width` in Minecraft's font.
fn wrap(canvas: &Canvas<'_>, text: &str, width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if !line.is_empty() && mc_width(canvas, &candidate, 1.0) > width {
            lines.push(std::mem::replace(&mut line, word.to_owned()));
        } else {
            line = candidate;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn inset([x0, y0, x1, y1]: [f32; 4], by: f32) -> [f32; 4] {
    [x0 + by, y0 + by, x1 - by, y1 - by]
}

/// A skin's face, `side` units square at (x, y).
fn face(canvas: &mut Canvas<'_>, layer: u32, x: f32, y: f32, side: f32) {
    let base = canvas.scale;
    let k = side / 8.0;
    canvas.scale = base * k;
    canvas.skin_face(layer, x / k, y / k);
    canvas.scale = base;
}

/// Put `text` on the clipboard.
fn copy(text: &str) {
    use std::io::Write;
    if let Ok(mut child) = std::process::Command::new("/usr/bin/pbcopy")
        .stdin(std::process::Stdio::piped())
        .spawn()
    {
        if let Some(stdin) = child.stdin.as_mut() {
            let _ = stdin.write_all(text.as_bytes());
        }
        let _ = child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::KeyCode;

    #[test]
    fn page_entrance_settles_and_reduced_motion_skips_it() {
        let mut launcher = Launcher::with(Account::SignedOut);
        let mut settings = Settings::default();
        launcher.started = std::time::Instant::now() - std::time::Duration::from_secs(1);
        assert_eq!(launcher.entrance_offset(&settings), 0.0);
        assert_eq!(launcher.started, *crate::ui_motion::IDLE);
        assert_eq!(launcher.entrance_offset(&settings), 0.0);
        launcher.change_page(Page::Servers);
        assert_eq!(launcher.started, *crate::ui_motion::PENDING);
        settings.lyrics.extras[12] = 1;
        assert_eq!(launcher.entrance_offset(&settings), 0.0);
        assert_eq!(launcher.started, *crate::ui_motion::IDLE);
    }

    fn offline() -> Launcher {
        Launcher::with(Account::SignedOut)
    }

    fn find(targets: &[(Target, [f32; 4])], target: Target) -> [f32; 4] {
        targets
            .iter()
            .find(|(t, _)| *t == target)
            .unwrap_or_else(|| panic!("{target:?}"))
            .1
    }

    /// The GUI-pixel point at the centre of a design-unit rect.
    fn centre(layout: Layout, r: [f32; 4]) -> (f32, f32) {
        let s = view(layout).scale;
        (s * (r[0] + r[2]) / 2.0, s * (r[1] + r[3]) / 2.0)
    }

    #[test]
    fn addresses_parse_hosts_and_ports() {
        assert_eq!(
            address("mc.hypixel.net"),
            Some(("mc.hypixel.net".into(), 25565))
        );
        assert_eq!(
            address(" Play.Example.com:25570 "),
            Some(("play.example.com".into(), 25570))
        );
        assert_eq!(address("localhost"), Some(("localhost".into(), 25565)));
        for bad in ["", "host:0", "host:x", "a b", "-x;rm", ":25565"] {
            assert_eq!(address(bad), None, "{bad:?}");
        }
        assert!(local("localhost") && local("127.0.0.1") && !local("mc.hypixel.net"));
    }

    #[test]
    fn units_are_whole_pixels_and_every_page_fits() {
        for (size, backing, scale) in [
            ((640, 480), 1.0, 0),
            ((1440, 900), 2.0, 0),
            ((1920, 1200), 2.0, 0),
            ((1920, 1200), 2.0, 3),
            ((2880, 1800), 2.0, 0),
            ((3456, 2234), 2.0, 0),
        ] {
            let layout = Layout::new(size, backing, scale);
            let v = view(layout);
            let pixels = v.scale * layout.factor as f32;
            assert!((pixels - pixels.round()).abs() < 1e-4, "{size:?} {pixels}");
            assert!(v.width >= 479.0 && v.height >= 299.0, "{size:?} {v:?}");
            for page in Page::ALL {
                let targets = geometry(page, v, 40, 0);
                for (target, r) in &targets {
                    assert!(
                        r[0] >= 0.0 && r[1] >= 0.0 && r[2] <= v.width && r[3] <= v.height,
                        "{size:?} {page:?} {target:?} {r:?}"
                    );
                }
                let solid: Vec<_> = targets
                    .iter()
                    .filter(|(t, _)| {
                        matches!(
                            t,
                            Target::Nav(_)
                                | Target::Server(_)
                                | Target::Mod(_)
                                | Target::Play
                                | Target::Setting(_, 0)
                                | Target::Field
                                | Target::Add
                        )
                    })
                    .collect();
                for (i, (a, ra)) in solid.iter().enumerate() {
                    for (b, rb) in &solid[i + 1..] {
                        let apart =
                            ra[2] <= rb[0] || rb[2] <= ra[0] || ra[3] <= rb[1] || rb[3] <= ra[1];
                        assert!(apart, "{size:?} {page:?} {a:?} {ra:?} / {b:?} {rb:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_hotbar_and_number_keys_switch_pages_and_rows_change_settings() {
        let layout = Layout::new((1920, 1200), 2.0, 0);
        let v = view(layout);
        let mut launcher = offline();
        let mut settings = Settings::default();
        let off = Status::Off;
        let targets = geometry(Page::Home, v, 3, 0);
        let mods = centre(layout, find(&targets, Target::Nav(Page::Mods)));
        launcher.click(layout, mods, &mut settings, &off);
        assert_eq!(launcher.page, Page::Mods);
        launcher.key(KeyCode::Digit2, Some("2"), &mut settings);
        assert_eq!(launcher.page, Page::Servers);
        launcher.key(KeyCode::Digit4, Some("4"), &mut settings);
        assert_eq!(launcher.page, Page::Mods);
        // The first Mods row is Keystrokes, on by default.
        assert!(settings.hud(HudKind::Keystrokes).enabled);
        let targets = geometry(Page::Mods, v, 3, 0);
        let keystrokes = centre(layout, find(&targets, Target::Mod(0)));
        launcher.click(layout, keystrokes, &mut settings, &off);
        assert!(!settings.hud(HudKind::Keystrokes).enabled);
        // Settings: the right half of a stepper raises, the left lowers.
        launcher.page = Page::Settings;
        let targets = geometry(Page::Settings, v, 3, 0);
        let fov = settings.video.fov;
        let raise = centre(layout, find(&targets, Target::Setting(0, 1)));
        launcher.click(layout, raise, &mut settings, &off);
        assert_eq!(settings.video.fov, fov + 5.0);
        let lower = centre(layout, find(&targets, Target::Setting(0, -1)));
        launcher.click(layout, lower, &mut settings, &off);
        assert_eq!(settings.video.fov, fov);
        for _ in 0..30 {
            SETTINGS[0].step(&mut settings, 1);
        }
        assert_eq!(settings.video.fov, 110.0);
        let limit = SETTINGS
            .iter()
            .position(|s| *s == Setting::FrameLimit)
            .unwrap();
        for _ in 0..9 {
            SETTINGS[limit].step(&mut settings, 1);
        }
        assert_eq!(settings.toggles.fps_limit, u32::MAX);
        // Restart only answers once an update is installed.
        let restart = centre(layout, find(&targets, Target::Restart));
        let up_to_date = Status::UpToDate;
        assert_eq!(
            launcher.click(layout, restart, &mut settings, &up_to_date),
            None
        );
        let ready = Status::Ready("abc".into());
        assert_eq!(
            launcher.click(layout, restart, &mut settings, &ready),
            Some(Action::Restart)
        );
    }

    #[test]
    fn playing_needs_a_sign_in_except_on_this_mac() {
        let layout = Layout::new((1440, 900), 2.0, 0);
        let mut settings = Settings::default();
        let mut launcher = offline();
        let first = settings.servers[0].1.clone();
        assert!(!local(&address(&first).unwrap().0));
        assert_eq!(launcher.play(&settings), None);
        assert!(launcher.message.is_some());
        let mac = settings
            .servers
            .iter()
            .position(|(_, a)| a == "localhost")
            .unwrap();
        launcher.selected = mac;
        assert_eq!(
            launcher.play(&settings),
            Some(Action::Play("localhost".into(), 25565))
        );
        // On the Servers page, typing an address and pressing Enter adds
        // and selects it; digits typed there are the address's, not pages.
        launcher.page = Page::Servers;
        let targets = launcher.targets(view(layout), &settings);
        let field = centre(layout, find(&targets, Target::Field));
        launcher.click(layout, field, &mut settings, &Status::Off);
        assert!(launcher.typing());
        launcher.key(KeyCode::KeyA, Some("na.minemen.club:25566"), &mut settings);
        launcher.key(KeyCode::Digit1, Some("1"), &mut settings);
        assert_eq!(launcher.page, Page::Servers);
        launcher.key(KeyCode::Backspace, None, &mut settings);
        launcher.key(KeyCode::Enter, None, &mut settings);
        assert!(!launcher.typing());
        assert_eq!(settings.servers.last().unwrap().1, "na.minemen.club:25566");
        assert_eq!(launcher.selected, settings.servers.len() - 1);
        // A long list scrolls so the selection stays on screen.
        for i in 0..20 {
            settings
                .servers
                .push((format!("s{i}"), format!("s{i}.example.com")));
        }
        launcher.selected = settings.servers.len() - 1;
        let targets = launcher.targets(view(layout), &settings);
        find(&targets, Target::Server(launcher.selected));
    }

    #[test]
    fn news_reads_titles_and_lines_and_pages_stop_at_the_ends() {
        let entries = news(include_str!("../NEWS.md"));
        assert!(entries.len() >= 3);
        assert_eq!(entries[0].title, "Your client, on record");
        assert!(
            entries
                .iter()
                .all(|e| !e.lines.is_empty() && !e.title.is_empty())
        );
        assert_eq!(
            news("# Head\nintro\n## One\n- a\n- b\n## Two\n- c"),
            vec![
                Entry {
                    title: "One".into(),
                    lines: vec!["a".into(), "b".into()],
                },
                Entry {
                    title: "Two".into(),
                    lines: vec!["c".into()],
                },
            ]
        );
        let layout = Layout::new((1920, 1200), 2.0, 0);
        let mut launcher = offline();
        let mut settings = Settings::default();
        launcher.page = Page::News;
        let targets = geometry(Page::News, view(layout), 3, 0);
        let (back, next) = (
            centre(layout, find(&targets, Target::NewsBack)),
            centre(layout, find(&targets, Target::NewsNext)),
        );
        launcher.click(layout, back, &mut settings, &Status::Off);
        assert_eq!(launcher.news_page, 0);
        for _ in 0..20 {
            launcher.click(layout, next, &mut settings, &Status::Off);
        }
        assert_eq!(launcher.news_page, launcher.news.len() - 1);
        assert_eq!(thousands(41203), "41,203");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1_000_000), "1,000,000");
    }
}
