//! Persisted client settings: mod toggles, HUD placement and display options,
//! stored as JSON beside the client's other data. Unknown or malformed
//! values fall back to defaults, so a damaged file never blocks a launch.
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};

/// HUD mods, in menu order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudKind {
    Keystrokes,
    Cps,
    Fps,
    Armor,
    Potions,
    Coordinates,
    Ping,
    Clock,
    Direction,
    /// Arrows, pearls, golden apples and healing and speed potions carried.
    Items,
    /// Bed Wars: iron, gold, diamonds and emeralds carried.
    Resources,
    Saturation,
    /// The held item and its durability.
    Held,
    Server,
    Pack,
    Memory,
    Day,
    Combo,
    /// Ender pearl and golden apple timers.
    Cooldowns,
    /// A stopwatch on its own key.
    Stopwatch,
    /// Time played this session.
    Playtime,
    /// Bridge Trainer's graph; shown by its mode, not its own switch.
    Bridge,
    /// The Lyrics card; shown by the Lyrics style.
    Lyrics,
}

impl HudKind {
    pub const ALL: [HudKind; 23] = [
        HudKind::Keystrokes,
        HudKind::Cps,
        HudKind::Fps,
        HudKind::Armor,
        HudKind::Potions,
        HudKind::Coordinates,
        HudKind::Ping,
        HudKind::Clock,
        HudKind::Direction,
        HudKind::Items,
        HudKind::Resources,
        HudKind::Saturation,
        HudKind::Held,
        HudKind::Server,
        HudKind::Pack,
        HudKind::Memory,
        HudKind::Day,
        HudKind::Combo,
        HudKind::Cooldowns,
        HudKind::Stopwatch,
        HudKind::Playtime,
        HudKind::Bridge,
        HudKind::Lyrics,
    ];

    pub fn key(self) -> &'static str {
        match self {
            HudKind::Keystrokes => "keystrokes",
            HudKind::Cps => "cps",
            HudKind::Fps => "fps",
            HudKind::Armor => "armor",
            HudKind::Potions => "potions",
            HudKind::Coordinates => "coordinates",
            HudKind::Ping => "ping",
            HudKind::Clock => "clock",
            HudKind::Direction => "direction",
            HudKind::Items => "items",
            HudKind::Resources => "resources",
            HudKind::Saturation => "saturation",
            HudKind::Held => "held",
            HudKind::Server => "server",
            HudKind::Pack => "pack",
            HudKind::Memory => "memory",
            HudKind::Day => "day",
            HudKind::Combo => "combo",
            HudKind::Cooldowns => "cooldowns",
            HudKind::Stopwatch => "stopwatch",
            HudKind::Playtime => "playtime",
            HudKind::Bridge => "bridge",
            HudKind::Lyrics => "lyrics",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            HudKind::Keystrokes => "Keystrokes",
            HudKind::Cps => "CPS",
            HudKind::Fps => "FPS",
            HudKind::Armor => "Armor Status",
            HudKind::Potions => "Potion Effects",
            HudKind::Coordinates => "Coordinates",
            HudKind::Ping => "Ping",
            HudKind::Clock => "Clock",
            HudKind::Direction => "Direction HUD",
            HudKind::Items => "Item Counter",
            HudKind::Resources => "Bed Wars Resources",
            HudKind::Saturation => "Saturation",
            HudKind::Held => "Held Item Info",
            HudKind::Server => "Server Address",
            HudKind::Pack => "Pack Display",
            HudKind::Memory => "Memory",
            HudKind::Day => "Day Counter",
            HudKind::Combo => "Combo Counter",
            HudKind::Cooldowns => "Cooldowns",
            HudKind::Stopwatch => "Stopwatch",
            HudKind::Playtime => "Playtime",
            HudKind::Bridge => "Bridge Trainer",
            HudKind::Lyrics => "Lyrics",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&k| k == self).unwrap_or(0)
    }

    /// Default placement as a fraction of the screen (top-left corner).
    fn default_hud(self) -> Hud {
        let (enabled, x, y) = match self {
            HudKind::Keystrokes => (true, 0.005, 0.322),
            HudKind::Cps => (false, 1.0, 0.70),
            HudKind::Fps => (true, 1.0, 0.615),
            HudKind::Armor => (true, 0.005, 0.0085),
            HudKind::Potions => (true, 0.005, 0.86),
            HudKind::Coordinates => (false, 1.0, 0.01),
            HudKind::Ping => (true, 1.0, 0.785),
            HudKind::Clock => (false, 1.0, 0.19),
            HudKind::Direction => (false, 0.187, 0.277),
            HudKind::Items => (false, 0.205, 0.43),
            HudKind::Resources => (false, 0.36, 0.43),
            HudKind::Saturation => (false, 0.539, 0.42),
            HudKind::Held => (false, 0.539, 0.637),
            HudKind::Server => (false, 1.0, 0.36),
            HudKind::Pack => (false, 1.0, 0.445),
            HudKind::Memory => (false, 1.0, 0.53),
            HudKind::Day => (false, 1.0, 0.275),
            HudKind::Combo => (false, 0.539, 0.525),
            HudKind::Cooldowns => (false, 0.005, 0.74),
            HudKind::Stopwatch => (false, 1.0, 0.87),
            HudKind::Playtime => (false, 0.005, 0.66),
            HudKind::Bridge => (false, 0.54, 0.20),
            HudKind::Lyrics => (false, 0.187, 0.0075),
        };
        Hud {
            enabled,
            x,
            y,
            scale: 1.0,
            // The mockup's Armor card: black at 40%.
            opacity: if self == HudKind::Armor { 40 } else { 66 },
            ..Hud::LOOK
        }
    }
}

/// A saved index below `len`, or `fallback`.
fn small(value: Option<&Value>, len: usize, fallback: u8) -> u8 {
    value
        .and_then(Value::as_u64)
        .filter(|&v| v < len as u64)
        .map_or(fallback, |v| v as u8)
}

/// One HUD mod's state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hud {
    pub enabled: bool,
    /// Top-left corner as a fraction of the screen, 0 to 1.
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    /// Appearance (the poster sheet's Appearance tab): the text colour and
    /// the background's colour as indexes into `hud_mods`' palettes, the
    /// background on or off, its opacity in percent, and its corners (0 the
    /// theme's pixel corners, 1 soft, 2 square).
    pub text: u8,
    pub fill: u8,
    pub background: bool,
    pub opacity: u8,
    pub corners: u8,
    /// Armor's icons: 0 the poster set's pixel pieces with a percentage
    /// (the mockup), 1 the worn items themselves.
    pub style: u8,
}

impl Hud {
    /// The look every card starts with: cream text on the dark card.
    pub const LOOK: Hud = Hud {
        enabled: false,
        x: 0.0,
        y: 0.0,
        scale: 1.0,
        text: 0,
        fill: 0,
        background: true,
        opacity: 66,
        corners: 0,
        style: 0,
    };
}

