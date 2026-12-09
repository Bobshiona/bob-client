//! Switch from another client: reads the settings Lunar Client, OneClient
//! and Dawn keep on this Mac and carries what maps over to Bob: which mods
//! are on, HUD positions and sizes (Lunar), and the vanilla options file's
//! keys, FOV, sensitivity, brightness and render distance. Nothing is
//! written to the other clients' files. Badlion is not read: its settings
//! format could not be checked here.
use crate::mods::Mod;
use crate::settings::{HudKind, Settings};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// A client's settings found on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// A Lunar profile folder (with its `mods.json`) and its name.
    Lunar(PathBuf, String),
    /// OneClient's shared game folder (`config/`, `options.txt`).
    OneClient(PathBuf),
    /// A Dawn profile's `options.txt`.
    Dawn(PathBuf),
}

impl Source {
    pub fn label(&self) -> String {
        match self {
            Source::Lunar(_, name) => format!("Lunar ({name})"),
            Source::OneClient(_) => "OneClient".to_owned(),
            Source::Dawn(_) => "Dawn".to_owned(),
        }
    }

    /// The word `/bobimport` takes: `lunar`, `lunar:<profile>`, `oneclient`,
    /// `dawn`.
    pub fn key(&self) -> String {
        match self {
            Source::Lunar(_, name) => format!("lunar:{}", name.to_lowercase().replace(' ', "_")),
            Source::OneClient(_) => "oneclient".to_owned(),
            Source::Dawn(_) => "dawn".to_owned(),
        }
    }
}

/// Every source under `home`: Lunar's profiles with the active one first,
/// then OneClient, then Dawn.
pub fn sources(home: &Path) -> Vec<Source> {
    let mut found = Vec::new();
    let lunar = home.join(".lunarclient/settings/game");
    let active = std::fs::read_to_string(lunar.join("profile_manager.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|list| {
            list.as_array()?
                .iter()
                .find(|p| p.get("active").and_then(Value::as_bool) == Some(true))?
                .get("name")?
                .as_str()
                .map(str::to_owned)
        });
    if let Ok(entries) = std::fs::read_dir(&lunar) {
        let mut profiles: Vec<(PathBuf, String)> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.join("mods.json").is_file())
            .filter_map(|p| {
                let name = p.file_name()?.to_str()?.to_owned();
                Some((p, name))
            })
            .collect();
        profiles.sort_by_key(|(_, name)| (Some(name) != active.as_ref(), name.clone()));
        found.extend(profiles.into_iter().map(|(p, n)| Source::Lunar(p, n)));
    }
    let oneclient = home.join("Library/Application Support/Polyfrost/OneClient/.minecraft");
    if oneclient.join("config").is_dir() {
        found.push(Source::OneClient(oneclient));
    }
    if let Ok(entries) = std::fs::read_dir(home.join(".dawn/profiles")) {
        let mut dawn: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path().join("private-game-content/options.txt"))
            .filter(|p| p.is_file())
            .collect();
        dawn.sort();
        if let Some(first) = dawn.into_iter().next() {
            found.push(Source::Dawn(first));
        }
    }
    found
}

/// Brings `source` into `settings`; returns what changed, one line each.
pub fn import(source: &Source, settings: &mut Settings) -> Vec<String> {
    let read = |path: &Path| std::fs::read_to_string(path).ok();
    let json = |path: &Path| read(path).and_then(|t| serde_json::from_str::<Value>(&t).ok());
    let mut changed = Vec::new();
    match source {
        Source::Lunar(dir, _) => {
            if let Some(mods) = json(&dir.join("mods.json")) {
                lunar(&mods, settings, &mut changed);
            }
        }
        Source::OneClient(dir) => {
            oneclient(
                &|name| json(&dir.join("config").join(name)),
                settings,
                &mut changed,
            );
            if let Some(text) = read(&dir.join("options.txt")) {
                options(&text, settings, &mut changed);
            }
        }
        Source::Dawn(path) => {
            if let Some(text) = read(path) {
                options(&text, settings, &mut changed);
            }
        }
    }
    changed
}

