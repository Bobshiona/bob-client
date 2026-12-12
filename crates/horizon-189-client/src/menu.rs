//! Native Right Shift mod drawer: warm charcoal, orange and cream. Favorites,
//! search and quick actions share a compact inventory; card bodies open real
//! settings, with the actual HUD visible behind them and a drag editor.
pub(crate) mod poster;

use crate::workshop_art as art;
use crate::{
    settings::{CROSSHAIRS, GameMode, HudKind, MenuPreset, Settings},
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
    SprintReview,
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
    // Legacy identity retained; vanilla Video Settings owns this control.
    #[allow(dead_code)]
    FpsLimit,
    MetalHud,
    TimeChanger,
    ClearWeather,
    HudTheme,
    ChatTimestamps,
    CompactChat,
    NoHurtCam,
    HitColor,
    GlintColor,
    NickHider,
    ParticleMultiplier,
    ArmorDurability,
    OwnNametag,
    LowFire,
    OldAnimations,
    TntTimer,
    BridgeTrainer,
    BridgePace,
    Lyrics,
    LyricsExtra(u8),
    /// Bob cosmetics: one poster whose sheet holds the `Cosmetic` rows.
    Cosmetics,
    /// A Bob cosmetic choice (`cosmetics::OPTIONS`).
    Cosmetic(u8),
    /// One of Bob's newer mods (`mods::OPTIONS`), on its home poster's sheet.
    Mod(u8),
    /// A group poster (`mods::GROUPS`) whose sheet holds its `Mod` rows.
    ModGroup(u8),
    LyricsSize,
    LyricsColor,
    LyricsOpacity,
    LyricsMotion,
    LyricsFights,
    LyricsSync,
    LyricsNext,
    LyricsKaraoke,
    SongNote,
    LyricsRomanize,
    LyricsLobbies,
    // Preserve Entry layout/asset IDs while its control lives under Esc.
    #[allow(dead_code)]
    MaxFps,
    Mode(GameMode),
}

/// Frame caps the FPS card cycles through; 0 follows the display.
pub const FPS_LIMITS: [u32; 7] = [0, 60, 120, 144, 240, 360, u32::MAX];

fn entries() -> Vec<Entry> {
    // Vanilla video options and Max FPS live under Esc, never in this catalogue.
    // Bridge Trainer's card follows its mode, so it has no switch of its own.
    // The HUD mods in the mockup's order around Armor (04 of the HUD tab):
    // CPS, FPS, Keystrokes, Armor, Potions, then the rest.
    const FIRST: [HudKind; 5] = [
        HudKind::Cps,
        HudKind::Fps,
        HudKind::Keystrokes,
        HudKind::Armor,
        HudKind::Potions,
    ];
    let mut list: Vec<Entry> = FIRST
        .iter()
        .chain(HudKind::ALL.iter().filter(|k| !FIRST.contains(k)))
        .filter(|&&k| k != HudKind::Bridge && k != HudKind::Lyrics)
        .map(|&k| Entry::Hud(k))
        .collect();
    list.extend([
        Entry::Zoom,
        Entry::SmoothZoom,
        Entry::ToggleSprint,
        Entry::SprintReview,
        Entry::RawInput,
        Entry::Fullbright,
        Entry::KeepChunks,
        Entry::DynamicFov,
        Entry::ScoreboardNumbers,
        Entry::Crosshair,
        Entry::BlockOutline,
        Entry::MetalHud,
        Entry::TimeChanger,
        Entry::ClearWeather,
        Entry::NoHurtCam,
        Entry::ArmorDurability,
        Entry::HitColor,
        Entry::GlintColor,
        Entry::ParticleMultiplier,
        Entry::OwnNametag,
        Entry::LowFire,
        Entry::OldAnimations,
        Entry::TntTimer,
        Entry::BridgeTrainer,
        Entry::BridgePace,
        Entry::Lyrics,
        Entry::LyricsSize,
        Entry::LyricsColor,
        Entry::LyricsOpacity,
        Entry::LyricsMotion,
        Entry::LyricsFights,
        Entry::LyricsSync,
        Entry::LyricsNext,
        Entry::LyricsKaraoke,
        Entry::SongNote,
        Entry::LyricsRomanize,
        Entry::LyricsLobbies,
        Entry::ChatTimestamps,
        Entry::CompactChat,
        Entry::NickHider,
        Entry::HudTheme,
    ]);
    list.extend((0..crate::lyrics::EXTRA_OPTIONS.len() as u8).map(Entry::LyricsExtra));
    list.extend((0..crate::mods::GROUPS.len() as u8).map(Entry::ModGroup));
    list.extend((0..crate::mods::OPTIONS.len() as u8).map(Entry::Mod));
    // Cosmetics are not mods: they have their own key and locker.
    list.extend(GameMode::ALL.map(Entry::Mode));
    list
}

/// The rail's groups.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Category {
    #[default]
    All,
    Favorites,
    Combat,
    Hud,
    Visual,
    Music,
    Performance,
    /// The game-mode setups, behind the icon column's badge, not a tab.
    Modes,
    /// Everything but the HUD (the poster menu's third tab).
    Gameplay,
}

impl Category {
    /// The tabs, in order.
    pub const ALL: [Category; 7] = [
        Category::All,
        Category::Favorites,
        Category::Combat,
        Category::Hud,
        Category::Visual,
        Category::Music,
        Category::Performance,
    ];