/// Gameplay and display toggles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Toggles {
    pub zoom: bool,
    pub smooth_zoom: bool,
    pub toggle_sprint: bool,
    pub sprint_review: bool,
    pub fullbright: bool,
    /// Raw Input: mouse motion in device counts from GameController, before
    /// macOS's pointer acceleration (off: AppKit's accelerated motion, as vanilla).
    pub raw_input: bool,
    /// Keep Chunks: columns the server unloads inside the render distance stay
    /// drawn as last seen (a client-side chunk cache).
    pub keep_chunks: bool,
    /// Dynamic FOV: sprinting, speed and bows widen or narrow the view.
    pub dynamic_fov: bool,
    /// `GameSettings.invertMouse`.
    pub invert_mouse: bool,
    /// Apple's Metal Performance HUD (`MTL_HUD_ENABLED=1`), from the next launch.
    pub metal_hud: bool,
    /// Frame cap: 0 follows the display (vsync), otherwise frames per second;
    /// `u32::MAX` is unlimited.
    pub fps_limit: u32,
    /// The sidebar's red score numbers (vanilla shows them).
    pub scoreboard_numbers: bool,
    /// F3+H (`GameSettings.advancedItemTooltips`).
    pub advanced_tooltips: bool,
    /// Vanilla's game menu and options instead of the glass sheets.
    pub vanilla_menu: bool,
    /// Crosshair style: 0 vanilla, 1 gapped cross, 2 dot.
    pub crosshair: u8,
    /// Time Changer: 0 off (the server's time), else `TIMES` index.
    pub time_changer: u8,
    /// Clear Weather: no rain or snow drawn or heard, whatever the server says.
    pub clear_weather: bool,
    /// No Hurt Cam: taking damage doesn't tilt the camera or the hand.
    pub no_hurt_cam: bool,
    /// Nick Hider: your own name reads "You" in chat, the tab list and the
    /// sidebar.
    pub nick_hider: bool,
    /// TNT Timer: seconds left over primed TNT.
    pub tnt_timer: bool,
    /// Bridge Trainer: an index into `bridge::MODES` (Off, Melody, Graph,
    /// Both).
    pub bridge_trainer: u8,
    /// Bridge Trainer's pace: an index into `bridge::TARGETS`.
    pub bridge_target: u8,
    /// 1.7 Animations: the first-person item keeps swinging while in use.
    pub old_animations: bool,
    /// Low Fire: the first-person fire overlay sits lower.
    pub low_fire: bool,
    /// Own Nametag: your name over your own model in third person.
    pub own_nametag: bool,
    /// Armor Durability: the Armor card shows each piece's durability left.
    pub armor_durability: bool,
    /// Particle Multiplier: a `PARTICLE_MULTIPLIERS` index for hit bursts.
    pub particle_multiplier: u8,
    /// Hit Color: a `HIT_COLORS` index for hurt entities' flash.
    pub hit_color: u8,
    /// Glint Color: a `GLINT_COLORS` index for enchantment glint.
    pub glint_color: u8,
    /// The HUD cards' skin: a `HUD_THEMES` index, Ink by default.
    pub hud_theme: u8,
    /// Behind the launcher: 0 the still poster artwork, 1 the live island
    /// with your character on it (the default).
    pub launcher_scene: u8,
    /// Block outline style (`outline::STYLES`); 0 is vanilla's.
    pub outline: u8,
}

/// The largest render distance in chunks (OptiFine's 32; vanilla stops at 16).
pub const MAX_RENDER_DISTANCE: u8 = 32;

/// `GuiScreenChatOptions`' settings, as `GameSettings` keeps them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChatOptions {
    /// `EnumChatVisibility`: 0 shown, 1 commands only, 2 hidden.
    pub visibility: u8,
    pub colors: bool,
    pub links: bool,
    pub links_prompt: bool,
    pub opacity: f32,
    pub scale: f32,
    pub focused: f32,
    pub unfocused: f32,
    pub width: f32,
    pub reduced_debug: bool,
    /// Chat Timestamps: each message starts with the local time it arrived.
    pub timestamps: bool,
    /// Compact Chat: a message repeating the one before replaces it with a
    /// count.
    pub compact: bool,
}

impl Default for ChatOptions {
    fn default() -> Self {
        Self {
            visibility: 0,
            colors: true,
            links: true,
            links_prompt: true,
            opacity: 1.0,
            scale: 1.0,
            focused: 1.0,
            unfocused: 0.443_661_96,
            width: 1.0,
            reduced_debug: false,
            timestamps: false,
            compact: false,
        }
    }
}

impl ChatOptions {
    /// `GuiNewChat.calculateChatboxWidth`.
    pub fn box_width(&self) -> i32 {
        (self.width * 280.0 + 40.0).floor() as i32
    }

    /// `calculateChatboxHeight` / 9: the lines shown, focused or not.
    pub fn lines(&self, focused: bool) -> usize {
        let fraction = if focused {
            self.focused
        } else {
            self.unfocused
        };
        ((fraction * 160.0 + 20.0).floor() as usize) / 9
    }
}

/// Vanilla's video and control options the settings screen edits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Video {
    /// Vertical FOV, 30 to 110 (vanilla's settings range).
    pub fov: f32,
    /// `mouseSensitivity`, 0 to 1 (0.5 shows as 100%).
    pub sensitivity: f32,
    /// Chunks, 2 to [`MAX_RENDER_DISTANCE`].
    pub render_distance: u8,
    /// 0 automatic, otherwise the largest allowed scale up to it.
    pub gui_scale: u32,
    pub view_bobbing: bool,
    pub fullscreen: bool,
    /// Requested window dimensions in logical pixels, independent of fullscreen.
    pub window_size: [u32; 2],
    /// Vanilla's Graphics: Fancy (default) or Fast. Fast draws leaves as opaque
    /// cubes, which removes most of their GPU cost.
    pub fancy_graphics: bool,
    /// Render scale, percent of the window's pixels the world draws at (50 to
    /// 100 in steps of 5); the interface always draws at full resolution.
    pub render_scale: u8,
    /// `particleSetting`: 0 all, 1 decreased, 2 minimal.
    pub particles: u8,
    /// `gammaSetting`, 0 (Moody) to 1 (Bright).
    pub gamma: f32,
    /// `mipmapLevels`, 0 (off) to 4.
    pub mipmaps: u8,
    /// `renderClouds`: 0 off, 1 fast (fancy is not drawn yet).
    pub clouds: u8,
    /// `entityShadows`.
    pub entity_shadows: bool,
    /// Fog Culling: terrain sections wholly inside the fog (every point at or
    /// past the fog end) are not drawn; the sky shows where vanilla draws
    /// fog-coloured silhouettes.
    pub fog_culling: bool,
    /// Max FPS: with no frame limit, the CPU prepares the next frame while
    /// the GPU draws this one (two frames in flight) instead of waiting.
    pub max_fps: bool,
}

impl Default for Video {
    fn default() -> Self {
        Self {
            fov: 70.0,
            sensitivity: 0.5,
            render_distance: 8,
            gui_scale: 0,
            view_bobbing: true,
            fullscreen: false,
            window_size: [960, 600],
            fancy_graphics: true,
            render_scale: 100,
            particles: 0,
            gamma: 0.5,
            mipmaps: 4,
            clouds: 1,
            entity_shadows: true,
            fog_culling: true,
            max_fps: false,
        }
    }
}

