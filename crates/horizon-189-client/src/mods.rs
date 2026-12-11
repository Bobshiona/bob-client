//! Bob's newer mods: their saved choices in one table, the way
//! `cosmetics::OPTIONS` keeps the cosmetic cards. Each sits on a poster's
//! sheet: either beside the mod it extends (Toggle Sneak on Toggle Sprint)
//! or on one of the group posters (`GROUPS`).
use serde_json::Value;

/// One mod's index into `OPTIONS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mod {
    ToggleSneak,
    Freelook,
    MotionBlur,
    ChunkBorders,
    AutoGg,
    AutoText,
    Levelhead,
    Quickplay,
    TeamView,
    RequestPopups,
    TierTagger,
    KillSound,
    BossBar,
    TitleScale,
    ScoreboardLook,
    TabPing,
    NametagLook,
    ScrollTooltips,
    ItemInfo,
    Waypoints,
    Markers,
    HeldItemScale,
    ChatHeads,
    ShinyPots,
    ItemPhysics,
    Items2d,
    Skin3d,
    ClearGlass,
    SwingStyle,
    ItemInspect,
    ThrowAnimation,
    KillEffect,
    EmoteMusic,
    SwingReset,
    HitEffect,
    LootBeams,
    KillStreaks,
    ActiveMods,
    TargetHud,
    BlockStyle,
    HitSound,
    ComboInk,
    VictoryCam,
    EmoteStage,
    WeatherMood,
    LivingFaces,
    CrowdSync,
}

/// Where a mod's row lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    /// On the sheet of the poster with this id.
    Beside(&'static str),
    /// On a group poster (`GROUPS`).
    Group(u8),
}

pub struct Spec {
    pub id: &'static str,
    pub title: &'static str,
    pub note: &'static str,
    pub choices: &'static [&'static str],
    pub default: u8,
    pub home: Home,
}

const SWITCH: &[&str] = &["Off", "On"];

/// Group posters: id, title, note.
pub const GROUPS: [(&str, &str, &str); 3] = [
    ("hypixel_mods", "Hypixel", "Game-end GG, levels, quickplay"),
    (
        "interface_mods",
        "Interface",
        "Boss bar, titles, tab, tooltips",
    ),
    (
        "world_mods",
        "World Visuals",
        "Item physics, 3D skins, glass",
    ),
];

pub const HYPIXEL: u8 = 0;
pub const INTERFACE: u8 = 1;
pub const WORLD: u8 = 2;