const LUNAR_HUDS: [(&str, HudKind); 19] = [
    ("FPS", HudKind::Fps),
    ("CPS", HudKind::Cps),
    ("KEYSTROKES", HudKind::Keystrokes),
    ("ARMORSTATUS", HudKind::Armor),
    ("POTION_EFFECTS", HudKind::Potions),
    ("COORDINATES", HudKind::Coordinates),
    ("PING", HudKind::Ping),
    ("CLOCK", HudKind::Clock),
    ("DIRECTION_HUD", HudKind::Direction),
    ("ITEM_COUNTER", HudKind::Items),
    ("SATURATION", HudKind::Saturation),
    ("SERVER_ADDRESS", HudKind::Server),
    ("PACK_DISPLAY", HudKind::Pack),
    ("MEMORY", HudKind::Memory),
    ("DAY_COUNTER", HudKind::Day),
    ("COMBO", HudKind::Combo),
    ("COOLDOWNS", HudKind::Cooldowns),
    ("STOPWATCH", HudKind::Stopwatch),
    ("PLAYTIME", HudKind::Playtime),
];

/// Lunar's switches for Bob's mods, and the choice "on" means.
const LUNAR_MODS: [(&str, Mod, u8); 14] = [
    ("TOGGLE_SNEAK", Mod::ToggleSneak, 1),
    ("FREELOOK", Mod::Freelook, 1),
    ("MOTION_BLUR", Mod::MotionBlur, 2),
    ("CHUNK_BORDERS", Mod::ChunkBorders, 1),
    ("AUTO_TEXT_HOTKEY", Mod::AutoText, 1),
    ("QUICKPLAY", Mod::Quickplay, 1),
    ("TEAM_VIEW", Mod::TeamView, 1),
    ("TIER_TAGGER", Mod::TierTagger, 1),
    ("WAYPOINTS", Mod::Waypoints, 1),
    ("MARKERS", Mod::Markers, 1),
    ("ITEM_PHYSICS", Mod::ItemPhysics, 1),
    ("2D_ITEMS", Mod::Items2d, 1),
    ("3D_SKINS", Mod::Skin3d, 1),
    ("SHINY_POTS", Mod::ShinyPots, 1),
];

/// Lunar keeps only what differs from its defaults, so only a switch it
/// wrote down (`"enabled"`) is carried over.
fn lunar(mods: &Value, settings: &mut Settings, changed: &mut Vec<String>) {
    let enabled = |key: &str| mods.get(key)?.get("enabled")?.as_bool();
    for (key, kind) in LUNAR_HUDS {
        let Some(entry) = mods.get(key) else {
            continue;
        };
        let hud = settings.hud_mut(kind);
        let mut moved = false;
        if let Some(on) = entry.get("enabled").and_then(Value::as_bool) {
            hud.enabled = on;
            moved = true;
        }
        if let Some((x, y)) = lunar_position(entry) {
            (hud.x, hud.y) = (x, y);
            moved = true;
        }
        if let Some(scale) = entry
            .get("options")
            .and_then(|o| o.get("scale"))
            .and_then(Value::as_f64)
            .filter(|s| s.is_finite())
        {
            hud.scale = (scale as f32).clamp(0.5, 2.0);
            moved = true;
        }
        if moved {
            changed.push(format!(
                "{}: {}",
                kind.title(),
                if hud.enabled { "on" } else { "off" }
            ));
        }
    }
    for (key, m, value) in LUNAR_MODS {
        if let Some(on) = enabled(key) {
            set_mod(settings, m, if on { value } else { 0 }, changed);
        }
    }
    let t = &mut settings.toggles;
    let mut flag = |name: &str, slot: &mut bool, on: Option<bool>| {
        if let Some(on) = on {
            *slot = on;
            changed.push(format!("{name}: {}", if on { "on" } else { "off" }));
        }
    };
    flag("Zoom", &mut t.zoom, enabled("ZOOM"));
    flag("Nick Hider", &mut t.nick_hider, enabled("NICK_HIDER"));
    flag("TNT Timer", &mut t.tnt_timer, enabled("TNT_COUNTDOWN"));
    let seven = mods.get("ONE_SEVEN_VISUALS").and_then(|v| {
        v.get("enabled").and_then(Value::as_bool).or_else(|| {
            v.get("ONE_SEVEN_ANIMATIONS_MODERN")?
                .get("enabled")?
                .as_bool()
        })
    });
    flag("1.7 Animations", &mut t.old_animations, seven);
}