impl Toggles {
    /// The selected HUD skin theme, or `None` for the plain cards.
    pub fn theme(&self) -> Option<crate::art::Theme> {
        crate::art::Theme::ALL
            .get(usize::from(self.hud_theme).checked_sub(1)?)
            .copied()
    }
}

/// Game-mode setups in the Mods menu's Modes tab: each shows exactly its own
/// HUD cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMode {
    BedWars,
    SkyWars,
    Duels,
    Bridge,
    Uhc,
    Practice,
}

impl GameMode {
    pub const ALL: [GameMode; 6] = [
        GameMode::BedWars,
        GameMode::SkyWars,
        GameMode::Duels,
        GameMode::Bridge,
        GameMode::Uhc,
        GameMode::Practice,
    ];

    pub fn title(self) -> &'static str {
        match self {
            GameMode::BedWars => "Bed Wars",
            GameMode::SkyWars => "SkyWars",
            GameMode::Duels => "Duels",
            GameMode::Bridge => "The Bridge",
            GameMode::Uhc => "UHC",
            GameMode::Practice => "Practice",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            GameMode::BedWars => "mode_bedwars",
            GameMode::SkyWars => "mode_skywars",
            GameMode::Duels => "mode_duels",
            GameMode::Bridge => "mode_bridge",
            GameMode::Uhc => "mode_uhc",
            GameMode::Practice => "mode_practice",
        }
    }

    pub fn badge(self) -> crate::art::Mode {
        match self {
            GameMode::BedWars => crate::art::Mode::BedWars,
            GameMode::SkyWars => crate::art::Mode::SkyWars,
            GameMode::Duels => crate::art::Mode::Duels,
            GameMode::Bridge => crate::art::Mode::Bridge,
            GameMode::Uhc => crate::art::Mode::Uhc,
            GameMode::Practice => crate::art::Mode::Practice,
        }
    }

    /// The cards the mode shows; every other card is hidden.
    pub fn huds(self) -> &'static [HudKind] {
        use HudKind::*;
        match self {
            GameMode::BedWars => &[
                Keystrokes, Cps, Fps, Armor, Potions, Ping, Resources, Items, Combo,
            ],
            GameMode::SkyWars => &[
                Keystrokes, Cps, Fps, Armor, Potions, Ping, Items, Held, Combo,
            ],
            GameMode::Duels => &[Keystrokes, Cps, Fps, Armor, Potions, Ping, Items, Combo],
            GameMode::Bridge => &[Keystrokes, Cps, Fps, Ping, Items, Direction, Combo],
            GameMode::Uhc => &[
                Keystrokes,
                Cps,
                Fps,
                Armor,
                Potions,
                Items,
                Coordinates,
                Direction,
                Saturation,
                Clock,
            ],
            GameMode::Practice => &[Keystrokes, Cps, Fps, Armor, Potions, Ping, Combo],
        }
    }
}

impl Settings {
    /// Show exactly `mode`'s HUD cards, keeping where each one sits.
    pub fn apply_mode(&mut self, mode: GameMode) {
        for kind in HudKind::ALL {
            self.hud_mut(kind).enabled = mode.huds().contains(&kind);
        }
    }

    /// Whether the cards shown are exactly `mode`'s.
    pub fn mode_active(&self, mode: GameMode) -> bool {
        HudKind::ALL
            .iter()
            .all(|&kind| self.hud(kind).enabled == mode.huds().contains(&kind))
    }
}

/// Particle Multiplier's choices: how many crit or Sharpness bursts a hit
/// that makes them shows.
pub const PARTICLE_MULTIPLIERS: [u8; 5] = [1, 2, 3, 4, 5];

/// Hit Color's choices: the hurt flash in gamma-space RGB, vanilla first.
pub const HIT_COLORS: [(&str, [f32; 3]); 6] = [
    ("Red", [1.0, 0.0, 0.0]),
    ("Pink", [1.0, 0.35, 0.75]),
    ("Purple", [0.6, 0.25, 1.0]),
    ("Blue", [0.25, 0.5, 1.0]),
    ("Green", [0.35, 1.0, 0.25]),
    ("Gold", [1.0, 0.8, 0.1]),
];

/// Glint Color's choices as 0xRRGGBB, vanilla's purple first.
pub const GLINT_COLORS: [(&str, u32); 7] = [
    ("Purple", 0x8040CC),
    ("Red", 0xCC3030),
    ("Gold", 0xCCA020),
    ("Green", 0x40CC40),
    ("Aqua", 0x30B0CC),
    ("Pink", 0xCC40A0),
    ("White", 0xB0B0B0),
];

/// HUD skins: the plain cards, then expansion 3's themes in `art::Theme`
/// order.
pub const HUD_THEMES: [&str; 4] = ["Minimal", "Ink", "Paper", "Clear"];

/// Time Changer's choices: off (the server's), then a time of day in ticks.
pub const TIMES: [(&str, i64); 5] = [
    ("OFF", -1),
    ("Morning", 1000),
    ("Noon", 6000),
    ("Sunset", 12_500),
    ("Night", 18_000),
];

/// What the launcher shows behind Home, by `launcher_scene`.
pub const LAUNCHER_SCENES: [&str; 4] = ["Artwork", "Island", "Nether", "End"];

/// Crosshair styles the menu cycles through.
pub const CROSSHAIRS: [&str; 3] = ["Vanilla", "Cross", "Dot"];

impl Default for Toggles {
    fn default() -> Self {
        Self {
            zoom: true,
            smooth_zoom: true,
            toggle_sprint: false,
            sprint_review: false,
            fullbright: false,
            raw_input: false,
            metal_hud: false,
            keep_chunks: false,
            dynamic_fov: true,
            invert_mouse: false,
            fps_limit: 0,
            scoreboard_numbers: true,
            advanced_tooltips: false,
            vanilla_menu: true,
            crosshair: 0,
            launcher_scene: 1,
            time_changer: 0,
            clear_weather: false,
            no_hurt_cam: false,
            nick_hider: false,
            armor_durability: true,
            own_nametag: false,
            low_fire: false,
            old_animations: false,
            tnt_timer: false,
            bridge_trainer: 0,
            bridge_target: 0,
            particle_multiplier: 0,
            hit_color: 0,
            glint_color: 0,
            hud_theme: 1,
            outline: 0,
        }
    }
}

/// Menu appearance only; switching presets never changes mod configuration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuPreset {
    Competitive,
    /// The illustrated workshop look, the owner's chosen default.
    #[default]
    Bob,
}

impl MenuPreset {
    pub fn key(self) -> &'static str {
        match self {
            Self::Competitive => "competitive",
            Self::Bob => "bob",
        }
    }
}

const MAX_FAVORITE_MODS: usize = 64;
const MAX_MOD_ID_LENGTH: usize = 40;