pub const OPTIONS: [Spec; 47] = [
    Spec {
        id: "toggle_sneak",
        title: "Toggle Sneak",
        note: "Tap to crouch, tap again to stand",
        choices: SWITCH,
        default: 0,
        home: Home::Beside("toggle_sprint"),
    },
    Spec {
        id: "freelook",
        title: "Freelook (hold V)",
        note: "Look around without turning",
        choices: &["Off", "Off on Hypixel", "Everywhere"],
        default: 0,
        home: Home::Beside("zoom"),
    },
    Spec {
        id: "motion_blur",
        title: "Motion Blur",
        note: "Frames blend as you turn",
        choices: &["Off", "Light", "Medium", "Strong"],
        default: 0,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "chunk_borders",
        title: "Chunk Borders (F3+G)",
        note: "Chunk edges around you",
        choices: SWITCH,
        default: 1,
        home: Home::Beside("block_outline"),
    },
    Spec {
        id: "auto_gg",
        title: "AutoGG",
        note: "Says it when a game ends",
        choices: &["Off", "gg", "GG", "gg wp", "Good game"],
        default: 0,
        home: Home::Group(HYPIXEL),
    },
    Spec {
        id: "auto_text",
        title: "AutoText Hotkeys",
        note: "Set with /bobtext 1 <message>",
        choices: SWITCH,
        default: 0,
        home: Home::Group(HYPIXEL),
    },
    Spec {
        id: "levelhead",
        title: "Levelhead",
        note: "Network level or Bed Wars stars",
        choices: &["Off", "Network level", "Bed Wars stars"],
        default: 0,
        home: Home::Group(HYPIXEL),
    },
    Spec {
        id: "quickplay",
        title: "Quickplay (M)",
        note: "Pick a game, join it",
        choices: SWITCH,
        default: 1,
        home: Home::Group(HYPIXEL),
    },
    Spec {
        id: "team_view",
        title: "Team View",
        note: "Team colour over teammates",
        choices: SWITCH,
        default: 0,
        home: Home::Group(HYPIXEL),
    },
    Spec {
        id: "request_popups",
        title: "Request Popups",
        note: "Accept party and friend requests in a click",
        choices: SWITCH,
        default: 1,
        home: Home::Group(HYPIXEL),
    },
    Spec {
        id: "tier_tagger",
        title: "Tier Tagger",
        note: "PvP tier list rank on nametags",
        choices: SWITCH,
        default: 0,
        home: Home::Group(HYPIXEL),
    },
    Spec {
        id: "kill_sound",
        title: "Kill Sound",
        note: "Plays when your hit finishes someone",
        choices: &["Off", "Ding", "Level Up", "Anvil", "Pop"],
        default: 0,
        home: Home::Beside("hit_color"),
    },
    Spec {
        id: "boss_bar",
        title: "Boss Bar",
        note: "Hypixel's top banner",
        choices: &["Vanilla", "Text only", "Hidden"],
        default: 0,
        home: Home::Group(INTERFACE),
    },
    Spec {
        id: "title_scale",
        title: "Title Size",
        note: "Big screen titles",
        choices: &["100%", "75%", "50%", "Hidden"],
        default: 0,
        home: Home::Group(INTERFACE),
    },
    Spec {
        id: "scoreboard_look",
        title: "Scoreboard",
        note: "Sidebar background",
        choices: &["Vanilla", "Clear", "Hidden"],
        default: 0,
        home: Home::Group(INTERFACE),
    },
    Spec {
        id: "tab_ping",
        title: "Tab Ping in ms",
        note: "Milliseconds instead of bars",
        choices: SWITCH,
        default: 0,
        home: Home::Group(INTERFACE),
    },
    Spec {
        id: "nametag_look",
        title: "Nametags",
        note: "Background behind names",
        choices: &["Vanilla", "Clear", "Text shadow"],
        default: 0,
        home: Home::Group(INTERFACE),
    },
    Spec {
        id: "scroll_tooltips",
        title: "Scrollable Tooltips",
        note: "Wheel moves long tooltips",
        choices: SWITCH,
        default: 1,
        home: Home::Group(INTERFACE),
    },
    Spec {
        id: "item_info",
        title: "Item Info",
        note: "Enchants under the held item's name",
        choices: SWITCH,
        default: 0,
        home: Home::Group(INTERFACE),
    },
    Spec {
        id: "waypoints",
        title: "Waypoints (N)",
        note: "Saved spots, not on Hypixel",
        choices: SWITCH,
        default: 0,
        home: Home::Group(INTERFACE),
    },
    Spec {
        id: "markers",
        title: "Markers (Z)",
        note: "Ping a spot for Bob teammates",
        choices: SWITCH,
        default: 0,
        home: Home::Group(INTERFACE),
    },
    Spec {
        id: "held_item_scale",
        title: "Held Item Size",
        note: "First-person item scale",
        choices: &["100%", "90%", "80%", "70%", "60%", "50%"],
        default: 0,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "chat_heads",
        title: "Chat Heads",
        note: "Sender's face beside messages",
        choices: SWITCH,
        default: 0,
        home: Home::Beside("compact_chat"),
    },
    Spec {
        id: "shiny_pots",
        title: "Shiny Pots",
        note: "Potions keep their glint",
        choices: SWITCH,
        default: 0,
        home: Home::Beside("glint_color"),
    },
    Spec {
        id: "item_physics",
        title: "Item Physics",
        note: "Drops lie flat on the ground",
        choices: SWITCH,
        default: 0,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "items_2d",
        title: "2D Items",
        note: "Drops face you as flat icons",
        choices: SWITCH,
        default: 0,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "skin_3d",
        title: "3D Skins",
        note: "Skin layers stand out nearby",
        choices: SWITCH,
        default: 0,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "clear_glass",
        title: "Clear Glass",
        note: "Glass keeps only its frame",
        choices: &["Off", "Frame", "Invisible"],
        default: 0,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "swing_style",
        title: "Swing Style",
        note: "How the held item swings (looks only)",
        choices: &["Vanilla", "Smooth", "Slash", "Spin", "Push", "Chop"],
        default: 0,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "item_inspect",
        title: "Item Inspect (R)",
        note: "Show off the held item: any sword, bow, rod",
        choices: SWITCH,
        default: 1,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "throw_animation",
        title: "Throw Animation",
        note: "Dropped items fly out of the hand",
        choices: SWITCH,
        default: 1,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "kill_effect",
        title: "Kill Effect",
        note: "Plays where your kill falls (only you see it)",
        choices: &[
            "Off",
            "Lightning",
            "Soul Rise",
            "Confetti",
            "Black Hole",
            "Crimson Burst",
            "Gold Rain",
        ],
        default: 0,
        home: Home::Beside("hit_color"),
    },
    Spec {
        id: "emote_music",
        title: "Emote Music",
        note: "Each dance's own beat while you emote (Music volume)",
        choices: SWITCH,
        default: 1,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "swing_reset",
        title: "Swing Reset",
        note: "Every click restarts the swing at once (looks only)",
        choices: &["Vanilla", "Instant"],
        default: 0,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "hit_effect",
        title: "Hit Effect",
        note: "Sparks and a ring where your hits land (only you see it)",
        choices: &["Off", "Sparks", "Ring", "Both"],
        default: 0,
        home: Home::Beside("hit_color"),
    },
    Spec {
        id: "loot_beams",
        title: "Loot Beams",
        note: "A glowing column over valuable drops",
        choices: &["Off", "Valuables", "All drops"],
        default: 1,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "kill_streaks",
        title: "Kill Streaks",
        note: "Double Kill, Triple Kill... on your kills in a row",
        choices: SWITCH,
        default: 1,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "active_mods",
        title: "Active Mods",
        note: "The mods you have on, listed in the top right",
        choices: SWITCH,
        default: 0,
        home: Home::Group(INTERFACE),
    },
    Spec {
        id: "target_hud",
        title: "Target HUD",
        note: "The player you last hit: their face, name and held item",
        choices: SWITCH,
        default: 1,
        home: Home::Group(INTERFACE),
    },
    Spec {
        id: "block_style",
        title: "Block Style",
        note: "How the sword moves when you block-hit (looks only)",
        choices: &["Vanilla", "Slide", "Push", "Tap", "Spin", "Low"],
        default: 0,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "hit_sound",
        title: "Hit Sounds",
        note: "A sound of Bob's own when your hits land (only you hear it)",
        choices: &["Off", "Crisp", "Punch", "Glass", "Pop", "Sub"],
        default: 0,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "combo_ink",
        title: "Combo Ink",
        note: "Your hits leave a brush stroke in the air that deepens with the combo",
        choices: SWITCH,
        default: 0,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "victory_cam",
        title: "Victory Cam",
        note: "When you win a game, the camera circles you while you strike a pose",
        choices: SWITCH,
        default: 1,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "emote_stage",
        title: "Emote Stage",
        note: "A dance floor lights up under you while you dance, flashing on the beat",
        choices: SWITCH,
        default: 1,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "weather_mood",
        title: "Weather Mood",
        note: "The sky and fog take on the colour of the song you're playing",
        choices: SWITCH,
        default: 0,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "living_faces",
        title: "Living Faces",
        note: "Players blink now and then and wince when they're hit",
        choices: SWITCH,
        default: 1,
        home: Home::Group(WORLD),
    },
    Spec {
        id: "crowd_sync",
        title: "Crowd Sync",
        note: "See other Bob players' dances, and start yours on their beat",
        choices: SWITCH,
        default: 1,
        home: Home::Group(WORLD),
    },
];