/// Lunar's placement (an anchor and offsets in GUI pixels) as Bob's
/// fractions of the screen, measured on a 480 by 300 GUI; approximate,
/// since Lunar's offsets depend on the card's own size.
fn lunar_position(entry: &Value) -> Option<(f32, f32)> {
    let x = entry.get("x").and_then(Value::as_f64);
    let y = entry.get("y").and_then(Value::as_f64);
    if x.is_none() && y.is_none() {
        return None;
    }
    let (x, y) = (x.unwrap_or(0.0).max(0.0) as f32, y.unwrap_or(0.0) as f32);
    let anchor = entry
        .get("position")
        .and_then(Value::as_str)
        .unwrap_or("topLeft")
        .to_ascii_lowercase()
        .replace('_', "");
    let fx = if anchor.contains("right") {
        if x <= 2.0 {
            1.0
        } else {
            1.0 - (x + 60.0) / 480.0
        }
    } else if anchor.contains("center") || anchor.contains("centre") {
        0.44 + x / 480.0
    } else {
        x / 480.0
    };
    let fy = if anchor.starts_with("bottom") {
        1.0 - (y.abs() + 16.0) / 300.0
    } else if anchor.starts_with("middle") {
        0.5 + y / 300.0
    } else {
        y.max(0.0) / 300.0
    };
    Some((fx.clamp(0.0, 1.0), fy.clamp(0.0, 1.0)))
}

fn set_mod(settings: &mut Settings, m: Mod, value: u8, changed: &mut Vec<String>) {
    let spec = crate::mods::spec(m);
    settings.mods.values[m as usize] = value.min(spec.choices.len() as u8 - 1);
    changed.push(format!(
        "{}: {}",
        spec.title,
        settings.mods.label(m as usize)
    ));
}

/// OneClient: each mod's own config file says whether it is on.
fn oneclient(
    config: &dyn Fn(&str) -> Option<Value>,
    settings: &mut Settings,
    changed: &mut Vec<String>,
) {
    let on = |file: &str, key: &str| config(file)?.get(key)?.as_bool();
    if let Some(enabled) = on("freelook.json", "enabled") {
        set_mod(settings, Mod::Freelook, u8::from(enabled), changed);
    }
    if let Some(enabled) = on("skinlayers.json", "enabled") {
        set_mod(settings, Mod::Skin3d, u8::from(enabled), changed);
    }
    if let Some(enabled) = on("tooltipscroll.json", "canScroll") {
        set_mod(settings, Mod::ScrollTooltips, u8::from(enabled), changed);
    }
    if let Some(enabled) = on("chatting.json", "showChatHeads") {
        set_mod(settings, Mod::ChatHeads, u8::from(enabled), changed);
    }
    let physics = config("oitemphysic.json").and_then(|v| {
        v.get("options")?
            .get("ItemPhysicConfig")?
            .get("Toggle mod")?
            .as_bool()
    });
    if let Some(enabled) = physics {
        set_mod(settings, Mod::ItemPhysics, u8::from(enabled), changed);
    }
    if let Some(enabled) = on("autotext.json", "enabled") {
        set_mod(settings, Mod::AutoText, u8::from(enabled), changed);
    }
    if let Some(enabled) = on("fullbright.json", "enable") {
        settings.toggles.fullbright = enabled;
        changed.push(format!(
            "Fullbright: {}",
            if enabled { "on" } else { "off" }
        ));
    }
}