fn valid_mod_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_MOD_ID_LENGTH
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn favorite_mods<'a>(ids: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut favorites = Vec::new();
    for id in ids.filter(|id| valid_mod_id(id)) {
        if !favorites.iter().any(|favorite| favorite == id) {
            favorites.push(id.to_owned());
            if favorites.len() == MAX_FAVORITE_MODS {
                break;
            }
        }
    }
    favorites
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub hud: [Hud; HudKind::ALL.len()],
    pub toggles: Toggles,
    /// Stable mod IDs in favorite order, such as `hud_fps` or `toggle_sprint`.
    pub favorite_mods: Vec<String>,
    pub menu_preset: MenuPreset,
    /// The launcher's server list: shown name and `host[:port]`.
    pub servers: Vec<(String, String)>,
    pub video: Video,
    /// Selected resource packs, highest priority first: names in the packs
    /// folder (`options.txt` `resourcePacks`).
    pub resource_packs: Vec<String>,
    /// `soundCategory_*`: master first, in `audio::CATEGORIES` order.
    pub sound: [f32; 9],
    /// `modelPart_*`: Skin Customization's shown parts, as C15 sends them.
    pub skin_parts: u8,
    /// `key_*`: the Controls screen's bindings.
    pub bindings: crate::bindings::Bindings,
    /// Chat Settings.
    pub chat: ChatOptions,
    /// Now Playing lyrics: style and look.
    pub lyrics: crate::lyrics::Options,
    /// Bob cosmetics worn by the local player.
    pub cosmetics: crate::cosmetics::Choices,
    /// Bob's newer mods (`mods::OPTIONS`) and AutoText's messages.
    pub mods: crate::mods::Choices,
    /// Saved waypoints, per server address.
    pub waypoints: Vec<crate::waypoints::Waypoint>,
    path: Option<PathBuf>,
}

fn default_servers() -> Vec<(String, String)> {
    [
        ("Hypixel", "mc.hypixel.net"),
        ("Minemen Club", "na.minemen.club"),
        ("This Mac", "localhost"),
    ]
    .map(|(name, address)| (name.to_owned(), address.to_owned()))
    .to_vec()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hud: HudKind::ALL.map(HudKind::default_hud),
            toggles: Toggles::default(),
            favorite_mods: Vec::new(),
            menu_preset: MenuPreset::default(),
            servers: default_servers(),
            resource_packs: Vec::new(),
            sound: [1.0; 9],
            skin_parts: 0x7f,
            bindings: crate::bindings::Bindings::default(),
            chat: ChatOptions::default(),
            lyrics: crate::lyrics::Options::default(),
            cosmetics: crate::cosmetics::Choices::default(),
            mods: crate::mods::Choices::default(),
            waypoints: Vec::new(),
            video: Video::default(),
            path: None,
        }
    }
}

/// The settings file under the user's Application Support folder.
pub fn default_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(Path::new(&home).join("Library/Application Support/Horizon 1.8.9/settings.json"))
}

fn unit(value: Option<&Value>, default: f32) -> f32 {
    value
        .and_then(Value::as_f64)
        .map(|v| v as f32)
        .filter(|v| v.is_finite())
        .map_or(default, |v| v.clamp(0.0, 1.0))
}

impl Settings {
    pub fn is_favorite(&self, id: &str) -> bool {
        valid_mod_id(id) && self.favorite_mods.iter().any(|favorite| favorite == id)
    }

    /// Toggle a stable mod ID, returning whether the favorites changed.
    /// Invalid IDs and additions beyond the 64-favorite limit are ignored.
    pub fn toggle_favorite(&mut self, id: &str) -> bool {
        if !valid_mod_id(id) {
            return false;
        }
        if self.is_favorite(id) {
            self.favorite_mods.retain(|favorite| favorite != id);
        } else if self.favorite_mods.len() < MAX_FAVORITE_MODS {
            self.favorite_mods.push(id.to_owned());
        } else {
            return false;
        }
        true
    }

    pub fn hud(&self, kind: HudKind) -> Hud {
        self.hud[kind.index()]
    }

    pub fn hud_mut(&mut self, kind: HudKind) -> &mut Hud {
        &mut self.hud[kind.index()]
    }

    /// Read `path`, keeping it for `save`; missing or bad values are defaults.
    pub fn load(path: Option<PathBuf>) -> Self {
        let text = path
            .as_deref()
            .and_then(|p| std::fs::read_to_string(p).ok());
        let mut settings = text.as_deref().map_or_else(Self::default, Self::parse);
        settings.path = path;
        settings
    }