pub fn spec(m: Mod) -> &'static Spec {
    &OPTIONS[m as usize]
}

/// The mods on a group poster's sheet, by index.
pub fn in_group(group: u8) -> impl Iterator<Item = u8> {
    (0..OPTIONS.len() as u8).filter(move |&i| OPTIONS[usize::from(i)].home == Home::Group(group))
}

/// The mods whose rows sit on the poster with this id.
pub fn beside(id: &'static str) -> impl Iterator<Item = u8> {
    (0..OPTIONS.len() as u8).filter(move |&i| OPTIONS[usize::from(i)].home == Home::Beside(id))
}

/// AutoText hotkeys: how many, and their messages until `/bobtext` sets them.
pub const AUTO_TEXTS: usize = 4;
const DEFAULT_TEXTS: [&str; AUTO_TEXTS] = ["gg", "/l", "/rq", "gl"];

/// The saved choice per `OPTIONS` row, plus AutoText's messages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choices {
    pub values: [u8; OPTIONS.len()],
    pub texts: [String; AUTO_TEXTS],
}

impl Default for Choices {
    fn default() -> Self {
        Self {
            values: std::array::from_fn(|i| OPTIONS[i].default),
            texts: DEFAULT_TEXTS.map(str::to_owned),
        }
    }
}