/// The vanilla `options.txt`: keys, FOV, sensitivity, brightness and render
/// distance. 1.8 writes LWJGL key numbers; newer versions `key.keyboard.*`.
fn options(text: &str, settings: &mut Settings, changed: &mut Vec<String>) {
    let mut pairs = Vec::new();
    for line in text.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let number = || value.trim().parse::<f32>().ok().filter(|v| v.is_finite());
        match key {
            "fov" => {
                if let Some(v) = number() {
                    settings.video.fov = (70.0 + v * 40.0).clamp(30.0, 110.0);
                    changed.push(format!("FOV: {}", settings.video.fov.round()));
                }
            }
            "mouseSensitivity" => {
                if let Some(v) = number() {
                    settings.video.sensitivity = v.clamp(0.0, 1.0);
                    changed.push("Mouse sensitivity".to_owned());
                }
            }
            "gamma" => {
                if let Some(v) = number() {
                    settings.video.gamma = v.clamp(0.0, 1.0);
                    changed.push("Brightness".to_owned());
                }
            }
            "renderDistance" => {
                if let Some(v) = number() {
                    let max = f32::from(crate::settings::MAX_RENDER_DISTANCE);
                    settings.video.render_distance = v.clamp(2.0, max) as u8;
                    changed.push(format!(
                        "Render distance: {}",
                        settings.video.render_distance
                    ));
                }
            }
            _ => {
                if let Some(bind) = key.strip_prefix("key_")
                    && let Some(name) = key_name(value.trim())
                {
                    pairs.push((bind.to_owned(), name));
                }
            }
        }
    }
    if !pairs.is_empty() {
        let mut bindings = settings.bindings;
        let before = bindings;
        for (description, name) in &pairs {
            let one = crate::bindings::Bindings::from_pairs(std::iter::once((
                description.as_str(),
                *name,
            )));
            if let Some(&bind) = crate::bindings::listed()
                .iter()
                .find(|b| b.description() == *description)
            {
                bindings.set(bind, one.key(bind));
            }
        }
        if bindings != before {
            settings.bindings = bindings;
            changed.push("Key bindings".to_owned());
        }
    }
}

/// A key as `options.txt` has it, as Bob's binding names: an LWJGL number
/// (1.8) or `key.keyboard.<name>` (1.13 and later). Mouse buttons are left.
pub fn key_name(value: &str) -> Option<&'static str> {
    if let Some(modern) = value.strip_prefix("key.keyboard.") {
        return MODERN.iter().find(|(m, _)| *m == modern).map(|(_, n)| *n);
    }
    let code: i32 = value.parse().ok()?;
    LWJGL.iter().find(|(c, _)| *c == code).map(|(_, n)| *n)
}

const LWJGL: [(i32, &str); 74] = [
    (2, "1"),
    (3, "2"),
    (4, "3"),
    (5, "4"),
    (6, "5"),
    (7, "6"),
    (8, "7"),
    (9, "8"),
    (10, "9"),
    (11, "0"),
    (12, "MINUS"),
    (13, "EQUALS"),
    (14, "BACK"),
    (15, "TAB"),
    (16, "Q"),
    (17, "W"),
    (18, "E"),
    (19, "R"),
    (20, "T"),
    (21, "Y"),
    (22, "U"),
    (23, "I"),
    (24, "O"),
    (25, "P"),
    (26, "LBRACKET"),
    (27, "RBRACKET"),
    (28, "RETURN"),
    (29, "LCONTROL"),
    (30, "A"),
    (31, "S"),
    (32, "D"),
    (33, "F"),
    (34, "G"),
    (35, "H"),
    (36, "J"),
    (37, "K"),
    (38, "L"),
    (39, "SEMICOLON"),
    (40, "APOSTROPHE"),
    (41, "GRAVE"),
    (42, "LSHIFT"),
    (43, "BACKSLASH"),
    (44, "Z"),
    (45, "X"),
    (46, "C"),
    (47, "V"),
    (48, "B"),
    (49, "N"),
    (50, "M"),
    (51, "COMMA"),
    (52, "PERIOD"),
    (53, "SLASH"),
    (54, "RSHIFT"),
    (56, "LMENU"),
    (57, "SPACE"),
    (58, "CAPITAL"),
    (59, "F1"),
    (60, "F2"),
    (61, "F3"),
    (62, "F4"),
    (63, "F5"),
    (64, "F6"),
    (65, "F7"),
    (66, "F8"),
    (67, "F9"),
    (68, "F10"),
    (87, "F11"),
    (88, "F12"),
    (157, "RCONTROL"),
    (184, "RMENU"),
    (200, "UP"),
    (203, "LEFT"),
    (205, "RIGHT"),
    (208, "DOWN"),
];