    pub fn parse(text: &str) -> Self {
        let mut settings = Self::default();
        let Ok(Value::Object(root)) = serde_json::from_str::<Value>(text) else {
            return settings;
        };
        if let Some(Value::Array(ids)) = root.get("favorite_mods") {
            settings.favorite_mods = favorite_mods(ids.iter().filter_map(Value::as_str));
        }
        settings.menu_preset = match root.get("menu_preset").and_then(Value::as_str) {
            Some("bob") => MenuPreset::Bob,
            Some("competitive") => MenuPreset::Competitive,
            _ => MenuPreset::default(),
        };
        if let Some(Value::Object(huds)) = root.get("hud") {
            for kind in HudKind::ALL {
                let Some(Value::Object(entry)) = huds.get(kind.key()) else {
                    continue;
                };
                let default = kind.default_hud();
                *settings.hud_mut(kind) = Hud {
                    enabled: entry
                        .get("enabled")
                        .and_then(Value::as_bool)
                        .unwrap_or(default.enabled),
                    x: unit(entry.get("x"), default.x),
                    y: unit(entry.get("y"), default.y),
                    scale: entry
                        .get("scale")
                        .and_then(Value::as_f64)
                        .map(|v| v as f32)
                        .filter(|v| v.is_finite())
                        .map_or(default.scale, |v| v.clamp(0.5, 3.0)),
                    text: small(
                        entry.get("text"),
                        crate::hud_mods::TEXT_COLORS.len(),
                        default.text,
                    ),
                    fill: small(
                        entry.get("fill"),
                        crate::hud_mods::FILL_COLORS.len(),
                        default.fill,
                    ),
                    background: entry
                        .get("background")
                        .and_then(Value::as_bool)
                        .unwrap_or(default.background),
                    opacity: small(entry.get("opacity"), 101, default.opacity),
                    corners: small(entry.get("corners"), 3, default.corners),
                    style: small(entry.get("style"), 2, default.style),
                };
            }
        }
        if let Some(Value::Object(levels)) = root.get("sound") {
            for (index, name) in crate::audio::CATEGORIES.iter().enumerate() {
                if let Some(level) = levels.get(*name).and_then(Value::as_f64)
                    && level.is_finite()
                {
                    settings.sound[index] = (level as f32).clamp(0.0, 1.0);
                }
            }
        }
        settings.lyrics = crate::lyrics::Options::parse(root.get("lyrics"));
        settings.cosmetics = crate::cosmetics::Choices::parse(root.get("cosmetics"));
        settings.mods = crate::mods::Choices::parse(root.get("mods"));
        settings.waypoints = crate::waypoints::parse(root.get("waypoints"));
        if let Some(Value::Object(chat)) = root.get("chat") {
            let d = ChatOptions::default();
            let flag = |key: &str, default: bool| {
                chat.get(key).and_then(Value::as_bool).unwrap_or(default)
            };
            let level = |key: &str, default: f32| {
                chat.get(key)
                    .and_then(Value::as_f64)
                    .filter(|v| v.is_finite())
                    .map_or(default, |v| (v as f32).clamp(0.0, 1.0))
            };
            settings.chat = ChatOptions {
                visibility: chat
                    .get("visibility")
                    .and_then(Value::as_u64)
                    .map_or(d.visibility, |v| v.min(2) as u8),
                colors: flag("colors", d.colors),
                links: flag("links", d.links),
                links_prompt: flag("links_prompt", d.links_prompt),
                opacity: level("opacity", d.opacity),
                scale: level("scale", d.scale),
                focused: level("focused", d.focused),
                unfocused: level("unfocused", d.unfocused),
                width: level("width", d.width),
                reduced_debug: flag("reduced_debug", d.reduced_debug),
                timestamps: flag("timestamps", d.timestamps),
                compact: flag("compact", d.compact),
            };
        }
        if let Some(Value::Object(keys)) = root.get("keys") {
            settings.bindings = crate::bindings::Bindings::from_pairs(
                keys.iter()
                    .filter_map(|(name, key)| Some((name.as_str(), key.as_str()?))),
            );
        }
        if let Some(parts) = root.get("skin_parts").and_then(Value::as_u64) {
            settings.skin_parts = (parts & 0x7f) as u8;
        }
        if let Some(Value::Array(packs)) = root.get("resource_packs") {
            settings.resource_packs = packs
                .iter()
                .filter_map(Value::as_str)
                .filter(|name| crate::packs::safe_name(name))
                .map(str::to_owned)
                .collect();
        }
        if let Some(Value::Array(servers)) = root.get("servers") {
            settings.servers = servers
                .iter()
                .filter_map(|entry| {
                    let name = entry.get("name")?.as_str()?;
                    let address = entry.get("address")?.as_str()?;
                    crate::launcher::address(address)?;
                    Some((name.chars().take(48).collect(), address.to_owned()))
                })
                .take(32)
                .collect();
        }
        if let Some(Value::Object(v)) = root.get("video") {
            let d = Video::default();
            let number = |key: &str| v.get(key).and_then(Value::as_f64).filter(|n| n.is_finite());
            let flag =
                |key: &str, default: bool| v.get(key).and_then(Value::as_bool).unwrap_or(default);
            settings.video = Video {
                fov: number("fov").map_or(d.fov, |n| (n as f32).clamp(30.0, 110.0)),
                sensitivity: number("sensitivity")
                    .map_or(d.sensitivity, |n| (n as f32).clamp(0.0, 1.0)),
                render_distance: number("render_distance").map_or(d.render_distance, |n| {
                    n.clamp(2.0, f64::from(MAX_RENDER_DISTANCE)) as u8
                }),
                gui_scale: number("gui_scale").map_or(d.gui_scale, |n| n.clamp(0.0, 4.0) as u32),
                view_bobbing: flag("view_bobbing", d.view_bobbing),
                fullscreen: flag("fullscreen", d.fullscreen),
                window_size: v
                    .get("window_size")
                    .and_then(Value::as_array)
                    .filter(|pair| pair.len() == 2)
                    .and_then(|pair| {
                        let dimension = |value: &Value, min: i64, max: i64| {
                            value
                                .as_i64()
                                .map(|n| n.clamp(min, max) as u32)
                                .or_else(|| {
                                    value
                                        .as_u64()
                                        .map(|n| n.clamp(min as u64, max as u64) as u32)
                                })
                        };
                        Some([
                            dimension(&pair[0], 640, 3840)?,
                            dimension(&pair[1], 480, 2160)?,
                        ])
                    })
                    .unwrap_or(d.window_size),
                fancy_graphics: flag("fancy_graphics", d.fancy_graphics),
                render_scale: number("render_scale")
                    .map_or(d.render_scale, crate::upscale::percent),
                particles: number("particles").map_or(d.particles, |n| n.clamp(0.0, 2.0) as u8),
                gamma: number("gamma").map_or(d.gamma, |n| (n as f32).clamp(0.0, 1.0)),
                mipmaps: number("mipmaps").map_or(d.mipmaps, |n| n.clamp(0.0, 4.0) as u8),
                clouds: number("clouds").map_or(d.clouds, |n| n.clamp(0.0, 1.0) as u8),
                entity_shadows: flag("entity_shadows", d.entity_shadows),
                fog_culling: flag("fog_culling", d.fog_culling),
                max_fps: flag("max_fps", d.max_fps),
            };
        }
        if let Some(Value::Object(t)) = root.get("toggles") {
            let flag =
                |key: &str, default: bool| t.get(key).and_then(Value::as_bool).unwrap_or(default);
            let d = Toggles::default();
            settings.toggles = Toggles {
                zoom: flag("zoom", d.zoom),
                smooth_zoom: flag("smooth_zoom", d.smooth_zoom),
                toggle_sprint: flag("toggle_sprint", d.toggle_sprint),
                sprint_review: flag("sprint_review", d.sprint_review),
                fullbright: flag("fullbright", d.fullbright),
                raw_input: flag("raw_input", d.raw_input),
                metal_hud: flag("metal_hud", d.metal_hud),
                keep_chunks: flag("keep_chunks", d.keep_chunks),
                dynamic_fov: flag("dynamic_fov", d.dynamic_fov),
                invert_mouse: flag("invert_mouse", d.invert_mouse),
                fps_limit: t
                    .get("fps_limit")
                    .and_then(Value::as_u64)
                    .map_or(d.fps_limit, |v| u32::try_from(v).unwrap_or(u32::MAX)),
                scoreboard_numbers: flag("scoreboard_numbers", d.scoreboard_numbers),
                advanced_tooltips: flag("advanced_tooltips", d.advanced_tooltips),
                // Migrate the retired alternate ESC menu, including explicit false.
                vanilla_menu: true,
                crosshair: t
                    .get("crosshair")
                    .and_then(Value::as_u64)
                    .filter(|&v| v < CROSSHAIRS.len() as u64)
                    .map_or(d.crosshair, |v| v as u8),
                time_changer: t
                    .get("time_changer")
                    .and_then(Value::as_u64)
                    .filter(|&v| v < TIMES.len() as u64)
                    .map_or(d.time_changer, |v| v as u8),
                clear_weather: flag("clear_weather", d.clear_weather),
                no_hurt_cam: flag("no_hurt_cam", d.no_hurt_cam),
                nick_hider: flag("nick_hider", d.nick_hider),
                armor_durability: flag("armor_durability", d.armor_durability),
                own_nametag: flag("own_nametag", d.own_nametag),
                low_fire: flag("low_fire", d.low_fire),
                old_animations: flag("old_animations", d.old_animations),
                tnt_timer: flag("tnt_timer", d.tnt_timer),
                bridge_trainer: t
                    .get("bridge_trainer")
                    .and_then(Value::as_u64)
                    .filter(|&v| v < crate::bridge::MODES.len() as u64)
                    .map_or(d.bridge_trainer, |v| v as u8),
                bridge_target: t
                    .get("bridge_target")
                    .and_then(Value::as_u64)
                    .filter(|&v| v < crate::bridge::TARGETS.len() as u64)
                    .map_or(d.bridge_target, |v| v as u8),
                particle_multiplier: t
                    .get("particle_multiplier")
                    .and_then(Value::as_u64)
                    .filter(|&v| v < PARTICLE_MULTIPLIERS.len() as u64)
                    .map_or(d.particle_multiplier, |v| v as u8),
                hit_color: t
                    .get("hit_color")
                    .and_then(Value::as_u64)
                    .filter(|&v| v < HIT_COLORS.len() as u64)
                    .map_or(d.hit_color, |v| v as u8),
                glint_color: t
                    .get("glint_color")
                    .and_then(Value::as_u64)
                    .filter(|&v| v < GLINT_COLORS.len() as u64)
                    .map_or(d.glint_color, |v| v as u8),
                hud_theme: t
                    .get("hud_theme")
                    .and_then(Value::as_u64)
                    .filter(|&v| v < HUD_THEMES.len() as u64)
                    .map_or(d.hud_theme, |v| v as u8),
                launcher_scene: t
                    .get("launcher_scene")
                    .and_then(Value::as_u64)
                    .filter(|&v| v < LAUNCHER_SCENES.len() as u64)
                    .map_or(d.launcher_scene, |v| v as u8),
                outline: t
                    .get("outline")
                    .and_then(Value::as_u64)
                    .filter(|&v| v < crate::outline::STYLES.len() as u64)
                    .map_or(d.outline, |v| v as u8),
            };
        }
        settings
    }