impl Choices {
    pub fn get(&self, m: Mod) -> u8 {
        self.values[m as usize]
    }

    /// Any choice but the first.
    pub fn on(&self, m: Mod) -> bool {
        self.get(m) != 0
    }

    #[cfg(test)]
    pub fn set(&mut self, m: Mod, value: u8) {
        let n = spec(m).choices.len() as u8;
        self.values[m as usize] = value.min(n - 1);
    }

    pub fn cycle(&mut self, option: usize) {
        let n = OPTIONS[option].choices.len().max(1);
        self.values[option] = ((usize::from(self.values[option]) + 1) % n) as u8;
    }

    /// The choice's label.
    pub fn label(&self, option: usize) -> &'static str {
        let choices = OPTIONS[option].choices;
        choices[usize::from(self.values[option]) % choices.len()]
    }

    pub fn parse(value: Option<&Value>) -> Self {
        let mut out = Self::default();
        for (i, spec) in OPTIONS.iter().enumerate() {
            if let Some(v) = value.and_then(|v| v.get(spec.id)).and_then(Value::as_u64) {
                out.values[i] = (v as usize % spec.choices.len()) as u8;
            }
        }
        if let Some(texts) = value
            .and_then(|v| v.get("auto_texts"))
            .and_then(Value::as_array)
        {
            for (slot, text) in out.texts.iter_mut().zip(texts) {
                if let Some(text) = text.as_str() {
                    *slot = clean_text(text);
                }
            }
        }
        out
    }

    pub fn to_json(&self) -> Value {
        let mut map: serde_json::Map<String, Value> = OPTIONS
            .iter()
            .zip(self.values)
            .map(|(spec, v)| (spec.id.to_owned(), Value::from(v)))
            .collect();
        map.insert(
            "auto_texts".into(),
            Value::from(self.texts.iter().map(String::as_str).collect::<Vec<_>>()),
        );
        Value::Object(map)
    }
}

/// A chat message as the server accepts it: no control or section
/// characters, at most 100 characters (`C01PacketChatMessage`).
pub fn clean_text(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control() && *c != '§')
        .take(100)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Hypixel, by the address the player joined.
pub fn is_hypixel(server: &str) -> bool {
    let host = server.rsplit_once(':').map_or(server, |(h, _)| h);
    let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
    host == "hypixel.net" || host.ends_with(".hypixel.net") || host == "hypixel.io"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_and_enum_line_up() {
        assert_eq!(spec(Mod::ClearGlass).id, "clear_glass");
        assert_eq!(spec(Mod::ToggleSneak).id, "toggle_sneak");
        assert_eq!(spec(Mod::KillSound).id, "kill_sound");
        let ids: std::collections::HashSet<_> = OPTIONS.iter().map(|s| s.id).collect();
        assert_eq!(ids.len(), OPTIONS.len());
        assert!(
            OPTIONS
                .iter()
                .all(|s| usize::from(s.default) < s.choices.len())
        );
    }

    #[test]
    fn choices_round_trip_and_reject_junk() {
        let mut c = Choices::default();
        c.set(Mod::AutoGg, 3);
        c.texts[1] = "/play bedwars_eight_one".into();
        let back = Choices::parse(Some(&c.to_json()));
        assert_eq!(back, c);
        let junk = serde_json::json!({"auto_gg": 99, "auto_texts": [5, "a§cb\n"]});
        let parsed = Choices::parse(Some(&junk));
        assert!(usize::from(parsed.get(Mod::AutoGg)) < spec(Mod::AutoGg).choices.len());
        assert_eq!(parsed.texts[0], "gg");
        assert_eq!(parsed.texts[1], "acb");
    }

    #[test]
    fn hypixel_hosts() {
        assert!(is_hypixel("mc.hypixel.net"));
        assert!(is_hypixel("hypixel.net:25565"));
        assert!(!is_hypixel("nothypixel.net"));
        assert!(!is_hypixel("localhost"));
    }
}