    /// Narrow screens' tab labels.
    fn short(self) -> &'static str {
        match self {
            Category::Favorites => "★",
            Category::Performance => "Perf",
            other => other.title(),
        }
    }

    fn title(self) -> &'static str {
        match self {
            Category::All => "All",
            Category::Favorites => "Favorites",
            Category::Combat => "Combat",
            Category::Hud => "HUD",
            Category::Visual => "Visual",
            Category::Music => "Music",
            Category::Performance => "Performance",
            Category::Modes => "Modes",
            Category::Gameplay => "Gameplay",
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
                HudKind::Clock => "hud_clock",
                HudKind::Direction => "hud_direction",
                HudKind::Items => "hud_items",
                HudKind::Resources => "hud_resources",
                HudKind::Saturation => "hud_saturation",
                HudKind::Held => "hud_held",
                HudKind::Server => "hud_server",
                HudKind::Pack => "hud_pack",
                HudKind::Memory => "hud_memory",
                HudKind::Day => "hud_day",
                HudKind::Combo => "hud_combo",
                HudKind::Cooldowns => "hud_cooldowns",
                HudKind::Stopwatch => "hud_stopwatch",
                HudKind::Playtime => "hud_playtime",
                HudKind::Bridge => "hud_bridge",
                HudKind::Lyrics => "hud_lyrics",
            },
            Self::Zoom => "zoom",
            Self::SmoothZoom => "smooth_zoom",
            Self::ToggleSprint => "toggle_sprint",
            Self::SprintReview => "sprint_review",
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
            Self::TimeChanger => "time_changer",
            Self::ClearWeather => "clear_weather",
            Self::HudTheme => "hud_theme",
            Self::ChatTimestamps => "chat_timestamps",
            Self::CompactChat => "compact_chat",
            Self::NoHurtCam => "no_hurt_cam",
            Self::HitColor => "hit_color",
            Self::NickHider => "nick_hider",
            Self::ParticleMultiplier => "particle_multiplier",
            Self::ArmorDurability => "armor_durability",
            Self::OwnNametag => "own_nametag",
            Self::LowFire => "low_fire",
            Self::OldAnimations => "old_animations",
            Self::TntTimer => "tnt_timer",
            Self::BridgeTrainer => "bridge_trainer",
            Self::BridgePace => "bridge_pace",
            Self::Lyrics => "lyrics",
            Self::LyricsExtra(i) => crate::lyrics::EXTRA_OPTIONS[usize::from(i)].0,
            Self::Cosmetics => "cosmetics",
            Self::Cosmetic(i) => crate::cosmetics::OPTIONS[usize::from(i)].0,
            Self::Mod(i) => crate::mods::OPTIONS[usize::from(i)].id,
            Self::ModGroup(g) => crate::mods::GROUPS[usize::from(g)].0,
            Self::LyricsSize => "lyrics_size",
            Self::LyricsColor => "lyrics_color",
            Self::LyricsOpacity => "lyrics_opacity",
            Self::LyricsMotion => "lyrics_motion",
            Self::LyricsFights => "lyrics_fights",
            Self::LyricsSync => "lyrics_sync",
            Self::LyricsNext => "lyrics_next",
            Self::LyricsKaraoke => "lyrics_karaoke",
            Self::SongNote => "song_note",
            Self::LyricsRomanize => "lyrics_romanize",
            Self::LyricsLobbies => "lyrics_lobbies",
            Self::MaxFps => "max_fps",
            Self::GlintColor => "glint_color",
            Self::Mode(mode) => mode.key(),
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Entry::Hud(kind) => kind.title(),
            Entry::Zoom => "Zoom (C)",
            Entry::SmoothZoom => "Smooth Zoom",
            Entry::ToggleSprint => "Toggle Sprint",
            Entry::SprintReview => "W-tap review",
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
            Entry::TimeChanger => "Time Changer",
            Entry::ClearWeather => "Clear Weather",
            Entry::HudTheme => "HUD Theme",
            Entry::ChatTimestamps => "Chat Timestamps",
            Entry::CompactChat => "Compact Chat",
            Entry::NoHurtCam => "No Hurt Cam",
            Entry::HitColor => "Hit Color",
            Entry::NickHider => "Nick Hider",
            Entry::ParticleMultiplier => "Particle Multiplier",
            Entry::ArmorDurability => "Armor Durability",
            Entry::OwnNametag => "Own Nametag",
            Entry::LowFire => "Low Fire",
            Entry::OldAnimations => "1.7 Animations",
            Entry::TntTimer => "TNT Timer",
            Entry::BridgeTrainer => "Bridge Trainer",
            Entry::BridgePace => "Bridge Pace",
            Entry::Lyrics => "Lyrics",
            Entry::LyricsExtra(i) => crate::lyrics::EXTRA_OPTIONS[usize::from(i)].1,
            Entry::Cosmetics => "Cosmetics",
            Entry::Cosmetic(i) => crate::cosmetics::OPTIONS[usize::from(i)].1,
            Entry::Mod(i) => crate::mods::OPTIONS[usize::from(i)].title,
            Entry::ModGroup(g) => crate::mods::GROUPS[usize::from(g)].1,
            Entry::LyricsSize => "Lyrics Size",
            Entry::LyricsColor => "Lyrics Color",
            Entry::LyricsOpacity => "Lyrics Opacity",
            Entry::LyricsMotion => "Lyrics Motion",
            Entry::LyricsFights => "Lyrics In Fights",
            Entry::LyricsSync => "Lyrics Sync",
            Entry::LyricsNext => "Next Lyric Line",
            Entry::LyricsKaraoke => "Karaoke Fill",
            Entry::SongNote => "Song Note",
            Entry::LyricsRomanize => "Romanized Line",
            Entry::LyricsLobbies => "Lobbies Only",
            Entry::MaxFps => "Max FPS",
            Entry::GlintColor => "Glint Color",
            Entry::Mode(mode) => mode.title(),
        }
    }

    /// New labels use translation keys; title/note remain catalogue search metadata.
    fn localized_title(self, res: &crate::ui::Resources) -> &str {
        res.translate(if self == Entry::SprintReview {
            "horizon.review.option"
        } else {
            self.title()
        })
    }
    fn localized_note(self, res: &crate::ui::Resources) -> &str {
        res.translate(if self == Entry::SprintReview {
            "horizon.review.note"
        } else {
            self.note()
        })
    }

    pub fn category(self) -> Category {
        if let Some(host) = self.mod_host() {
            return host.category();
        }
        match self {
            Entry::ModGroup(g) => match g {
                crate::mods::WORLD => Category::Visual,
                _ => Category::Hud,
            },
            Entry::Mod(_) => Category::Hud,
            Entry::Zoom
            | Entry::SmoothZoom
            | Entry::ToggleSprint
            | Entry::SprintReview
            | Entry::RawInput
            | Entry::NoHurtCam
            | Entry::OldAnimations
            | Entry::HitColor
            | Entry::TntTimer
            | Entry::BridgeTrainer
            | Entry::BridgePace
            | Entry::Crosshair
            | Entry::BlockOutline => Category::Combat,
            Entry::Hud(_)
            | Entry::ArmorDurability
            | Entry::HudTheme
            | Entry::ScoreboardNumbers
            | Entry::ChatTimestamps
            | Entry::CompactChat
            | Entry::NickHider => Category::Hud,
            Entry::Fullbright
            | Entry::Brightness
            | Entry::Clouds
            | Entry::TimeChanger
            | Entry::ClearWeather
            | Entry::GlintColor
            | Entry::ParticleMultiplier
            | Entry::Particles
            | Entry::OwnNametag
            | Entry::LowFire
            | Entry::DynamicFov
            | Entry::Mipmaps
            | Entry::Cosmetics
            | Entry::Cosmetic(_) => Category::Visual,
            Entry::Lyrics
            | Entry::LyricsExtra(_)
            | Entry::LyricsSize
            | Entry::LyricsColor
            | Entry::LyricsOpacity
            | Entry::LyricsMotion
            | Entry::LyricsFights
            | Entry::LyricsSync
            | Entry::LyricsNext
            | Entry::LyricsKaraoke
            | Entry::SongNote
            | Entry::LyricsRomanize
            | Entry::LyricsLobbies => Category::Music,
            Entry::FpsLimit | Entry::MaxFps | Entry::MetalHud | Entry::KeepChunks => {
                Category::Performance
            }
            Entry::Mode(_) => Category::Modes,
        }
    }

    /// The poster a `Mod` row lives on.
    pub fn mod_host(self) -> Option<Entry> {
        let Entry::Mod(i) = self else {
            return None;
        };
        Some(match crate::mods::OPTIONS[usize::from(i)].home {
            crate::mods::Home::Group(g) => Entry::ModGroup(g),
            crate::mods::Home::Beside(id) => entries().into_iter().find(|e| e.id() == id)?,
        })
    }

    /// The Lyrics row's own settings, shown when it is expanded.
    pub fn lyric_child(self) -> bool {
        self.category() == Category::Music && self != Entry::Lyrics
    }

    /// Shown under the title: what the card is part of.
    fn note(self) -> &'static str {
        match self {
            Entry::Hud(HudKind::Cooldowns) => "Waits the server announces",
            Entry::Hud(HudKind::Stopwatch) => "Start and stop with H",
            Entry::Hud(HudKind::Playtime) => "This session's time",
            Entry::Hud(_) => "HUD · drag in Edit HUD",
            Entry::FpsLimit => "Frames per second",
            Entry::RawInput => "No mouse acceleration",
            Entry::SprintReview => "Post-fight W-tap / sprint reset timing",
            Entry::MetalHud => "GPU stats, next launch",
            Entry::KeepChunks => "Past the server's distance",
            Entry::DynamicFov => "Sprint, speed and bow zoom",
            Entry::Particles => "Fewer is faster",
            Entry::Brightness => "Moody to Bright",
            Entry::Mipmaps => "Smoother distant blocks",
            Entry::Clouds => "Off is faster",
            Entry::TimeChanger => "Your sky only",
            Entry::ClearWeather => "No rain or snow, your view only",
            Entry::HudTheme => "Skin for every HUD card",
            Entry::ChatTimestamps => "Local time on each message",
            Entry::CompactChat => "Repeats stack as (x2)",
            Entry::NickHider => "Your name shows as You",
            Entry::ArmorDurability => "Numbers on Armor Status",
            Entry::OwnNametag => "Your name over you in F5",
            Entry::LowFire => "Burning flames sit lower",
            Entry::OldAnimations => "Block-hits show the swing",
            Entry::TntTimer => "Learns each server's fuse",
            Entry::BridgeTrainer => "Melody or graph from your clicks",
            Entry::BridgePace => "Your own rhythm, or a set BPS",
            Entry::Lyrics => "Now Playing, from any app",
            Entry::LyricsSize => "Small to Huge",
            Entry::LyricsColor => "Gradient across the words",
            Entry::LyricsOpacity => "How strongly they show",
            Entry::LyricsMotion => "How a new line arrives",
            Entry::LyricsFights => "After a hit, for 4 s",
            Entry::LyricsSync => "Earlier or later",
            Entry::LyricsNext => "The line after, fainter",
            Entry::LyricsKaraoke => "Words light up as sung",
            Entry::SongNote => "Title when a song starts",
            Entry::LyricsRomanize => "Latin letters under K-pop, J-pop",
            Entry::LyricsLobbies => "Hidden once a game starts",
            Entry::MaxFps => "Unlimited frames, CPU and GPU overlap",
            Entry::NoHurtCam => "No camera shake on damage",
            Entry::Mod(i) => crate::mods::OPTIONS[usize::from(i)].note,
            Entry::ModGroup(g) => crate::mods::GROUPS[usize::from(g)].2,
            _ => self.category().title(),
        }
    }

    /// A switch state, or `None` for value cards (crosshair, outline, frame
    /// limit).
    pub fn enabled(self, settings: &Settings) -> Option<bool> {
        if let Entry::Cosmetic(i) = self {
            let i = usize::from(i);
            return (crate::cosmetics::choices(i).len() == 2)
                .then(|| settings.cosmetics.values[i] != 0);
        }
        if let Entry::Mod(i) = self {
            let i = usize::from(i);
            return (crate::mods::OPTIONS[i].choices.len() == 2)
                .then(|| settings.mods.values[i] != 0);
        }
        if let Entry::LyricsExtra(i) = self
            && crate::lyrics::EXTRA_OPTIONS[usize::from(i)].2.len() == 2
        {
            return Some(settings.lyrics.extras[usize::from(i)] != 0);
        }
        let t = &settings.toggles;
        Some(match self {
            Entry::Hud(kind) => settings.hud(kind).enabled,
            Entry::Zoom => t.zoom,
            Entry::SmoothZoom => t.smooth_zoom,
            Entry::ToggleSprint => t.toggle_sprint,
            Entry::SprintReview => t.sprint_review,
            Entry::RawInput => t.raw_input,
            Entry::Fullbright => t.fullbright,
            Entry::KeepChunks => t.keep_chunks,
            Entry::DynamicFov => t.dynamic_fov,
            Entry::ScoreboardNumbers => t.scoreboard_numbers,
            Entry::MetalHud => t.metal_hud,
            Entry::ClearWeather => t.clear_weather,
            Entry::NoHurtCam => t.no_hurt_cam,
            Entry::NickHider => t.nick_hider,
            Entry::ArmorDurability => t.armor_durability,
            Entry::OwnNametag => t.own_nametag,
            Entry::LowFire => t.low_fire,
            Entry::OldAnimations => t.old_animations,
            Entry::TntTimer => t.tnt_timer,
            Entry::LyricsNext => settings.lyrics.next_line,
            Entry::LyricsKaraoke => settings.lyrics.karaoke,
            Entry::SongNote => settings.lyrics.toast,
            Entry::LyricsRomanize => settings.lyrics.romanize,
            Entry::LyricsLobbies => settings.lyrics.lobbies_only,
            Entry::MaxFps => settings.video.max_fps,
            Entry::ChatTimestamps => settings.chat.timestamps,
            Entry::CompactChat => settings.chat.compact,
            Entry::TimeChanger
            | Entry::HitColor
            | Entry::GlintColor
            | Entry::ParticleMultiplier
            | Entry::Mode(_)
            | Entry::HudTheme
            | Entry::BridgeTrainer
            | Entry::BridgePace
            | Entry::Lyrics
            | Entry::LyricsExtra(_)
            | Entry::LyricsSize
            | Entry::LyricsColor
            | Entry::LyricsOpacity
            | Entry::LyricsMotion
            | Entry::LyricsFights
            | Entry::LyricsSync
            | Entry::Crosshair
            | Entry::BlockOutline
            | Entry::FpsLimit
            | Entry::Particles
            | Entry::Brightness
            | Entry::Mipmaps
            | Entry::Clouds
            | Entry::Cosmetics
            | Entry::Mod(_)
            | Entry::ModGroup(_)
            | Entry::Cosmetic(_) => {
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
        if let Entry::Mode(mode) = self {
            return if settings.mode_active(mode) {
                "Active".to_owned()
            } else {
                "Use its HUD".to_owned()
            };
        }
        if self == Entry::HitColor {
            let colors = crate::settings::HIT_COLORS;
            return colors[usize::from(settings.toggles.hit_color) % colors.len()]
                .0
                .to_owned();
        }
        if self == Entry::ParticleMultiplier {
            let times = crate::settings::PARTICLE_MULTIPLIERS;
            return format!(
                "{}x hit particles",
                times[usize::from(settings.toggles.particle_multiplier) % times.len()]
            );
        }
        if self == Entry::GlintColor {
            let colors = crate::settings::GLINT_COLORS;
            return colors[usize::from(settings.toggles.glint_color) % colors.len()]
                .0
                .to_owned();
        }
        if self == Entry::Cosmetics {
            let worn = settings
                .cosmetics
                .values
                .iter()
                .filter(|&&v| v != 0)
                .count();
            return match worn {
                0 => "Nothing on".to_owned(),
                1 => "1 on".to_owned(),
                n => format!("{n} on"),
            };
        }
        if let Entry::Mod(i) = self {
            return settings.mods.label(usize::from(i)).to_owned();
        }
        if let Entry::ModGroup(g) = self {
            let on = crate::mods::in_group(g)
                .filter(|&i| settings.mods.values[usize::from(i)] != 0)
                .count();
            return format!("{on} on");
        }
        if let Entry::Cosmetic(i) = self {
            let names = crate::cosmetics::choices(usize::from(i));
            let v = if i == 4 {
                settings.cosmetics.frame()
            } else {
                settings.cosmetics.values[usize::from(i)]
            };
            let v = usize::from(v);
            return names.get(v).copied().unwrap_or("None").to_owned();
        }
        let l = settings.lyrics;
        let pick = |names: &[&str], i: u8| names[usize::from(i) % names.len()].to_owned();
        match self {
            Entry::Lyrics => return pick(&crate::lyrics::STYLES, l.style),
            Entry::LyricsExtra(i) => {
                return pick(
                    crate::lyrics::EXTRA_OPTIONS[usize::from(i)].2,
                    l.extras[usize::from(i)],
                );
            }
            Entry::LyricsSize => return pick(&crate::lyrics::SIZES.map(|s| s.0), l.size),
            Entry::LyricsColor => return pick(&crate::lyrics::COLORS.map(|c| c.0), l.color),
            Entry::LyricsOpacity => return pick(&crate::lyrics::OPACITIES.map(|o| o.0), l.opacity),
            Entry::LyricsMotion => return pick(&crate::lyrics::MOTIONS, l.motion),
            Entry::LyricsFights => return pick(&crate::lyrics::COMBAT, l.combat),
            Entry::LyricsSync => return l.offset_label(),
            _ => {}
        }
        if self == Entry::BridgeTrainer {
            let modes = crate::bridge::MODES;
            return modes[usize::from(settings.toggles.bridge_trainer) % modes.len()].to_owned();
        }
        if self == Entry::BridgePace {
            let targets = crate::bridge::TARGETS;
            return targets[usize::from(settings.toggles.bridge_target) % targets.len()]
                .0
                .to_owned();
        }
        if self == Entry::HudTheme {
            let themes = crate::settings::HUD_THEMES;
            return themes[usize::from(settings.toggles.hud_theme) % themes.len()].to_owned();
        }
        if self == Entry::TimeChanger {
            let times = crate::settings::TIMES;
            return times[usize::from(settings.toggles.time_changer) % times.len()]
                .0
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
            Entry::SprintReview => t.sprint_review = !t.sprint_review,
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
            Entry::ClearWeather => t.clear_weather = !t.clear_weather,
            Entry::NoHurtCam => t.no_hurt_cam = !t.no_hurt_cam,
            Entry::NickHider => t.nick_hider = !t.nick_hider,
            Entry::ArmorDurability => t.armor_durability = !t.armor_durability,
            Entry::OwnNametag => t.own_nametag = !t.own_nametag,
            Entry::LowFire => t.low_fire = !t.low_fire,
            Entry::OldAnimations => t.old_animations = !t.old_animations,
            Entry::TntTimer => t.tnt_timer = !t.tnt_timer,
            Entry::MaxFps => settings.video.max_fps = !settings.video.max_fps,
            Entry::ParticleMultiplier => {
                t.particle_multiplier =
                    (t.particle_multiplier + 1) % crate::settings::PARTICLE_MULTIPLIERS.len() as u8;
            }
            Entry::HitColor => {
                t.hit_color = (t.hit_color + 1) % crate::settings::HIT_COLORS.len() as u8;
            }
            Entry::GlintColor => {
                t.glint_color = (t.glint_color + 1) % crate::settings::GLINT_COLORS.len() as u8;
            }
            Entry::Mode(mode) => settings.apply_mode(mode),
            Entry::ChatTimestamps => settings.chat.timestamps = !settings.chat.timestamps,
            Entry::CompactChat => settings.chat.compact = !settings.chat.compact,
            Entry::TimeChanger => {
                t.time_changer = (t.time_changer + 1) % crate::settings::TIMES.len() as u8;
            }
            Entry::HudTheme => {
                t.hud_theme = (t.hud_theme + 1) % crate::settings::HUD_THEMES.len() as u8;
            }
            Entry::Cosmetic(i) => settings.cosmetics.cycle(usize::from(i)),
            Entry::Mod(i) => settings.mods.cycle(usize::from(i)),
            Entry::Cosmetics | Entry::ModGroup(_) => {}
            Entry::Lyrics
            | Entry::LyricsExtra(_)
            | Entry::LyricsSize
            | Entry::LyricsColor
            | Entry::LyricsOpacity
            | Entry::LyricsMotion
            | Entry::LyricsFights
            | Entry::LyricsSync
            | Entry::LyricsNext
            | Entry::LyricsKaraoke
            | Entry::SongNote
            | Entry::LyricsRomanize
            | Entry::LyricsLobbies => crate::lyrics::cycle(&mut settings.lyrics, self.id()),
            Entry::BridgeTrainer => {
                t.bridge_trainer = (t.bridge_trainer + 1) % crate::bridge::MODES.len() as u8;
            }
            Entry::BridgePace => {
                t.bridge_target = (t.bridge_target + 1) % crate::bridge::TARGETS.len() as u8;
            }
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
#[cfg(test)]
fn shown(category: Category, query: &str, settings: &Settings) -> Vec<Entry> {
    shown_with(category, query, settings, false)
}

/// `shown`, with the Lyrics row's settings while it is `expanded`. A search
/// matches titles, notes and group names, and always shows lyric settings.
fn shown_with(category: Category, query: &str, settings: &Settings, expanded: bool) -> Vec<Entry> {
    let query = query.trim().to_lowercase();
    let mut list: Vec<_> = entries()
        .into_iter()
        .filter(|e| match category {
            Category::All => true,
            Category::Favorites => settings.is_favorite(e.id()),
            Category::Gameplay => !matches!(e.category(), Category::Hud | Category::Modes),
            _ => e.category() == category,
        })
        .filter(|e| {
            query.is_empty()
                || e.title().to_lowercase().contains(&query)
                || e.note().to_lowercase().contains(&query)
                || e.category().title().to_lowercase().contains(&query)
        })
        .filter(|e| expanded || !query.is_empty() || !e.lyric_child())
        .collect();
    list.sort_by_key(|e| {
        settings
            .favorite_mods
            .iter()
            .position(|id| id == e.id())
            .unwrap_or(usize::MAX)
    });
    // All groups by category, favorites first within each.
    if category == Category::All && query.is_empty() {
        let order = |c: Category| Category::ALL.iter().position(|&x| x == c).unwrap_or(9);
        list.sort_by_key(|e| order(e.category()));
    }
    list
}

/// Shared drawing and hit-test bounds in GUI pixels.
#[derive(Debug, PartialEq)]
pub struct Geometry {
    pub sheet: [f32; 4],
    /// The icon column's grass block: back to every mod.
    pub home: [f32; 4],
    pub search: [f32; 4],
    pub presets: [(MenuPreset, [f32; 4]); 2],
    /// The category tabs.
    pub rail: Vec<(Category, [f32; 4])>,
    /// The purple rule under the tabs.
    pub rule: f32,
    pub content: [f32; 4],
    pub cards: Vec<(Entry, [f32; 4])>,
    /// Group titles in All, each across the list.
    pub headers: Vec<(Category, [f32; 4])>,
    pub rows: usize,
    pub visible: usize,
    pub edit: [f32; 4],
    pub packs: [f32; 4],
    /// The icon column's mode badge: the Modes page.
    pub modes: [f32; 4],
    pub done: [f32; 4],
}

const NAV_W: f32 = 30.0;
const HEADER: f32 = 42.0;
const FOOTER: f32 = 28.0;
const PAD: f32 = 8.0;
const GAP: f32 = 6.0;
const TAB_H: f32 = 20.0;
const TAB_GAP: f32 = 3.0;

/// Tab widths for narrow screens, with the short labels.
fn tab_width_short(category: Category) -> f32 {
    match category {
        Category::Favorites => 20.0,
        Category::Performance => 30.0,
        Category::All => 22.0,
        Category::Combat => 38.0,
        Category::Hud => 26.0,
        Category::Visual => 34.0,
        Category::Music => 32.0,
        Category::Modes | Category::Gameplay => 36.0,
    }
}

/// Tab widths for their titles at `BODY` with room to breathe.
fn tab_width(category: Category) -> f32 {
    match category {
        Category::All => 24.0,
        Category::Favorites => 50.0,
        Category::Combat => 44.0,
        Category::Hud => 28.0,
        Category::Visual => 38.0,
        Category::Music => 36.0,
        Category::Performance => 64.0,
        Category::Modes | Category::Gameplay => 40.0,
    }
}

#[cfg(test)]
pub fn geometry(
    layout: Layout,
    category: Category,
    query: &str,
    scroll: usize,
    settings: &Settings,
) -> Geometry {
    geometry_with(layout, category, query, scroll, settings, false)
}

/// Rows: Bob shows each mod's note under its title, Competitive packs a
/// single line.
const ROW_BOB: f32 = 24.0;
const ROW_COMPACT: f32 = 20.0;
const HEADER_ROW: f32 = 11.0;
/// Fixed widths of the row controls: a switch, or a value pill.
const SWITCH_W: f32 = 28.0;
const VALUE_W: f32 = 74.0;

pub fn geometry_with(
    layout: Layout,
    category: Category,
    query: &str,
    scroll: usize,
    settings: &Settings,
    expanded: bool,
) -> Geometry {
    let bob = settings.menu_preset == MenuPreset::Bob;
    let width = (layout.width - 16.0).clamp(0.0, 640.0);
    let height = (layout.height - 16.0).clamp(0.0, 380.0);
    let x0 = ((layout.width - width) / 2.0).floor();
    let y0 = ((layout.height - height) / 2.0).floor();
    let (x1, y1) = (x0 + width, y0 + height);
    let left = x0 + NAV_W + 6.0;
    let right = x1 - PAD;
    let home = [x0 + 5.0, y0 + PAD, x0 + NAV_W - 5.0, y0 + PAD + 20.0];
    let packs = [x0 + 5.0, home[3] + 6.0, x0 + NAV_W - 5.0, home[3] + 26.0];
    let modes = [x0 + 5.0, packs[3] + 6.0, x0 + NAV_W - 5.0, packs[3] + 26.0];
    let tabs_y = y0 + HEADER + 2.0;
    let mut x = left;
    let full: f32 = Category::ALL.iter().map(|&c| tab_width(c) + TAB_GAP).sum();
    let narrow = full > right - left;
    let rail: Vec<_> = Category::ALL
        .iter()
        .map(|&c| {
            let w = if narrow {
                tab_width_short(c)
            } else {
                tab_width(c)
            };
            let r = [x, tabs_y, x + w, tabs_y + TAB_H];
            x = r[2] + TAB_GAP;
            (c, r)
        })
        .collect();
    // Beside the tabs when there is room, as the workshop draws it;
    // otherwise in the header, right of the title.
    let search = if right - x - 5.0 >= 80.0 {
        [x + 5.0, tabs_y, right, tabs_y + TAB_H]
    } else {
        [left + 120.0, y0 + PAD + 2.0, right, y0 + PAD + 22.0]
    };
    let rule = tabs_y + TAB_H + 5.0;
    let content = [left, rule + 6.0, right, y1 - FOOTER - 4.0];
    let cw = content[2] - content[0];
    let row_h = if bob { ROW_BOB } else { ROW_COMPACT };
    let step = row_h + GAP;
    let columns = if cw >= 2.0 * 150.0 + GAP { 2 } else { 1 };
    let card_w = ((cw - GAP * (columns - 1) as f32) / columns as f32).floor();
    let list = shown_with(category, query, settings, expanded);
    // Lay the list out in list space: a header before each group in All,
    // then two columns of rows.
    let grouped = category == Category::All && query.trim().is_empty();
    let mut placed = Vec::with_capacity(list.len());
    let mut titles = Vec::new();
    let (mut y, mut column, mut group) = (0.0f32, 0usize, None);
    for entry in list {
        if grouped && group != Some(entry.category()) {
            if column != 0 {
                (y, column) = (y + step, 0);
            }
            group = Some(entry.category());
            titles.push((entry.category(), y));
            y += HEADER_ROW + 2.0;
        }
        placed.push((entry, column, y));
        column += 1;
        if column == columns {
            (y, column) = (y + step, 0);
        }
    }
    let total = y + if column != 0 { step } else { 0.0 };
    let rows = (total / step).ceil() as usize;
    let room = content[3] - content[1];
    let visible = (((room + GAP) / step).floor() as usize).max(1);
    let scroll = scroll.min(rows.saturating_sub(visible));
    let offset = scroll as f32 * step;
    let within = |top: f32, height: f32| top >= offset - 0.5 && top + height - offset <= room + 0.5;
    let cards = placed
        .into_iter()
        .filter(|&(_, _, top)| within(top, row_h))
        .map(|(entry, column, top)| {
            let x = content[0] + column as f32 * (card_w + GAP);
            let y = content[1] + top - offset;
            (entry, [x, y, x + card_w, y + row_h])
        })
        .collect();
    let headers = titles
        .into_iter()
        .filter(|&(_, top)| within(top, HEADER_ROW))
        .map(|(c, top)| {
            let y = content[1] + top - offset;
            (c, [content[0], y, content[2], y + HEADER_ROW])
        })
        .collect();
    let by = y1 - FOOTER + 2.0;
    let presets = [
        (MenuPreset::Competitive, [left, by, left + 70.0, by + 20.0]),
        (MenuPreset::Bob, [left + 74.0, by, left + 114.0, by + 20.0]),
    ];
    let edit = [right - 92.0, by, right, by + 20.0];
    let done = [edit[0] - 52.0, by, edit[0] - 4.0, by + 20.0];
    Geometry {
        sheet: [x0, y0, x1, y1],
        home,
        search,
        presets,
        rail,
        rule,
        content,
        cards,
        headers,
        rows,
        visible,
        edit,
        packs,
        modes,
        done,
    }
}

/// Body, favorite and quick-action regions never overlap: the control on
/// the right (a switch, or a wider value pill), the star just left of it.
fn card_controls(r: [f32; 4], value: bool) -> ([f32; 4], [f32; 4], [f32; 4]) {
    let width = if value { VALUE_W } else { SWITCH_W };
    let action = [r[2] - width, r[1], r[2], r[3]];
    let favorite = [action[0] - 20.0, r[1], action[0], r[3]];
    ([r[0], r[1], favorite[0], r[3]], favorite, action)
}

/// The module's illustration: the poster kit's supplied art, never a
/// drawing of it. HUD Theme shows the chosen theme's own keycap.
fn module_art(entry: Entry, settings: &Settings) -> crate::art::Image {
    use crate::art::{Image, Module};
    Image::Module(match entry {
        Entry::Hud(HudKind::Keystrokes) => Module::Keystrokes,
        Entry::Hud(HudKind::Fps) => Module::Fps,
        Entry::Hud(HudKind::Cps) => Module::Cps,
        Entry::ToggleSprint | Entry::SprintReview => Module::Sprint,
        Entry::Hud(HudKind::Armor) => Module::Armor,
        Entry::Hud(HudKind::Potions) => Module::Effects,
        Entry::Hud(HudKind::Ping) => Module::Ping,
        Entry::Zoom => Module::Zoom,
        Entry::SmoothZoom => Module::SmoothZoom,
        Entry::Hud(HudKind::Coordinates) => Module::Coordinates,
        Entry::Fullbright => Module::Fullbright,
        Entry::Brightness => Module::Brightness,
        Entry::Particles => Module::Particles,
        Entry::Mipmaps => Module::Mipmaps,
        Entry::Clouds => Module::Clouds,
        Entry::ScoreboardNumbers => Module::ScoreboardNumbers,
        Entry::Crosshair => Module::Crosshair,
        Entry::BlockOutline => Module::BlockOutline,
        Entry::KeepChunks => Module::KeepChunks,
        Entry::MetalHud => Module::MetalHud,
        Entry::RawInput => Module::RawInput,
        Entry::DynamicFov => Module::DynamicFov,
        Entry::FpsLimit => Module::FrameLimit,
        Entry::Hud(HudKind::Clock) => Module::Clock,
        Entry::Hud(HudKind::Direction) => Module::DirectionHud,
        Entry::Hud(HudKind::Items) => Module::ItemCounter,
        Entry::Hud(HudKind::Resources) => Module::BedwarsResources,
        Entry::Hud(HudKind::Saturation) => Module::Saturation,
        Entry::Hud(HudKind::Held) => Module::HeldItemInfo,
        Entry::Hud(HudKind::Server) => Module::ServerAddress,
        Entry::Hud(HudKind::Pack) => Module::PackDisplay,
        Entry::Hud(HudKind::Memory) => Module::Memory,
        Entry::Hud(HudKind::Day) => Module::DayCounter,
        Entry::Hud(HudKind::Combo) => Module::ComboCounter,
        Entry::TimeChanger => Module::TimeChanger,
        Entry::ClearWeather => Module::WeatherChanger,
        Entry::ChatTimestamps => Module::ChatTimestamps,
        Entry::CompactChat => Module::CompactChat,
        Entry::NoHurtCam => Module::NoHurtCam,
        Entry::HitColor => Module::HitColor,
        Entry::NickHider => Module::NickHider,
        Entry::ParticleMultiplier => Module::ParticleMultiplier,
        Entry::ArmorDurability => Module::ArmorDurability,
        Entry::OwnNametag => Module::OwnNametag,
        Entry::LowFire => Module::LowFire,
        Entry::OldAnimations => Module::OldAnimations,
        Entry::TntTimer => Module::TntTimer,
        Entry::Lyrics
        | Entry::LyricsExtra(_)
        | Entry::LyricsSize
        | Entry::LyricsColor
        | Entry::LyricsOpacity
        | Entry::LyricsMotion
        | Entry::LyricsFights
        | Entry::LyricsSync
        | Entry::LyricsNext
        | Entry::LyricsKaraoke
        | Entry::SongNote
        | Entry::LyricsRomanize
        | Entry::LyricsLobbies
        | Entry::Hud(HudKind::Lyrics) => Module::ChatTimestamps,
        Entry::BridgeTrainer | Entry::BridgePace | Entry::Hud(HudKind::Bridge) => Module::BridgeHud,
        Entry::MaxFps => Module::FrameLimit,
        Entry::GlintColor => Module::GlintColor,
        Entry::Cosmetics | Entry::Cosmetic(_) => Module::OwnNametag,
        Entry::Hud(HudKind::Cooldowns) => Module::Effects,
        Entry::Hud(HudKind::Stopwatch) => Module::Clock,
        Entry::Hud(HudKind::Playtime) => Module::DayCounter,
        Entry::ModGroup(crate::mods::HYPIXEL) => Module::ScoreboardNumbers,
        Entry::ModGroup(crate::mods::WORLD) => Module::Particles,
        Entry::ModGroup(_) => Module::ChatTimestamps,
        Entry::Mod(i) => {
            return match Entry::Mod(i).mod_host() {
                Some(host) => module_art(host, settings),
                None => Image::Mark,
            };
        }
        Entry::Mode(mode) => return Image::Mode(mode.badge()),
        Entry::HudTheme => {
            return settings.toggles.theme().map_or(Image::Mark, |theme| {
                Image::Skin(theme, crate::art::Skin::Keycap)
            });
        }
    })
}

/// A card's icon, fitted into `rect`.
fn entry_icon(canvas: &mut Canvas<'_>, entry: Entry, settings: &Settings, rect: [f32; 4], e: f32) {
    canvas.art_fit(module_art(entry, settings), rect, e);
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
const EXPAND_SECONDS: f32 = 0.2;
const TAB_SECONDS: f32 = 0.22;
const PANEL_SECONDS: f32 = 0.16;

/// Ease-out with a little overshoot (`easeOutBack`): switches land with a
/// spring.
fn spring(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.2 * t * t * t + 1.2 * t * t
}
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
    /// The dragged card's size, for snapping.
    drag_size: (f32, f32),
    /// The other cards at grab time, so a drag can line up with them.
    others: Vec<[f32; 4]>,
    art_drag: Option<(f32, f32)>,
    /// Snap guides lit by the drag: a vertical and a horizontal line.
    guides: (Option<f32>, Option<f32>),
    /// The layout before Organize, for Undo.
    undo: Option<Vec<crate::settings::Hud>>,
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
    /// The Lyrics row is expanded; its settings ease in and out (0 to 1).
    lyrics_open: bool,
    lyrics_t: f32,
    /// The tab the highlight slides from, and the slide (0 to 1); the list
    /// fades in with it.
    tab_from: Category,
    tab_t: f32,
    /// Poster menu: the poster in front, where the shelf is drawn (it
    /// springs to `focus`) and its speed, and the sheet's slide-in.
    focus: usize,
    focus_f: f32,
    focus_v: f32,
    panel_t: f32,
    /// Seconds since the front poster changed (its flip-in and the page
    /// streak), since a mod was switched on (its ink stamp), and the poster
    /// under the mouse with how long it has been there (its sheen).
    flip_t: f32,
    stamp: Option<(Entry, f32)>,
    hovered: std::cell::Cell<Option<(usize, f32)>>,
    /// The profile list is open.
    profiles: bool,
    /// The poster sheet's tab for HUD mods.
    sheet_tab: poster::SheetTab,
    /// The cosmetics locker, open over the posters.
    pub locker: Option<crate::locker::Locker>,
    /// The locker was opened by its own key: closing it closes the menu.
    locker_only: bool,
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

    /// The locker's stage while it is open: where the player stands, GUI
    /// pixels to a block and its turn.
    pub fn locker_stage(&self, layout: Layout) -> Option<crate::locker::Stage> {
        self.locker
            .as_ref()
            .filter(|_| self.open)
            .map(|locker| locker.stage(layout))
    }

    /// The locker's drag turns its stage.
    pub fn locker_moved(&mut self, layout: Layout, mouse: (f32, f32)) {
        if let Some(locker) = &mut self.locker {
            locker.moved(layout, mouse);
        }
    }

    /// Captures: the locker open on `tab`.
    pub fn smoke_locker(&mut self, tab: usize) {
        self.locker = Some(crate::locker::Locker::new(tab));
    }

    /// The Cosmetics key: the locker alone, over the game.
    pub fn open_locker(&mut self) {
        self.toggle();
        if !self.open {
            self.toggle();
        }
        self.locker = Some(crate::locker::Locker::new(0));
        self.locker_only = true;
    }

    /// Whether the locker is open on its own (its key closes it).
    pub fn locker_only(&self) -> bool {
        self.locker_only && self.locker.is_some() && self.open
    }

    /// The locker closed: back to the posters, or out when it was opened
    /// alone.
    fn close_locker(&mut self) {
        self.locker = None;
        if std::mem::take(&mut self.locker_only) {
            self.close();
        }
    }

    /// Still drawn: open, editing, or animating closed.
    pub fn visible(&self) -> bool {
        self.active() || self.shown > 0.0
    }

    pub fn geometry(&self, layout: Layout, settings: &Settings) -> Geometry {
        let expanded = self.lyrics_open || self.lyrics_t > 0.0;
        geometry_with(
            layout,
            self.category,
            &self.query,
            self.scroll,
            settings,
            expanded,
        )
    }

    /// Advance the open/close and switch animations by `dt` seconds.
    pub fn step(&mut self, dt: f32, settings: &Settings) {
        // Once closed, settings are sampled on the next open. Do not allocate
        // the record/control list or step invisible switches during gameplay.
        if !self.open && !self.editing && self.shown == 0.0 {
            return;
        }
        let dt = dt.clamp(0.0, 0.1);
        let target = if self.open { 1.0 } else { 0.0 };
        let reduced = crate::ui_motion::reduced(settings);
        if self.shown != target {
            self.shown = if reduced {
                target
            } else {
                approach(self.shown, target, dt / OPEN_SECONDS)
            };
        }
        if reduced {
            self.lyrics_t = f32::from(u8::from(self.lyrics_open));
            self.tab_t = 1.0;
            self.panel_t = 1.0;
            self.flip_t = 10.0;
            self.focus_f = self.focus as f32;
            self.focus_v = 0.0;
        }
        let lyrics = if self.lyrics_open { 1.0 } else { 0.0 };
        self.lyrics_t = approach(self.lyrics_t, lyrics, dt / EXPAND_SECONDS);
        self.tab_t = approach(self.tab_t, 1.0, dt / TAB_SECONDS);
        self.panel_t = approach(self.panel_t, 1.0, dt / PANEL_SECONDS);
        self.flip_t = (self.flip_t + dt).min(10.0);
        if let Some((entry, age)) = self.stamp {
            self.stamp = (age < 1.0).then_some((entry, age + dt));
        }
        if let Some((index, t)) = self.hovered.get() {
            self.hovered.set(Some((index, (t + dt).min(10.0))));
        }
        if settings.menu_preset == MenuPreset::Bob && self.open {
            let count = poster::posters(self, settings).len();
            self.focus = self.focus.min(count.saturating_sub(1));
            // A spring toward the front poster, stepped finely so it stays
            // stable at any frame time (k 700, damping 50).
            let target = self.focus as f32;
            let mut left = dt;
            while left > 0.0 {
                let h = left.min(1.0 / 240.0);
                let accel = 700.0 * (target - self.focus_f) - 50.0 * self.focus_v;
                self.focus_v += accel * h;
                self.focus_f += self.focus_v * h;
                left -= h;
            }
            if (self.focus_f - target).abs() < 0.001 && self.focus_v.abs() < 0.01 {
                (self.focus_f, self.focus_v) = (target, 0.0);
            }
        }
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
        if let Some(locker) = &mut self.locker {
            locker.wheel(notches);
            return;
        }
        if settings.menu_preset == MenuPreset::Bob {
            poster::browse(self, settings, -i64::from(notches.signum()));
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
        if self.locker.is_some() {
            if key == KeyCode::Escape {
                self.close_locker();
            }
            return true;
        }
        if self.selected.is_some() {
            if key == KeyCode::Escape {
                self.selected = None;
            }
            return true;
        }
        // Along the poster shelf (`step` keeps it on the shelf).
        if matches!(key, KeyCode::ArrowLeft | KeyCode::ArrowRight) {
            let next = if key == KeyCode::ArrowLeft {
                self.focus.saturating_sub(1)
            } else {
                self.focus + 1
            };
            self.refocus(next);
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

    /// Bring poster `index` to the front: its flip-in, the sheet's unfold
    /// and the page streak start over.
    /// Captures: this poster in front, already there.
    pub fn smoke_focus(&mut self, index: usize) {
        if let Some(tab) = poster::SheetTab::capture_tab() {
            self.sheet_tab = tab;
        }
        self.focus = index;
        self.focus_f = index as f32;
    }

    /// Captures: focus the poster with this id.
    pub fn smoke_focus_id(&mut self, id: &str, settings: &Settings) {
        if let Some(index) = poster::posters(self, settings)
            .iter()
            .position(|e| e.id() == id)
        {
            self.smoke_focus(index);
        }
    }

    fn refocus(&mut self, index: usize) {
        if index != self.focus {
            self.focus = index;
            self.panel_t = 0.0;
            self.flip_t = 0.0;
        }
    }

    pub fn toggle(&mut self) {
        crate::ui_motion::refresh();
        self.profiles = false;
        self.locker = None;
        self.locker_only = false;
        if self.editing {
            self.editing = false;
            self.open = true;
        } else {
            self.open = !self.open;
        }
        if self.open {
            // One entrance: the whole catalogue settles together. Browsing can
            // still flip individual sleeves after the initial reveal.
            self.panel_t = 1.0;
            self.flip_t = 10.0;
            self.tab_t = 1.0;
        }
        self.drag = None;
        self.art_drag = None;
    }

    pub fn close(&mut self) {
        self.locker = None;
        self.locker_only = false;
        self.open = false;
        self.editing = false;
        self.drag = None;
        self.art_drag = None;
        self.query.clear();
        self.scroll = 0;
        self.selected = None;
    }

    pub fn click(&mut self, layout: Layout, mouse: (f32, f32), settings: &mut Settings) -> Click {
        if !self.open {
            return Click::Nothing;
        }
        if let Some(locker) = &mut self.locker {
            return match locker.click(layout, mouse, settings) {
                crate::locker::Click::Changed => Click::Changed,
                crate::locker::Click::Moved => Click::Back,
                crate::locker::Click::Closed => {
                    self.close_locker();
                    if self.open { Click::Back } else { Click::Close }
                }
                crate::locker::Click::Nothing => Click::Nothing,
            };
        }
        if settings.menu_preset == MenuPreset::Bob {
            return poster::click(self, layout, mouse, settings);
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
                let value = entry.enabled(settings).is_none();
                let (body, favorite, action) = card_controls(*rect, value);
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
                    // The Lyrics row opens its settings in place.
                    if *entry == Entry::Lyrics {
                        self.lyrics_open = !self.lyrics_open;
                        return Click::Back;
                    }
                    self.selected = Some(*entry);
                    return Click::OpenSettings;
                }
            }
        }
        if let Some((category, _)) = g.rail.iter().find(|(_, r)| inside(*r, mouse)) {
            if self.category != *category {
                (self.tab_from, self.tab_t) = (self.category, 0.0);
            }
            self.category = *category;
            self.selected = None;
            self.scroll = 0;
            return Click::Back;
        }
        if inside(g.modes, mouse) {
            self.category = Category::Modes;
            self.selected = None;
            self.query.clear();
            self.scroll = 0;
            return Click::Back;
        }
        if inside(g.home, mouse) {
            self.category = Category::All;
            self.selected = None;
            self.query.clear();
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

    pub fn press_art(&mut self, layout: Layout, mouse: (f32, f32), settings: &Settings) -> bool {
        if self.editing && settings.lyrics.extras[3] == 5 {
            let r = crate::lyrics::detached_bounds(settings.lyrics, layout);
            if inside(r, mouse) {
                self.art_drag = Some((mouse.0 - r[0], mouse.1 - r[1]));
                self.drag = None;
                return true;
            }
        }
        false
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
            .map(|&(kind, r)| {
                self.drag_size = (r[2] - r[0], r[3] - r[1]);
                (kind, (mouse.0 - r[0], mouse.1 - r[1]))
            });
        let held = self.drag.map(|(kind, _)| kind);
        self.others = cards
            .iter()
            .filter(|(kind, _)| Some(*kind) != held)
            .map(|&(_, r)| r)
            .collect();
    }

    /// Place the compact chrome in free space using the same live bounds for
    /// drawing and hit testing. A dragged card gets priority over every band.
    fn editor_chrome(
        layout: Layout,
        cards: &[(HudKind, [f32; 4])],
        dragged: Option<HudKind>,
    ) -> [[f32; 4]; 3] {
        let width = (layout.width - 16.0).min(340.0);
        let height = 22.0;
        let bottom = (layout.height - 86.0).max(8.0);
        let mut best = ([8.0, 4.0, 8.0 + width, 26.0], f32::INFINITY);
        // Prefer the edges; only enter the interior if both bands are occupied.
        let ys = std::iter::once(4.0)
            .chain(std::iter::once(bottom))
            .chain((1..((bottom / 30.0) as usize)).map(|i| 8.0 + i as f32 * 30.0));
        for (row, y) in ys.enumerate() {
            for x in [
                (layout.width - width) / 2.0,
                8.0,
                layout.width - width - 8.0,
            ] {
                let r = [x, y, x + width, y + height];
                let overlap: f32 = cards
                    .iter()
                    .map(|(kind, c)| {
                        let area = (r[2].min(c[2] + 4.0) - r[0].max(c[0] - 4.0)).max(0.0)
                            * (r[3].min(c[3] + 4.0) - r[1].max(c[1] - 4.0)).max(0.0);
                        area * if Some(*kind) == dragged { 100.0 } else { 1.0 }
                    })
                    .sum();
                let score = overlap * 1000.0 + row as f32;
                if score < best.1 {
                    best = (r, score);
                }
            }
            if best.1 == 0.0 {
                break;
            }
        }
        if best.1 >= 1000.0 {
            // A packed Auto-scale layout may have a narrow column but no free
            // full-width band. Keep the same materials and hit targets stacked.
            let max_y = (layout.height - 59.0 - 84.0 - 4.0).max(4.0) as usize;
            let max_x = (layout.width - 60.0).max(4.0) as usize;
            for y in (4..=max_y).step_by(4) {
                for x in (4..=max_x).step_by(4) {
                    let (x, y) = (x as f32, y as f32);
                    let r = [x, y, x + 56.0, y + 84.0];
                    if cards.iter().all(|(_, c)| {
                        r[2] <= c[0] - 4.0
                            || r[0] >= c[2] + 4.0
                            || r[3] <= c[1] - 4.0
                            || r[1] >= c[3] + 4.0
                    }) {
                        return [
                            [x, y, x + 56.0, y + 36.0],
                            [x, y + 40.0, x + 56.0, y + 60.0],
                            [x, y + 64.0, x + 56.0, y + 84.0],
                        ];
                    }
                }
            }
        }
        let [x, y, right, bottom] = best.0;
        [
            [x, y, right - 116.0, bottom],
            [right - 110.0, y, right - 54.0, bottom],
            [right - 50.0, y, right, bottom],
        ]
    }

    /// Editor: Organize or Undo under the mouse; true when the layout
    /// changed (save now).
    pub fn editor_click(
        &mut self,
        layout: Layout,
        mouse: (f32, f32),
        settings: &mut Settings,
        cards: &[(HudKind, [f32; 4])],
    ) -> bool {
        let [_, organize, undo] = Self::editor_chrome(layout, cards, self.dragging());
        if inside(organize, mouse) {
            self.undo = Some(settings.hud.to_vec());
            crate::hud_mods::organize(settings, cards, (layout.width, layout.height));
            return true;
        }
        if inside(undo, mouse)
            && let Some(saved) = self.undo.take()
        {
            for (hud, old) in settings.hud.iter_mut().zip(saved) {
                *hud = old;
            }
            return true;
        }
        false
    }

    /// Editor: move the dragged card; true when settings changed.
    pub fn moved(&mut self, layout: Layout, mouse: (f32, f32), settings: &mut Settings) -> bool {
        if let Some((dx, dy)) = self.art_drag.filter(|_| self.editing) {
            settings.lyrics.art_anchor = [
                ((mouse.0 - dx) / layout.width.max(1.0)).clamp(0.0, 1.0),
                ((mouse.1 - dy) / layout.height.max(1.0)).clamp(0.0, 1.0),
            ];
            return true;
        }
        let Some((kind, (dx, dy))) = self.drag.filter(|_| self.editing) else {
            return false;
        };
        let (w, h) = (layout.width.max(1.0), layout.height.max(1.0));
        let (cw, ch) = self.drag_size;
        let (x, vertical) = snap_axis(mouse.0 - dx, cw, w, &self.others, 0);
        let (y, horizontal) = snap_axis(mouse.1 - dy, ch, h, &self.others, 1);
        self.guides = (vertical, horizontal);
        let hud = settings.hud_mut(kind);
        hud.x = (x / w).clamp(0.0, 1.0);
        hud.y = (y / h).clamp(0.0, 1.0);
        true
    }

    /// Editor: drop the card; true when a drag ended (save now).
    pub fn release(&mut self) -> bool {
        if let Some(locker) = &mut self.locker {
            locker.release();
        }
        self.guides = (None, None);
        let art = self.art_drag.take().is_some();
        self.drag.take().is_some() || art
    }

    pub fn draw(
        &self,
        canvas: &mut Canvas<'_>,
        settings: &Settings,
        mouse: (f32, f32),
        cards: &[(HudKind, [f32; 4])],
    ) {
        if self.editing {
            if settings.lyrics.extras[3] == 5
                && (settings.lyrics.style != 0 || settings.lyrics.extras[10] != 0)
            {
                let r = crate::lyrics::detached_bounds(settings.lyrics, canvas.layout);
                canvas.art(
                    crate::art::Image::Poster(8, [0, 0, 100, 100]),
                    [r[0] - 2.0, r[1] - 2.0, r[2] + 2.0, r[3] + 2.0],
                    0.8,
                );
                canvas.system_text(
                    "Album art",
                    r[0],
                    (r[1] - 10.0).max(0.0),
                    8.0,
                    Weight::Mono,
                    0xFFE8_DAB9,
                );
            }

            let w = canvas.layout.width;
            let h = canvas.layout.height;
            // Centre guides while a drag snaps to them.
            if let Some(x) = self.guides.0.filter(|_| self.drag.is_some()) {
                canvas.rect(x - 0.5, 0.0, x + 0.5, h, style::ACCENT);
            }
            if let Some(y) = self.guides.1.filter(|_| self.drag.is_some()) {
                canvas.rect(0.0, y - 0.5, w, y + 0.5, style::ACCENT);
            }
            let [hint, organize, undo] = Self::editor_chrome(canvas.layout, cards, self.dragging());
            for (rect, text, live) in [
                (organize, "Organize", true),
                (undo, "Undo", self.undo.is_some()),
            ] {
                art::button(canvas, rect, art::PAPER, live && inside(rect, mouse), 1.0);
                let ink = if live {
                    art::INK
                } else {
                    style::fade(art::INK, 0.68)
                };
                centered_text(canvas, text, rect, BODY, ink);
            }
            canvas.art_slice(
                crate::art::Slice::of(crate::art::Theme::Paper, crate::art::Skin::Plate),
                hint,
                0.25,
                1.0,
            );
            let vertical = hint[3] - hint[1] > 30.0;
            let labels: &[&str] = if vertical {
                &["Drag: move", "Scroll: size", "Right Shift", "to finish"]
            } else {
                &["Drag to move · Scroll to resize", "Right Shift to finish"]
            };
            let line = if vertical { 8.0 } else { 9.0 };
            for (i, label) in labels.iter().enumerate() {
                fit_text(
                    canvas,
                    label,
                    [
                        hint[0] + 8.0,
                        hint[1] + 2.0 + i as f32 * line,
                        hint[2] - 8.0,
                        hint[1] + 10.0 + i as f32 * line,
                    ],
                    BODY,
                    Weight::Semibold,
                    art::INK,
                );
            }
            return;
        }
        if self.shown <= 0.0 {
            return;
        }
        if let Some(locker) = self.locker.as_ref().filter(|_| self.open) {
            locker.draw(canvas, settings, mouse);
            return;
        }
        if settings.menu_preset == MenuPreset::Bob {
            poster::draw(self, canvas, settings, mouse);
            return;
        }
        let e = ease(self.shown);
        let c = |color: u32| fade(color, e);
        let g = self.geometry(canvas.layout, settings);
        let [x0, y0, x1, y1] = g.sheet;
        let hover = |r| self.open && inside(r, mouse);
        let (layout_w, layout_h) = (canvas.layout.width, canvas.layout.height);
        // The world stays in view, dimmed behind the workbench.
        canvas.rect(0.0, 0.0, layout_w, layout_h, fade(0x7810_0C08, e));
        // The sheet grows into place about its centre as it fades in.
        let grow = 0.95 + 0.05 * e;
        canvas.scale = grow;
        canvas.shift = [
            (x0 + x1) / 2.0 * (1.0 - grow),
            (y0 + y1) / 2.0 * (1.0 - grow),
        ];
        art::panel(canvas, g.sheet, art::PAPER, false, e);
        art::grass(canvas, [x0 + 2.0, y0 - 6.0, x0 + 28.0, y0 + 4.0], e);
        art::grass(canvas, [x1 - 30.0, y1 - 8.0, x1 - 4.0, y1 + 2.0], e);
        // The icon column: the grass block is home, the layers are packs.
        art::button(canvas, g.home, art::LIME, hover(g.home), e);
        canvas.art_fit(
            crate::art::Image::Launcher(crate::art::Launcher::Mods),
            inset_all(g.home, 2.0),
            e,
        );
        art::button(canvas, g.packs, art::PAPER, hover(g.packs), e);
        canvas.art_fit(
            crate::art::Image::Launcher(crate::art::Launcher::ResourcePacks),
            inset_all(g.packs, 3.0),
            e,
        );
        let on_modes = self.category == Category::Modes;
        let fill = if on_modes { art::LIME } else { art::PAPER };
        art::button(canvas, g.modes, fill, hover(g.modes), e);
        canvas.art_fit(
            crate::art::Image::Mode(crate::art::Mode::All),
            inset_all(g.modes, 2.0),
            e,
        );
        let left = g.content[0];
        let right = g.content[2];
        let title = "Build your setup.";
        let title_size = 15.0;
        canvas.system_text(
            title,
            left,
            y0 + PAD + 1.0,
            title_size,
            Weight::Semibold,
            c(art::INK),
        );
        let title_end = left + canvas.system_width(title, title_size, Weight::Semibold);
        canvas.rect(
            left,
            y0 + PAD + 21.0,
            left + 34.0,
            y0 + PAD + 24.0,
            c(art::LIME),
        );
        let header_search = g.rail.first().is_some_and(|(_, r)| g.search[1] < r[1]);
        let art_right = if header_search {
            g.search[0] - 6.0
        } else {
            right
        };
        if art_right - title_end >= 76.0 {
            let w = (art_right - title_end - 10.0).min(104.0);
            art::header_props(
                canvas,
                [art_right - w, y0 + 4.0, art_right, y0 + HEADER - 2.0],
                e,
            );
        }
        // Tabs, and the lime highlight sliding from the last one.
        for (_, rect) in &g.rail {
            art::button(canvas, *rect, art::PAPER, hover(*rect), e);
        }
        let tab = |c: Category| g.rail.iter().find(|(x, _)| *x == c).map(|(_, r)| *r);
        if self.selected.is_none()
            && let Some(to) = tab(self.category)
        {
            let from = tab(self.tab_from).unwrap_or(to);
            let t = ease(self.tab_t);
            let r: [f32; 4] = std::array::from_fn(|i| (from[i] + (to[i] - from[i]) * t).round());
            art::button(canvas, r, art::LIME, false, e);
        }
        for (category, rect) in &g.rail {
            let short = rect[2] - rect[0] < tab_width(*category);
            let label = if short {
                category.short()
            } else {
                category.title()
            };
            centered_text(canvas, label, *rect, BODY, c(art::INK));
        }
        art::panel(canvas, g.search, art::LIGHT, !self.query.is_empty(), e);
        let typed = !self.query.is_empty() && self.selected.is_none();
        let search = if self.selected.is_some() {
            "Mod settings".to_owned()
        } else if typed {
            format!("{}|", self.query)
        } else {
            "Search mods…".to_owned()
        };
        magnifier(
            canvas,
            g.search[0] + 6.0,
            (g.search[1] + g.search[3]) / 2.0 - 4.0,
            e,
        );
        fit_text(
            canvas,
            &search,
            [
                g.search[0] + 18.0,
                g.search[1],
                g.search[2] - 6.0,
                g.search[3],
            ],
            BODY,
            Weight::Regular,
            c(if typed { art::INK } else { art::MUTED }),
        );
        // The purple rule with its ornament.
        canvas.rect(left, g.rule, right, g.rule + 1.0, c(art::PURPLE));
        let mid = ((left + right) / 2.0).floor();
        canvas.rect(
            mid - 7.0,
            g.rule - 3.0,
            mid + 8.0,
            g.rule + 4.0,
            c(art::PAPER),
        );
        art::ornament(canvas, mid - 3.0, g.rule - 3.0, 7.0, e);
        if let Some(entry) = self.selected {
            self.draw_detail(canvas, settings, entry, &g, mouse, e);
        } else {
            self.draw_cards(canvas, settings, &g, mouse, e * ease(self.tab_t).max(0.15));
        }
        for (preset, rect) in g.presets {
            let chosen = settings.menu_preset == preset;
            art::button(
                canvas,
                rect,
                if chosen { art::LIME } else { art::PAPER },
                hover(rect),
                e,
            );
            let label = if preset == MenuPreset::Bob {
                "Bob"
            } else {
                "Competitive"
            };
            centered_text(canvas, label, rect, BODY, c(art::INK));
        }
        art::button(canvas, g.done, art::PAPER, hover(g.done), e);
        centered_text(canvas, "Done", g.done, BODY, c(art::INK));
        art::button(canvas, g.edit, art::LIME, hover(g.edit), e);
        centered_text(canvas, "Open HUD Editor", g.edit, BODY + 1.0, c(art::INK));
        canvas.scale = 1.0;
        canvas.shift = [0.0; 2];
    }

    fn draw_cards(
        &self,
        canvas: &mut Canvas<'_>,
        settings: &Settings,
        g: &Geometry,
        mouse: (f32, f32),
        e: f32,
    ) {
        let c = |color: u32| fade(color, e);
        let hover = |r| self.open && inside(r, mouse);
        // Group titles in All: the name, and a rule to the edge.
        for (category, r) in &g.headers {
            let w = canvas.system_width(category.title(), SMALL, Weight::Semibold);
            canvas.system_text(
                category.title(),
                r[0] + 2.0,
                r[1] + 1.0,
                SMALL,
                Weight::Semibold,
                c(art::PURPLE),
            );
            let mid = ((r[1] + r[3]) / 2.0).round();
            canvas.rect(r[0] + w + 7.0, mid, r[2], mid + 1.0, c(art::SHADE));
        }
        let expand = ease(self.lyrics_t);
        for (entry, rect) in &g.cards {
            let child = entry.lyric_child();
            // Lyric settings slide down and fade in under their row, indented.
            let (rect, e) = if child {
                let drop = (1.0 - expand) * -5.0;
                (
                    [rect[0] + 8.0, rect[1] + drop, rect[2], rect[3] + drop],
                    e * expand,
                )
            } else {
                (*rect, e)
            };
            let c = |color: u32| fade(color, e);
            let value = entry.enabled(settings).is_none();
            let (body, favorite, action) = card_controls(rect, value);
            let favored = settings.is_favorite(entry.id());
            // Hovered rows lift a pixel and lighten.
            let lift = if hover(body) { 1.0 } else { 0.0 };
            let row = [rect[0], rect[1] - lift, rect[2], rect[3] - lift];
            art::panel(
                canvas,
                row,
                if lift > 0.0 { art::LIGHT } else { art::PAPER },
                favored,
                e,
            );
            if child {
                canvas.rect(
                    rect[0] - 5.0,
                    rect[1] + 3.0,
                    rect[0] - 3.0,
                    rect[3] - 3.0,
                    c(art::PURPLE),
                );
            }
            let tall = rect[3] - rect[1] >= ROW_BOB;
            let icon = if tall { 16.0 } else { 12.0 };
            let cy = ((row[1] + row[3]) / 2.0).floor();
            entry_icon(
                canvas,
                *entry,
                settings,
                [
                    row[0] + 4.0,
                    cy - icon / 2.0,
                    row[0] + 4.0 + icon,
                    cy + icon / 2.0,
                ],
                e,
            );
            let tx = row[0] + icon + 9.0;
            let title = if *entry == Entry::Lyrics {
                format!(
                    "{} {}",
                    entry.title(),
                    if self.lyrics_open { "▾" } else { "▸" }
                )
            } else {
                entry.localized_title(canvas.res).to_owned()
            };
            // A note that only repeats the group name says nothing here.
            let note = entry.localized_note(canvas.res);
            if tall && note != entry.category().title() {
                fit_text(
                    canvas,
                    &title,
                    [tx, row[1] + 3.0, body[2] - 2.0, row[1] + 12.0],
                    BODY,
                    Weight::Semibold,
                    c(art::INK),
                );
                fit_text(
                    canvas,
                    note,
                    [tx, row[1] + 13.0, body[2] - 2.0, row[3] - 2.0],
                    SMALL,
                    Weight::Regular,
                    c(art::MUTED),
                );
            } else {
                fit_text(
                    canvas,
                    &title,
                    [tx, row[1], body[2] - 2.0, row[3]],
                    BODY,
                    Weight::Semibold,
                    c(art::INK),
                );
            }
            if favored || hover(favorite) {
                let (sx, sy) = centre_of(favorite);
                art::star(
                    canvas,
                    [sx - 4.0, sy - 4.0 - lift, sx + 4.0, sy + 4.0 - lift],
                    favored,
                    e,
                );
            }
            let (ax, ay) = centre_of(action);
            let ay = ay - lift;
            if let Some(on) = entry.enabled(settings) {
                let index = entries().iter().position(|x| x == entry).unwrap_or(0);
                let knob = self
                    .knobs
                    .get(index)
                    .copied()
                    .filter(|k| !k.is_nan())
                    .unwrap_or(f32::from(u8::from(on)));
                // Springs toward where it is going.
                let t = if on {
                    spring(knob)
                } else {
                    1.0 - spring(1.0 - knob)
                };
                art::pill(canvas, ax - 10.0, ay - 5.0, t, e);
            } else {
                // The value, inline, in a fixed-width pill; a click steps it.
                let pill = [action[0] + 2.0, ay - 7.0, action[2] - 3.0, ay + 7.0];
                art::button(
                    canvas,
                    pill,
                    if hover(action) {
                        art::LIGHT
                    } else {
                        art::PAPER
                    },
                    hover(action),
                    e,
                );
                fit_text(
                    canvas,
                    &entry.value(settings),
                    [pill[0] + 5.0, pill[1], pill[2] - 10.0, pill[3]],
                    SMALL,
                    Weight::Semibold,
                    c(art::INK),
                );
                fit_text(
                    canvas,
                    "›",
                    [pill[2] - 8.0, pill[1], pill[2] - 2.0, pill[3]],
                    BODY,
                    Weight::Semibold,
                    c(art::MUTED),
                );
            }
        }
        if g.cards.is_empty() {
            fit_text(
                canvas,
                if self.category == Category::Favorites && self.query.is_empty() {
                    "Star a mod to pin it here"
                } else {
                    "No mods match that search"
                },
                [
                    g.content[0],
                    g.content[1],
                    g.content[2],
                    g.content[1] + 20.0,
                ],
                BODY,
                Weight::Regular,
                c(art::MUTED),
            );
        }
        if g.rows > g.visible {
            let [_, top, right, bottom] = g.content;
            let track = bottom - top;
            let thumb = (track * g.visible as f32 / g.rows as f32).max(8.0);
            let most = (g.rows - g.visible) as f32;
            let at = top + (track - thumb) * (self.scroll as f32).min(most) / most;
            canvas.rect(right + 2.0, top, right + 3.0, bottom, c(art::SHADE));
            canvas.rect(right + 1.0, at, right + 4.0, at + thumb, c(art::PURPLE));
        }
    }

    fn draw_detail(
        &self,
        canvas: &mut Canvas<'_>,
        settings: &Settings,
        entry: Entry,
        g: &Geometry,
        mouse: (f32, f32),
        e: f32,
    ) {
        let c = |color: u32| fade(color, e);
        let hover = |r| self.open && inside(r, mouse);
        let d = Detail::new(g.content);
        let [x, y, right, _] = g.content;
        art::button(canvas, d.back, art::PAPER, hover(d.back), e);
        centered_text(canvas, "‹ Back", d.back, BODY, c(art::INK));
        let favored = settings.is_favorite(entry.id());
        art::button(
            canvas,
            d.favorite,
            if favored { art::LIGHT } else { art::PAPER },
            hover(d.favorite),
            e,
        );
        art::star(
            canvas,
            [
                d.favorite[0] + 5.0,
                d.favorite[1] + 5.5,
                d.favorite[0] + 14.0,
                d.favorite[1] + 14.5,
            ],
            favored,
            e,
        );
        fit_text(
            canvas,
            if favored { "Favorited" } else { "Favorite" },
            [
                d.favorite[0] + 18.0,
                d.favorite[1],
                d.favorite[2] - 4.0,
                d.favorite[3],
            ],
            BODY,
            Weight::Semibold,
            c(art::INK),
        );
        entry_icon(
            canvas,
            entry,
            settings,
            [x, y + 24.0, x + 30.0, y + 54.0],
            e,
        );
        let localized_title = entry.localized_title(canvas.res);
        let localized_note = entry.localized_note(canvas.res);
        fit_text(
            canvas,
            localized_title,
            [x + 36.0, y + 25.0, right, y + 38.0],
            TITLE + 1.0,
            Weight::Semibold,
            c(art::INK),
        );
        fit_text(
            canvas,
            localized_note,
            [x + 36.0, y + 41.0, right, y + 52.0],
            BODY,
            Weight::Regular,
            c(art::MUTED),
        );
        let (label, on) = match entry.enabled(settings) {
            Some(on) => (format!("Enabled: {}", if on { "ON" } else { "OFF" }), on),
            None => (format!("{}  ›", entry.value(settings)), false),
        };
        art::button(
            canvas,
            d.action,
            if on { art::LIME } else { art::PAPER },
            hover(d.action),
            e,
        );
        centered_text(canvas, &label, d.action, BODY + 1.0, c(art::INK));
        if let Entry::Hud(kind) = entry {
            let scale = settings.hud(kind).scale;
            fit_text(
                canvas,
                &format!("Scale: {:.0}%", scale * 100.0),
                [x, y + 88.0, d.minus[0] - 4.0, y + 110.0],
                BODY,
                Weight::Semibold,
                c(art::INK),
            );
            for (r, label, live) in [
                (d.minus, "−", scale > SCALE_RANGE.0),
                (d.plus, "+", scale < SCALE_RANGE.1),
            ] {
                art::button(canvas, r, art::PAPER, live && hover(r), e);
                centered_text(
                    canvas,
                    label,
                    r,
                    BODY + 2.0,
                    c(if live { art::INK } else { art::MUTED }),
                );
            }
        }
    }
}

fn inset(r: [f32; 4], pad: f32) -> [f32; 4] {
    [r[0] + pad, r[1], r[2] - pad, r[3]]
}

fn inset_all(r: [f32; 4], pad: f32) -> [f32; 4] {
    [r[0] + pad, r[1] + pad, r[2] - pad, r[3] - pad]
}

fn centre_of(r: [f32; 4]) -> (f32, f32) {
    ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0)
}

/// Text centred in `r`, shortened with an ellipsis when it does not fit.
fn centered_text(canvas: &mut Canvas<'_>, text: &str, r: [f32; 4], size: f32, color: u32) {
    let w = canvas.system_width(text, size, Weight::Semibold);
    let mut room = inset(r, 3.0);
    room[0] = room[0].max(((r[0] + r[2] - w) / 2.0).floor());
    fit_text(canvas, text, room, size, Weight::Semibold, color);
}

/// A small pixel magnifying glass, 9 by 9.
fn magnifier(canvas: &mut Canvas<'_>, x: f32, y: f32, e: f32) {
    let ink = fade(art::MUTED, e);
    for (dx, dy, w, h) in [
        (1.0, 0.0, 4.0, 1.0),
        (0.0, 1.0, 1.0, 4.0),
        (5.0, 1.0, 1.0, 4.0),
        (1.0, 5.0, 4.0, 1.0),
        (5.0, 5.0, 2.0, 2.0),
        (7.0, 7.0, 2.0, 2.0),
    ] {
        canvas.rect(x + dx, y + dy, x + dx + w, y + dy + h, ink);
    }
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

/// Snap one axis of a dragged card within 8 pixels: to the screen edges and
/// centre, and to the other cards' edges (aligned with them or sitting 4
/// pixels beside them). Returns the snapped start and the guide line to draw.
fn snap_axis(
    at: f32,
    size: f32,
    span: f32,
    others: &[[f32; 4]],
    axis: usize,
) -> (f32, Option<f32>) {
    let mut targets = vec![
        (0.0, None),
        ((span - size) / 2.0, Some(span / 2.0)),
        (span - size, None),
    ];
    for r in others {
        let (lo, hi) = (r[axis], r[axis + 2]);
        targets.extend([
            (lo, Some(lo)),
            (hi - size, Some(hi)),
            (hi + 4.0, Some(hi + 2.0)),
            (lo - size - 4.0, Some(lo - 2.0)),
        ]);
    }
    targets
        .into_iter()
        .map(|(to, guide)| ((at - to).abs(), to, guide))
        .filter(|(gap, _, _)| *gap <= 8.0)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or((at, None), |(_, to, guide)| (to, guide))
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::{KeyCode, ModifiersState};

    /// The classic list menu's settings (the poster menu has its own tests).
    #[test]
    fn dragged_cards_line_up_with_their_neighbours() {
        let others = [[100.0, 40.0, 180.0, 60.0]];
        // Near the neighbour's left edge: align and light that edge.
        assert_eq!(
            snap_axis(105.0, 50.0, 800.0, &others, 0),
            (100.0, Some(100.0))
        );
        // Just right of it: sit 4 px beside it.
        assert_eq!(
            snap_axis(187.0, 50.0, 800.0, &others, 0),
            (184.0, Some(182.0))
        );
        // Below it on the y axis.
        assert_eq!(snap_axis(62.0, 20.0, 600.0, &others, 1), (64.0, Some(62.0)));
        // Screen edges still win when they are nearest.
        assert_eq!(snap_axis(3.0, 50.0, 800.0, &others, 0), (0.0, None));
        // Far from everything: untouched.
        assert_eq!(snap_axis(300.0, 50.0, 800.0, &others, 0), (300.0, None));
    }

    #[test]
    fn editor_chrome_avoids_live_cards_and_clicks_follow_it() {
        let layout = Layout::new((960, 600), 1.0, 2);
        // The old bottom band crossed these inventory columns and the held card.
        let cards = [
            (HudKind::Items, [100.0, 180.0, 150.0, 270.0]),
            (HudKind::Resources, [190.0, 180.0, 250.0, 260.0]),
            (HudKind::Held, [300.0, 210.0, 410.0, 250.0]),
            (HudKind::Armor, [0.0, 0.0, 62.0, 78.0]),
            (HudKind::Coordinates, [430.0, 0.0, 480.0, 50.0]),
            (HudKind::Direction, [190.0, 30.0, 315.0, 52.0]),
        ];
        let chrome = Menu::editor_chrome(layout, &cards, None);
        for r in chrome {
            assert!(r[0] >= 0.0 && r[2] <= layout.width && r[3] <= layout.height - 59.0);
            for (_, c) in cards {
                assert!(r[0] >= c[2] || r[2] <= c[0] || r[1] >= c[3] || r[3] <= c[1]);
            }
        }
        let mut menu = Menu::default();
        let mut settings = Settings::default();
        assert!(menu.editor_click(layout, centre(chrome[1]), &mut settings, &cards));
        assert!(menu.undo.is_some());
        assert!(menu.editor_click(layout, centre(chrome[2]), &mut settings, &cards));
        assert!(menu.undo.is_none());
        // Occupying the preferred top band forces relocation to a free band.
        let occupied = [(HudKind::Items, [0.0, 0.0, layout.width, 40.0])];
        assert!(Menu::editor_chrome(layout, &occupied, Some(HudKind::Items))[0][1] >= 44.0);
    }

    #[test]
    fn packed_auto_layout_uses_clear_vertical_editor_chrome() {
        let layout = Layout::new((1280, 800), 1.0, 0);
        let cards = [
            (HudKind::Armor, [2.0, 2.0, 64.0, 78.0]),
            (HudKind::Lyrics, [80.0, 2.0, 280.0, 72.0]),
            (HudKind::Keystrokes, [2.0, 86.0, 68.0, 164.0]),
            (HudKind::Direction, [80.0, 74.0, 202.0, 96.0]),
            (HudKind::Items, [87.0, 98.0, 149.0, 208.0]),
            (HudKind::Resources, [153.0, 114.0, 225.0, 206.0]),
            (HudKind::Saturation, [230.0, 112.0, 330.0, 128.0]),
            (HudKind::Held, [230.0, 170.0, 340.0, 202.0]),
            (HudKind::Coordinates, [347.0, 2.0, 427.0, 230.0]),
        ];
        let chrome = Menu::editor_chrome(layout, &cards, None);
        assert!(chrome[0][3] - chrome[0][1] > 30.0);
        for r in chrome {
            assert!(r[0] >= 0.0 && r[2] <= layout.width && r[3] < layout.height - 59.0);
            for (_, c) in cards {
                assert!(r[2] <= c[0] || r[0] >= c[2] || r[3] <= c[1] || r[1] >= c[3]);
            }
        }
    }

    #[test]
    fn reduced_motion_opens_the_menu_without_intermediate_geometry() {
        let mut menu = Menu::default();
        let mut settings = Settings::default();
        settings.lyrics.extras[12] = 1;
        menu.toggle();
        menu.step(1.0 / 60.0, &settings);
        assert_eq!(menu.shown, 1.0);
        assert_eq!(menu.panel_t, 1.0);
        menu.close();
        menu.step(1.0 / 60.0, &settings);
        assert_eq!(menu.shown, 0.0);
    }

    fn classic() -> Settings {
        let mut settings = Settings::default();
        settings.menu_preset = MenuPreset::Competitive;
        settings
    }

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
                let mut settings = classic();
                settings.menu_preset = preset;
                for category in Category::ALL {
                    for scroll in [0, 1, 99] {
                        let g = geometry(layout, category, "", scroll, &settings);
                        assert!(contains([0.0, 0.0, layout.width, layout.height], g.sheet));
                        let width = g.sheet[2] - g.sheet[0];
                        assert!(width <= 640.0 && g.sheet[3] - g.sheet[1] <= 380.0);
                        // Centred: the same margin on both sides.
                        assert!((g.sheet[0] - (layout.width - g.sheet[2])).abs() <= 1.0);
                        if layout.width == 320.0 && layout.height == 240.0 {
                            assert_eq!(g.sheet, [8.0, 8.0, 312.0, 232.0]);
                            // No room beside the tabs: search moves up by the title.
                            assert!(g.search[3] <= g.rail[0].1[1]);
                        }
                        if width >= 400.0 && g.cards.len() >= 4 {
                            let mut lefts: Vec<_> = g.cards.iter().map(|(_, r)| r[0]).collect();
                            lefts.sort_by(f32::total_cmp);
                            lefts.dedup();
                            assert_eq!(lefts.len(), 2, "two columns of rows");
                        }
                        for (_, h) in &g.headers {
                            assert!(contains(g.content, *h));
                            for (_, r) in &g.cards {
                                assert!(separate(*h, *r), "{h:?} overlaps {r:?}");
                            }
                        }
                        let mut controls = vec![g.edit, g.packs, g.modes, g.done, g.search, g.home];
                        controls.extend(g.presets.iter().map(|(_, r)| *r));
                        controls.extend(g.rail.iter().map(|(_, r)| *r));
                        for (entry, r) in &g.cards {
                            assert!(contains(g.content, *r));
                            let value = entry.enabled(&settings).is_none();
                            let (body, favorite, action) = card_controls(*r, value);
                            for rect in [body, favorite, action] {
                                assert!(contains(*r, rect));
                                assert!(rect[2] - rect[0] >= 20.0 && rect[3] - rect[1] >= 20.0);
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
        let mut settings = classic();
        let mut menu = Menu::default();
        menu.toggle();
        menu.category = Category::Combat;
        menu.query = "sprint".into();
        let g = menu.geometry(layout, &settings);
        let (body, favorite, action) = card_controls(card(&g, Entry::ToggleSprint), false);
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
    fn the_lyrics_row_expands_in_place_and_search_finds_its_settings() {
        let layout = Layout::new((1440, 900), 1.0, 2);
        let mut settings = classic();
        let mut menu = Menu::default();
        menu.toggle();
        menu.category = Category::Music;
        let g = menu.geometry(layout, &settings);
        assert_eq!(
            g.cards.iter().map(|(e, _)| *e).collect::<Vec<_>>(),
            [Entry::Lyrics]
        );
        let (body, _, action) = card_controls(card(&g, Entry::Lyrics), true);
        assert_eq!(menu.click(layout, centre(body), &mut settings), Click::Back);
        let g = menu.geometry(layout, &settings);
        assert!(
            g.cards.len() >= 12,
            "scrolling includes the new lyric options"
        );
        assert!(g.cards.iter().all(|(e, _)| e.category() == Category::Music));
        // The pill steps the style without collapsing the row.
        assert_eq!(
            menu.click(layout, centre(action), &mut settings),
            Click::Changed
        );
        assert_eq!(settings.lyrics.style, 1);
        // Collapsed, a search still reaches the settings.
        menu.lyrics_open = false;
        menu.step(1.0, &settings);
        assert!(
            shown_with(Category::All, "karaoke", &settings, false).contains(&Entry::LyricsKaraoke)
        );
        assert!(!shown_with(Category::All, "", &settings, false).contains(&Entry::LyricsKaraoke));
        assert_eq!(spring(0.0), 0.0);
        assert_eq!(spring(1.0), 1.0);
        assert!(spring(0.8) > 1.0, "a little overshoot before landing");
    }

    #[test]
    fn favorites_lead_categories_and_keep_saved_order_through_search() {
        let mut settings = classic();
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
        // All groups by category; favorites lead each group.
        let all = shown(Category::All, "", &settings);
        assert_eq!(&all[..2], &[Entry::ToggleSprint, Entry::Crosshair]);
        let hud = all.iter().position(|e| e.category() == Category::Hud);
        assert_eq!(hud.map(|i| all[i]), Some(Entry::Hud(HudKind::Fps)));
        assert_eq!(
            shown(Category::Favorites, "FPS", &settings),
            [Entry::Hud(HudKind::Fps)]
        );
        assert_eq!(
            shown(Category::Combat, "", &settings)[0],
            Entry::ToggleSprint
        );
        assert_eq!(shown(Category::Combat, "", &settings)[1], Entry::Crosshair);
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
        let mut settings = classic();
        let mut menu = Menu::default();
        menu.toggle();
        menu.category = Category::Combat;
        menu.query = "crosshair".into();
        let g = menu.geometry(layout, &settings);
        let (body, _, action) = card_controls(card(&g, Entry::Crosshair), true);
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
        let (body, _, _) = card_controls(card(&g, Entry::Hud(HudKind::Fps)), false);
        menu.click(layout, centre(body), &mut settings);
        assert_eq!(menu.selected_hud(), Some(HudKind::Fps));
        let minimum = Layout::new((640, 480), 1.0, 2);
        let narrow = menu.geometry(minimum, &settings);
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
        let mut settings = classic();
        settings.toggles.toggle_sprint = true;
        settings.hud_mut(HudKind::Ping).scale = 1.5;
        settings.toggle_favorite("hud_ping");
        let original = settings.clone();
        let mut menu = Menu::default();
        menu.toggle();
        let g = menu.geometry(layout, &settings);
        // Bob (the poster menu) is the default; the picker only changes the
        // presentation.
        assert_eq!(Settings::default().menu_preset, MenuPreset::Bob);
        assert_eq!(
            menu.click(layout, centre(g.presets[0].1), &mut settings),
            Click::Nothing
        );
        assert_eq!(
            menu.click(layout, centre(g.presets[1].1), &mut settings),
            Click::Changed
        );
        assert_eq!(settings.menu_preset, MenuPreset::Bob);
        let mut comparison = settings.clone();
        comparison.menu_preset = MenuPreset::Competitive;
        assert_eq!(comparison, original);
        settings.menu_preset = MenuPreset::Competitive;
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
    fn home_resets_the_view_and_tall_cards_keep_corners_apart() {
        let wide = Layout::new((1440, 900), 1.0, 2);
        let mut settings = classic();
        let mut menu = Menu::default();
        menu.toggle();
        menu.category = Category::Visual;
        menu.query = "cloud".into();
        menu.selected = Some(Entry::Clouds);
        let g = menu.geometry(wide, &settings);
        assert_eq!(menu.click(wide, centre(g.home), &mut settings), Click::Back);
        assert_eq!(
            (menu.category, menu.query.as_str(), menu.selected),
            (Category::All, "", None)
        );
        // The cards use the whole sheet: the editor button sits beside Done.
        assert_eq!(g.edit[2], g.content[2]);
        assert!(g.done[2] <= g.edit[0]);
        // Tall illustrated cards keep the star and the switch in opposite
        // corners, clear of the body.
        settings.menu_preset = MenuPreset::Bob;
        let g = geometry(wide, Category::All, "", 0, &settings);
        let (body, favorite, action) = card_controls(g.cards[0].1, false);
        assert!(body[2] <= favorite[0] && favorite[2] <= action[0]);
        let (_, star, pill) = card_controls(g.cards[0].1, true);
        assert!(star[2] <= pill[0] && pill[2] - pill[0] > action[2] - action[0]);
    }

    #[test]
    fn search_and_scroll_stay_bounded_and_settings_ignore_search_typing() {
        let layout = Layout::new((640, 480), 1.0, 2);
        let mut menu = Menu::default();
        let settings = classic();
        let none = ModifiersState::empty();
        assert!(!menu.key(KeyCode::KeyZ, Some("z"), none));
        menu.toggle();
        menu.key(KeyCode::KeyZ, Some("Zo"), none);
        assert_eq!(
            shown(Category::All, &menu.query, &settings),
            [Entry::Zoom, Entry::SmoothZoom, Entry::DynamicFov]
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
        menu.wheel(layout, -999, &settings);
        assert_eq!(menu.scroll, g.rows - g.visible);
        assert!(
            menu.geometry(layout, &settings)
                .cards
                .iter()
                .any(|(e, _)| Some(e) == entries().last())
        );
        menu.wheel(layout, 999, &settings);
        assert_eq!(menu.scroll, 0);
        menu.selected = Some(Entry::Zoom);
        menu.key(KeyCode::KeyA, Some("a"), none);
        menu.wheel(layout, -99, &settings);
        assert!(menu.query.is_empty());
        assert_eq!(menu.scroll, 0);
    }

    #[test]
    fn closing_animation_and_editor_scale_behavior_remain_functional() {
        let mut settings = classic();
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