    pub fn to_json(&self) -> String {
        let mut huds = Map::new();
        for kind in HudKind::ALL {
            let h = self.hud(kind);
            huds.insert(
                kind.key().into(),
                json!({"enabled": h.enabled, "x": h.x, "y": h.y, "scale": h.scale,
                    "text": h.text, "fill": h.fill, "background": h.background,
                    "opacity": h.opacity, "corners": h.corners, "style": h.style}),
            );
        }
        let t = self.toggles;
        let servers: Vec<Value> = self
            .servers
            .iter()
            .map(|(name, address)| json!({"name": name, "address": address}))
            .collect();
        let mut root = json!({
            "version": 1,
            "favorite_mods": favorite_mods(self.favorite_mods.iter().map(String::as_str)),
            "menu_preset": self.menu_preset.key(),
            "hud": Value::Object(huds),
            "servers": servers,
            "resource_packs": self.resource_packs,
            "skin_parts": self.skin_parts,
            "chat": {
                "visibility": self.chat.visibility,
                "colors": self.chat.colors,
                "links": self.chat.links,
                "links_prompt": self.chat.links_prompt,
                "opacity": self.chat.opacity,
                "scale": self.chat.scale,
                "focused": self.chat.focused,
                "unfocused": self.chat.unfocused,
                "width": self.chat.width,
                "reduced_debug": self.chat.reduced_debug,
                "timestamps": self.chat.timestamps,
                "compact": self.chat.compact,
            },
            "keys": self
                .bindings
                .to_pairs()
                .into_iter()
                .map(|(name, key)| (name, json!(key)))
                .collect::<serde_json::Map<String, Value>>(),
            "sound": crate::audio::CATEGORIES
                .iter()
                .zip(self.sound)
                .map(|(name, level)| ((*name).to_owned(), json!(level)))
                .collect::<serde_json::Map<String, Value>>(),
            "video": {
                "fov": self.video.fov,
                "sensitivity": self.video.sensitivity,
                "render_distance": self.video.render_distance,
                "gui_scale": self.video.gui_scale,
                "view_bobbing": self.video.view_bobbing,
                "fullscreen": self.video.fullscreen,
                "window_size": self.video.window_size,
                "fancy_graphics": self.video.fancy_graphics,
                "particles": self.video.particles,
                "gamma": self.video.gamma,
                "mipmaps": self.video.mipmaps,
                "clouds": self.video.clouds,
                "entity_shadows": self.video.entity_shadows,
                "fog_culling": self.video.fog_culling,
                "max_fps": self.video.max_fps,
                "render_scale": self.video.render_scale,
            },
            "toggles": {
                "zoom": t.zoom,
                "smooth_zoom": t.smooth_zoom,
                "toggle_sprint": t.toggle_sprint,
                "fullbright": t.fullbright,
                "raw_input": t.raw_input,
                "metal_hud": t.metal_hud,
                "keep_chunks": t.keep_chunks,
                "dynamic_fov": t.dynamic_fov,
                "invert_mouse": t.invert_mouse,
                "fps_limit": t.fps_limit,
                "scoreboard_numbers": t.scoreboard_numbers,
                "advanced_tooltips": t.advanced_tooltips,
                "vanilla_menu": t.vanilla_menu,
                "launcher_scene": t.launcher_scene,
                "time_changer": t.time_changer,
                "clear_weather": t.clear_weather,
                "no_hurt_cam": t.no_hurt_cam,
                "nick_hider": t.nick_hider,
                "armor_durability": t.armor_durability,
                "own_nametag": t.own_nametag,
                "low_fire": t.low_fire,
                "old_animations": t.old_animations,
                "tnt_timer": t.tnt_timer,
                "particle_multiplier": t.particle_multiplier,
                "hit_color": t.hit_color,
                "glint_color": t.glint_color,
                "hud_theme": t.hud_theme,
                "crosshair": t.crosshair,
                "outline": t.outline,
            },
        });
        // Past `json!`'s recursion depth, so added afterwards.
        if let Some(object) = root.as_object_mut() {
            object.insert("lyrics".into(), self.lyrics.to_json());
            object.insert("cosmetics".into(), self.cosmetics.to_json());
            object.insert("mods".into(), self.mods.to_json());
            object.insert(
                "waypoints".into(),
                crate::waypoints::to_json(&self.waypoints),
            );
        }
        if let Some(toggles) = root.get_mut("toggles").and_then(Value::as_object_mut) {
            toggles.insert("sprint_review".into(), t.sprint_review.into());
            toggles.insert("bridge_trainer".into(), t.bridge_trainer.into());
            toggles.insert("bridge_target".into(), t.bridge_target.into());
        }
        serde_json::to_string_pretty(&root).unwrap_or_default()
    }