const MODERN: [(&str, &str); 23] = [
    ("w", "W"),
    ("a", "A"),
    ("s", "S"),
    ("d", "D"),
    ("e", "E"),
    ("q", "Q"),
    ("t", "T"),
    ("c", "C"),
    ("f", "F"),
    ("r", "R"),
    ("v", "V"),
    ("space", "SPACE"),
    ("tab", "TAB"),
    ("slash", "SLASH"),
    ("left.shift", "LSHIFT"),
    ("right.shift", "RSHIFT"),
    ("left.control", "LCONTROL"),
    ("right.control", "RCONTROL"),
    ("left.alt", "LMENU"),
    ("right.alt", "RMENU"),
    ("f2", "F2"),
    ("f5", "F5"),
    ("caps.lock", "CAPITAL"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::Bind;

    #[test]
    fn lunar_switches_huds_and_positions_carry_over() {
        let mods = serde_json::json!({
            "TOGGLE_SNEAK": {"enabled": true},
            "FREELOOK": {"panelIndex": 61},
            "MOTION_BLUR": {"enabled": true},
            "FPS": {"enabled": true, "options": {"scale": 1.76}},
            "CPS": {"x": -1.0, "y": 56.0, "enabled": true},
            "DIRECTION_HUD": {"position": "bottomRight", "x": 0.5, "y": -3.5, "enabled": false},
            "ONE_SEVEN_VISUALS": {"ONE_SEVEN_ANIMATIONS_MODERN": {"enabled": true}},
        });
        let mut settings = Settings::default();
        let mut changed = Vec::new();
        lunar(&mods, &mut settings, &mut changed);
        assert!(settings.mods.on(Mod::ToggleSneak));
        assert!(!settings.mods.on(Mod::Freelook), "unset switches stay");
        assert_eq!(settings.mods.get(Mod::MotionBlur), 2);
        assert!((settings.hud(HudKind::Fps).scale - 1.76).abs() < 0.01);
        let cps = settings.hud(HudKind::Cps);
        assert!(cps.enabled && cps.x == 0.0 && (cps.y - 56.0 / 300.0).abs() < 0.01);
        let dir = settings.hud(HudKind::Direction);
        assert!(!dir.enabled && dir.x == 1.0 && dir.y > 0.9);
        assert!(settings.toggles.old_animations);
        assert!(changed.iter().any(|c| c.starts_with("Toggle Sneak")));
    }

    #[test]
    fn options_files_old_and_new() {
        let mut settings = Settings::default();
        let mut changed = Vec::new();
        options(
            "fov:0.25\nmouseSensitivity:0.7\nkey_key.forward:200\nkey_key.sneak:key.keyboard.left.control\nkey_key.attack:-100\njunk\n",
            &mut settings,
            &mut changed,
        );
        assert_eq!(settings.video.fov, 80.0);
        assert!((settings.video.sensitivity - 0.7).abs() < 1e-6);
        use winit::keyboard::KeyCode;
        assert_eq!(settings.bindings.key(Bind::Forward), KeyCode::ArrowUp);
        assert_eq!(settings.bindings.key(Bind::Sneak), KeyCode::ControlLeft);
        assert_eq!(key_name("-100"), None);
        assert_eq!(key_name("57"), Some("SPACE"));
    }

    #[test]
    fn oneclient_files() {
        let files = |name: &str| match name {
            "freelook.json" => Some(serde_json::json!({"enabled": true})),
            "oitemphysic.json" => {
                Some(serde_json::json!({"options": {"ItemPhysicConfig": {"Toggle mod": true}}}))
            }
            "chatting.json" => Some(serde_json::json!({"showChatHeads": true})),
            _ => None,
        };
        let mut settings = Settings::default();
        let mut changed = Vec::new();
        oneclient(&files, &mut settings, &mut changed);
        assert_eq!(settings.mods.get(Mod::Freelook), 1);
        assert!(settings.mods.on(Mod::ItemPhysics) && settings.mods.on(Mod::ChatHeads));
        assert_eq!(changed.len(), 3);
    }

    /// `cargo test real_home_dry_run -- --ignored --nocapture`: what an
    /// import from this Mac's clients would change, written nowhere.
    #[test]
    #[ignore = "reads the real home folder"]
    fn real_home_dry_run() {
        let home = std::path::PathBuf::from(std::env::var_os("HOME").unwrap());
        for source in sources(&home) {
            let mut settings = Settings::default();
            let changed = import(&source, &mut settings);
            println!("{} [{}]: {changed:?}", source.label(), source.key());
        }
    }
}