    /// Write atomically (temporary file, then rename). Errors are returned
    /// for the caller to report; settings stay in memory either way.
    pub fn save(&self) -> std::io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temporary = path.with_extension("json.tmp");
        std::fs::write(&temporary, self.to_json())?;
        std::fs::rename(&temporary, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_defaults_does_not_move_saved_hud_positions() {
        let loaded = Settings::parse(
            r#"{"hud":{"lyrics":{"x":0.18,"y":0.25},"items":{"x":0.27,"y":0.45},"resources":{"x":0.42,"y":0.45}}}"#,
        );
        for (kind, x, y) in [
            (HudKind::Lyrics, 0.18, 0.25),
            (HudKind::Items, 0.27, 0.45),
            (HudKind::Resources, 0.42, 0.45),
        ] {
            assert_eq!((loaded.hud(kind).x, loaded.hud(kind).y), (x, y));
            assert_eq!(
                (
                    Settings::parse(&loaded.to_json()).hud(kind).x,
                    Settings::parse(&loaded.to_json()).hud(kind).y
                ),
                (x, y)
            );
        }
    }

    #[test]
    fn retired_menu_style_always_loads_vanilla() {
        assert!(Settings::default().toggles.vanilla_menu);
        for text in [
            "{}",
            r#"{"toggles":{"vanilla_menu":false,"toggle_sprint":true}}"#,
            r#"{"toggles":{"vanilla_menu":true}}"#,
            r#"{"toggles":{"vanilla_menu":"bad"}}"#,
        ] {
            let settings = Settings::parse(text);
            assert!(settings.toggles.vanilla_menu);
            assert!(Settings::parse(&settings.to_json()).toggles.vanilla_menu);
        }
        assert!(
            Settings::parse(r#"{"toggles":{"vanilla_menu":false,"toggle_sprint":true}}"#)
                .toggles
                .toggle_sprint
        );
    }

    #[test]
    fn window_size_round_trips_clamps_and_rejects_malformed_pairs() {
        let mut settings = Settings::default();
        settings.video.window_size = [1600, 900];
        let saved = settings.to_json();
        let json: Value = serde_json::from_str(&saved).unwrap();
        assert_eq!(json["video"]["window_size"], json!([1600, 900]));
        assert_eq!(Settings::parse(&saved).video.window_size, [1600, 900]);
        for (pair, expected) in [
            (json!([1, 9999]), [640, 2160]),
            (json!([9999, 1]), [3840, 480]),
            (json!([-1, -2]), [640, 480]),
            (json!([u64::MAX, u64::MAX]), [3840, 2160]),
            (json!([640, 480]), [640, 480]),
            (json!([3840, 2160]), [3840, 2160]),
        ] {
            assert_eq!(
                Settings::parse(&json!({"video":{"window_size":pair}}).to_string())
                    .video
                    .window_size,
                expected
            );
        }
        for pair in [
            json!(null),
            json!("960x600"),
            json!([]),
            json!([960]),
            json!([960, 600, 1]),
            json!(["960", 600]),
            json!([960, false]),
            json!([960.5, 600]),
        ] {
            assert_eq!(
                Settings::parse(&json!({"video":{"window_size":pair}}).to_string())
                    .video
                    .window_size,
                [960, 600]
            );
        }
        assert_eq!(Settings::parse("{}").video.window_size, [960, 600]);
    }

    #[test]
    fn hud_looks_round_trip_and_reject_bad_values() {
        let mut settings = Settings::default();
        *settings.hud_mut(HudKind::Armor) = Hud {
            text: 6,
            fill: 2,
            background: false,
            opacity: 35,
            corners: 1,
            ..settings.hud(HudKind::Armor)
        };
        let back = Settings::parse(&settings.to_json());
        assert_eq!(back.hud(HudKind::Armor), settings.hud(HudKind::Armor));
        let odd =
            Settings::parse(r#"{"hud":{"armor":{"text":99,"fill":-1,"opacity":400,"corners":7}}}"#);
        let armor = odd.hud(HudKind::Armor);
        assert_eq!(
            (armor.text, armor.fill, armor.opacity, armor.corners),
            (0, 0, 40, 0)
        );
    }

    #[test]
    fn favorites_and_menu_presets_round_trip() {
        let mut settings = Settings::default();
        assert!(settings.toggle_favorite("hud_fps"));
        assert!(settings.toggle_favorite("toggle_sprint"));
        for (preset, key) in [
            (MenuPreset::Competitive, "competitive"),
            (MenuPreset::Bob, "bob"),
        ] {
            settings.menu_preset = preset;
            let saved = settings.to_json();
            let json: Value = serde_json::from_str(&saved).unwrap();
            assert_eq!(json["menu_preset"], key);
            assert_eq!(json["favorite_mods"], json!(["hud_fps", "toggle_sprint"]));
            assert_eq!(Settings::parse(&saved), settings);
        }
    }

    #[test]
    fn favorites_ignore_invalid_ids_and_duplicates_before_applying_bounds() {
        let longest = "a".repeat(40);
        let too_long = "a".repeat(41);
        let mut ids = vec![
            json!("hud_fps"),
            json!(""),
            json!("HUD_fps"),
            json!("has space"),
            json!("bad-id"),
            json!("é"),
            json!("bad.id"),
            json!("bad/id"),
            json!(too_long),
            json!(null),
            json!(42),
            json!({}),
            json!("hud_fps"),
            json!(longest),
            json!("toggle_sprint"),
        ];
        ids.extend((0..70).flat_map(|i| {
            let id = json!(format!("mod_{i}"));
            [id.clone(), id]
        }));
        let settings = Settings::parse(&json!({"favorite_mods": ids}).to_string());
        let expected: Vec<String> = ["hud_fps".to_owned(), longest, "toggle_sprint".to_owned()]
            .into_iter()
            .chain((0..61).map(|i| format!("mod_{i}")))
            .collect();
        assert_eq!(settings.favorite_mods, expected);
        assert_eq!(Settings::parse(&settings.to_json()).favorite_mods, expected);

        // The public vector is also sanitized when persisted.
        let direct = Settings {
            favorite_mods: ids
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            ..Default::default()
        };
        assert_eq!(Settings::parse(&direct.to_json()).favorite_mods, expected);
    }

    #[test]
    fn removing_favorites_preserves_order_and_frees_capacity() {
        let mut settings = Settings::default();
        for i in 0..64 {
            assert!(settings.toggle_favorite(&format!("mod_{i}")));
        }
        let full = settings.favorite_mods.clone();
        assert!(!settings.toggle_favorite("overflow"));
        for invalid in ["", "Upper", "two words", "bad-id", "é", &"a".repeat(41)] {
            assert!(!settings.toggle_favorite(invalid));
            assert!(!settings.is_favorite(invalid));
        }
        assert_eq!(settings.favorite_mods, full);
        assert!(settings.is_favorite("mod_1"));
        assert!(settings.toggle_favorite("mod_1"));
        assert!(!settings.is_favorite("mod_1"));
        let expected: Vec<String> = (0..64)
            .filter(|&i| i != 1)
            .map(|i| format!("mod_{i}"))
            .collect();
        assert_eq!(settings.favorite_mods, expected);
        assert!(settings.toggle_favorite("mod_1"));
        assert_eq!(
            settings.favorite_mods.last().map(String::as_str),
            Some("mod_1")
        );
        assert_eq!(Settings::parse(&settings.to_json()), settings);
    }

    #[test]
    fn menu_presets_leave_mod_configuration_untouched() {
        let mut settings = Settings::default();
        settings.hud_mut(HudKind::Fps).enabled = false;
        settings.hud_mut(HudKind::Cps).x = 0.42;
        settings.toggles.toggle_sprint = true;
        settings.toggles.fullbright = true;
        settings.toggles.crosshair = 2;
        assert!(settings.toggle_favorite("toggle_sprint"));
        let original = settings.clone();
        settings.menu_preset = MenuPreset::Competitive;
        let mut parsed = Settings::parse(&settings.to_json());
        assert_eq!(parsed.menu_preset, MenuPreset::Competitive);
        parsed.menu_preset = MenuPreset::Bob;
        assert_eq!(parsed, original);
        assert_eq!(Settings::parse(&parsed.to_json()), original);
    }

    #[test]
    fn old_or_malformed_menu_settings_keep_current_defaults() {
        for text in [
            "{}",
            r#"{"favorite_mods":null,"menu_preset":"unknown"}"#,
            r#"{"favorite_mods":"hud_fps","menu_preset":"Bob"}"#,
            r#"{"favorite_mods":{},"menu_preset":42}"#,
        ] {
            assert_eq!(Settings::parse(text), Settings::default());
        }
        let old = Settings::parse(r#"{"toggles":{"toggle_sprint":true}}"#);
        assert!(old.toggles.toggle_sprint);
        assert!(old.favorite_mods.is_empty());
        // Files from before presets open in the default illustrated style.
        assert_eq!(old.menu_preset, MenuPreset::Bob);
    }

    #[test]
    fn old_toggle_sneak_key_loads_and_the_mod_starts_off() {
        // HANDOFF 67's Toggle Sneak lived in `toggles` and was removed; it is
        // back as a mod (off unless switched on in the menu). An old file's
        // `toggles.toggle_sneak` loads, keeps its other toggles, is not
        // written back there, and does not switch the new mod on.
        let old = Settings::parse(r#"{"toggles":{"toggle_sneak":true,"toggle_sprint":true}}"#);
        assert!(old.toggles.toggle_sprint);
        assert!(!old.mods.on(crate::mods::Mod::ToggleSneak));
        let json: Value = serde_json::from_str(&old.to_json()).unwrap();
        assert!(json["toggles"].get("toggle_sneak").is_none());
    }

    #[test]
    fn settings_round_trip_and_reject_bad_values() {
        let mut settings = Settings::default();
        settings.hud_mut(HudKind::Ping).x = 0.5;
        settings.hud_mut(HudKind::Cps).enabled = true;
        settings.toggles.fps_limit = 240;
        settings.toggles.toggle_sprint = true;
        settings.toggles.scoreboard_numbers = false;
        settings.toggles.crosshair = 2;
        settings.toggles.outline = 3;
        settings.toggles.bridge_trainer = 3;
        settings.toggles.bridge_target = 2;
        settings
            .servers
            .push(("Test".into(), "play.example.com:25570".into()));
        settings.video.fov = 95.0;
        settings.video.render_distance = 12;
        settings.video.view_bobbing = false;
        let parsed = Settings::parse(&settings.to_json());
        assert_eq!(parsed.video, settings.video);
        let wild = Settings::parse(r#"{"video":{"fov":500,"render_distance":1,"gui_scale":9}}"#);
        assert_eq!(
            (
                wild.video.fov,
                wild.video.render_distance,
                wild.video.gui_scale
            ),
            (110.0, 2, 4)
        );
        assert_eq!(parsed.servers, settings.servers);
        assert_eq!(parsed.hud, settings.hud);
        let odd =
            Settings::parse(r#"{"servers":[{"name":"x","address":"bad host"},{"name":"y"}]}"#);
        assert!(odd.servers.is_empty());
        assert_eq!(parsed.toggles, settings.toggles);
        // Damaged files and out-of-range values fall back or clamp.
        assert_eq!(Settings::parse("not json"), Settings::default());
        let bridge = Settings::parse(r#"{"toggles":{"bridge_trainer":9,"bridge_target":5}}"#);
        assert_eq!(
            (bridge.toggles.bridge_trainer, bridge.toggles.bridge_target),
            (0, 0)
        );
        let odd = Settings::parse(r#"{"hud":{"fps":{"x":7,"y":"no","scale":100}}}"#);
        let fps = odd.hud(HudKind::Fps);
        assert_eq!((fps.x, fps.y, fps.scale), (1.0, 0.615, 3.0));
        let style = Settings::parse(r#"{"toggles":{"crosshair":9,"outline":4}}"#);
        assert_eq!((style.toggles.crosshair, style.toggles.outline), (0, 0));
        assert!(style.toggles.scoreboard_numbers);
    }

    #[test]
    fn save_writes_atomically_and_load_reads_it_back() {
        let dir = std::env::temp_dir().join(format!("h189-settings-{}", std::process::id()));
        let path = dir.join("settings.json");
        let mut settings = Settings::load(Some(path.clone()));
        assert_eq!(settings.hud, Settings::default().hud);
        settings.toggles.fullbright = true;
        settings.save().unwrap();
        assert!(!path.with_extension("json.tmp").exists());
        assert!(Settings::load(Some(path)).toggles.fullbright);
        assert!(!Settings::default().toggles.raw_input);
        let mut raw = Settings::default();
        raw.toggles.raw_input = true;
        assert!(Settings::parse(&raw.to_json()).toggles.raw_input);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn sprint_review_is_opt_in_and_preserves_saved_values() {
        assert!(!Settings::default().toggles.sprint_review);
        assert!(!Settings::parse("{}").toggles.sprint_review);
        let mut settings = Settings::default();
        settings.toggles.sprint_review = true;
        assert!(Settings::parse(&settings.to_json()).toggles.sprint_review);
        settings.toggles.sprint_review = false;
        assert!(!Settings::parse(&settings.to_json()).toggles.sprint_review);
    }

    #[test]
    fn graphics_defaults_to_fancy_and_round_trips() {
        assert!(Settings::default().video.fancy_graphics);
        let mut settings = Settings::default();
        settings.video.fancy_graphics = false;
        let saved = settings.to_json();
        assert!(!Settings::parse(&saved).video.fancy_graphics);
        // Files from before the setting existed keep Fancy.
        let mut old: serde_json::Value = serde_json::from_str(&saved).unwrap();
        old["video"]
            .as_object_mut()
            .unwrap()
            .remove("fancy_graphics");
        assert!(Settings::parse(&old.to_string()).video.fancy_graphics);
    }

    #[test]
    fn render_scale_defaults_to_full_and_saves_in_steps() {
        assert_eq!(Settings::default().video.render_scale, 100);
        let mut settings = Settings::default();
        settings.video.render_scale = 65;
        assert_eq!(Settings::parse(&settings.to_json()).video.render_scale, 65);
        for (saved, loaded) in [("20", 50), ("72", 70), ("999", 100), ("\"x\"", 100)] {
            let json = format!(r#"{{"video":{{"render_scale":{saved}}}}}"#);
            assert_eq!(Settings::parse(&json).video.render_scale, loaded, "{saved}");
        }
    }

    #[test]
    fn dynamic_fov_defaults_on_and_round_trips() {
        assert!(Settings::default().toggles.dynamic_fov);
        assert!(Settings::parse("{}").toggles.dynamic_fov);
        let mut settings = Settings::default();
        settings.toggles.dynamic_fov = false;
        assert!(!Settings::parse(&settings.to_json()).toggles.dynamic_fov);
    }

    #[test]
    fn game_modes_show_exactly_their_own_cards() {
        let mut settings = Settings::default();
        for mode in GameMode::ALL {
            let (x, y) = (settings.hud(HudKind::Fps).x, settings.hud(HudKind::Fps).y);
            settings.apply_mode(mode);
            for other in GameMode::ALL {
                assert_eq!(
                    settings.mode_active(other),
                    other == mode,
                    "{mode:?} {other:?}"
                );
            }
            // Cards keep their places.
            assert_eq!(
                (settings.hud(HudKind::Fps).x, settings.hud(HudKind::Fps).y),
                (x, y)
            );
        }
        settings.hud_mut(HudKind::Clock).enabled = true;
        assert!(GameMode::ALL.iter().all(|&m| !settings.mode_active(m)));
    }
}
