//! Lyrics: the Now Playing song's synced lines, drawn in one of several
//! styles. Card and Subtitle sit on the HUD; Sky hangs the line far off in
//! the sky like the sun, and Clouds drifts it along the cloud layer, both
//! behind the world, so terrain and players cover them. Fights dim or hide
//! them; nothing here reads the world or other players.
mod kinetic;
use std::time::Instant;

use serde_json::{Value, json};

use crate::now_playing::{Art, Lyrics, Now, line_at};
use crate::sysfont::Weight;
use crate::ui::Canvas;

/// Version of the sky-effect defaults; see `Options::parse`.
const SKY_DEFAULTS: u64 = 2;

pub const STYLES: [&str; 5] = ["Off", "Card", "Subtitle", "Sky", "Clouds"];
pub const SIZES: [(&str, f32); 4] = [
    ("Small", 0.8),
    ("Medium", 1.0),
    ("Large", 1.35),
    ("Huge", 1.8),
];
/// Two ends of a gradient across the line's words; Rainbow cycles hues.
pub const COLORS: [(&str, [u32; 2]); 7] = [
    ("White", [0xFFFFFF, 0xFFFFFF]),
    ("Lime", [0xD4FF8A, 0x7CD84C]),
    ("Sunset", [0xFFC46B, 0xFF5F9E]),
    ("Ocean", [0x8AF0FF, 0x5B8CFF]),
    ("Rose", [0xFFD1E0, 0xFF6FA8]),
    ("Gold", [0xFFF1A8, 0xFFB52E]),
    ("Rainbow", [0, 0]),
];
pub const OPACITIES: [(&str, f32); 4] = [("40%", 0.4), ("60%", 0.6), ("80%", 0.8), ("100%", 1.0)];
pub const MOTIONS: [&str; 4] = ["Fade", "Rise", "Type", "None"];
/// Every value is exposed in the tabbed Lyrics sleeve, including offline preview.
pub const EXTRA_OPTIONS: [(&str, &str, &[&str]); 20] = [
    (
        "lyrics_preset",
        "Animation",
        &[
            "Clean",
            "Drift",
            "Lens",
            "Typewriter",
            "Dots",
            "Bubbles",
            "Stack",
        ],
    ),
    (
        "lyrics_art_grid",
        "Cover pixels",
        &["Original Crisp", "16 px", "24 px", "32 px", "48 px"],
    ),
    (
        "lyrics_art_palette",
        "Cover palette",
        &[
            "Full colour",
            "Quantized",
            "Dithered",
            "Minecraft map",
            "Minecraft map dithered",
            "Wool",
            "Wool dithered",
        ],
    ),
    (
        "lyrics_art_location",
        "Cover location",
        &[
            "Left",
            "Right",
            "Above",
            "Below",
            "Corner Badge",
            "Detached",
            "Ambient",
            "Hidden",
        ],
    ),
    (
        "lyrics_art_size",
        "Cover size",
        &["Small", "Medium", "Large", "Extra large", "Huge"],
    ),
    (
        "lyrics_art_gap",
        "Cover gap",
        &["0 px", "4 px", "8 px", "12 px", "16 px"],
    ),
    (
        "lyrics_art_opacity",
        "Cover opacity",
        &["20%", "40%", "60%", "80%", "100%"],
    ),
    (
        "lyrics_art_corners",
        "Cover corners",
        &["Pixel", "Soft", "Square"],
    ),
    ("lyrics_art_frame", "Card frame", &["Off", "On"]),
    ("lyrics_album_colors", "Match cover", &["Off", "On"]),
    ("lyrics_preview", "Floating Stone preview", &["Off", "On"]),
    ("lyrics_micro_icons", "Micro accents", &["Off", "On"]),
    ("lyrics_reduced_motion", "Reduce motion", &["Off", "On"]),
    (
        "lyrics_sky_motion",
        "Sky animation",
        &[
            "Classic",
            "Glow",
            "Rise",
            "Wave",
            "Pop",
            "Depth",
            "Arc",
            "Fall",
            "Spin",
            "Echo",
            "Comet",
            "Ripple",
            "Fireflies",
            "Heartbeat",
            "Assemble",
            "Orbit",
            "Shooting star",
            "Messages",
            "Moon",
        ],
    ),
    // Sky extras (Sky and Clouds styles), indices 14..=19.
    (
        "lyrics_sky_cover",
        "Sky cover",
        &["Off", "Left", "Right", "Behind"],
    ),
    ("lyrics_sky_chorus", "Chorus stage", &["Off", "On"]),
    ("lyrics_sky_duet", "Duet colours", &["Off", "On"]),
    (
        "lyrics_sky_stars",
        "Constellation",
        &["Off", "At night", "Always"],
    ),
    (
        "lyrics_sky_flourish",
        "Line-end flourish",
        &["Off", "Sparks", "Notes"],
    ),
    (
        "lyrics_sky_aurora",
        "Aurora",
        &["Off", "Cover colours", "Lyrics colours"],
    ),
];
/// While you fight (a hit landed or taken in the last few seconds).
pub const COMBAT: [&str; 3] = ["Dim", "Hide", "Keep"];
/// Sync nudges, in quarter seconds.
pub const OFFSET_RANGE: i8 = 8;
/// How long after a hit lyrics stay dimmed or hidden.
pub const FIGHT_SECONDS: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    pub style: u8,
    pub extras: [u8; 20],
    pub art_anchor: [f32; 2],
    pub size: u8,
    pub color: u8,
    pub opacity: u8,
    pub motion: u8,
    pub combat: u8,
    /// Show the next line under the current one.
    pub next_line: bool,
    /// Fill the line left to right as it's sung.
    pub karaoke: bool,
    /// A small "Now playing" note when the song changes.
    pub toast: bool,
    /// The romanized reading under the line (K-pop, J-pop and other
    /// non-Latin lyrics), when NetEase has one.
    pub romanize: bool,
    /// Only in Adventure-mode lobbies: hidden once a game starts.
    pub lobbies_only: bool,
    /// Lyrics earlier (negative) or later, in quarter seconds.
    pub offset: i8,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            style: 0,
            // Sky stage effects (14..=19) start off: plain lines in the sky,
            // each effect opt-in from the Sky tab.
            extras: [0, 3, 0, 0, 1, 2, 4, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0],
            art_anchor: [0.75, 0.25],
            size: 1,
            color: 0,
            opacity: 2,
            motion: 0,
            combat: 0,
            next_line: true,
            karaoke: true,
            toast: true,
            romanize: true,
            lobbies_only: false,
            offset: 0,
        }
    }
}

impl Options {
    pub fn parse(value: Option<&Value>) -> Self {
        let d = Self::default();
        let Some(Value::Object(o)) = value else {
            return d;
        };
        let index = |key: &str, len: usize, fallback: u8| {
            o.get(key)
                .and_then(Value::as_u64)
                .filter(|&v| v < len as u64)
                .map_or(fallback, |v| v as u8)
        };
        let flag =
            |key: &str, fallback: bool| o.get(key).and_then(Value::as_bool).unwrap_or(fallback);
        Self {
            style: index("style", STYLES.len(), d.style),
            // Settings saved before SKY_DEFAULTS carried every sky effect
            // switched on and the drifting "Ship" animation; they start
            // over once from Clean and the quiet sky.
            extras: std::array::from_fn(|i| {
                if (i == 0 || (14..=19).contains(&i))
                    && o.get("sky_defaults").and_then(Value::as_u64) != Some(SKY_DEFAULTS)
                {
                    return d.extras[i];
                }
                o.get(EXTRA_OPTIONS[i].0)
                    .and_then(Value::as_u64)
                    .filter(|&v| v < EXTRA_OPTIONS[i].2.len() as u64)
                    .map_or(d.extras[i], |v| v as u8)
            }),
            art_anchor: std::array::from_fn(|i| {
                o.get("art_anchor")
                    .and_then(Value::as_array)
                    .and_then(|v| v.get(i))
                    .and_then(Value::as_f64)
                    .filter(|v| v.is_finite())
                    .map_or(d.art_anchor[i], |v| v.clamp(0.0, 1.0) as f32)
            }),
            size: index("size", SIZES.len(), d.size),
            color: index("color", COLORS.len(), d.color),
            opacity: index("opacity", OPACITIES.len(), d.opacity),
            motion: index("motion", MOTIONS.len(), d.motion),
            combat: index("combat", COMBAT.len(), d.combat),
            next_line: flag("next_line", d.next_line),
            karaoke: flag("karaoke", d.karaoke),
            toast: flag("toast", d.toast),
            romanize: flag("romanize", d.romanize),
            lobbies_only: flag("lobbies_only", d.lobbies_only),
            offset: o
                .get("offset")
                .and_then(Value::as_i64)
                .filter(|v| v.abs() <= i64::from(OFFSET_RANGE))
                .map_or(d.offset, |v| v as i8),
        }
    }

    pub fn to_json(self) -> Value {
        let mut value = json!({
            "art_anchor": self.art_anchor,
            "style": self.style,
            "size": self.size,
            "color": self.color,
            "opacity": self.opacity,
            "motion": self.motion,
            "combat": self.combat,
            "next_line": self.next_line,
            "karaoke": self.karaoke,
            "toast": self.toast,
            "romanize": self.romanize,
            "lobbies_only": self.lobbies_only,
            "offset": self.offset,
            "sky_defaults": SKY_DEFAULTS,
        });
        for (i, (key, _, _)) in EXTRA_OPTIONS.iter().enumerate() {
            value[*key] = json!(self.extras[i]);
        }
        value
    }

    pub fn offset_label(self) -> String {
        match self.offset {
            0 => "In sync".to_owned(),
            n => format!("{:+.2} s", f32::from(n) / 4.0),
        }
    }

    fn scale(self) -> f32 {
        SIZES[usize::from(self.size) % SIZES.len()].1
    }
}

/// The Mods menu's step for the option with this id.
pub fn cycle(options: &mut Options, id: &str) {
    if let Some(i) = EXTRA_OPTIONS.iter().position(|(key, _, _)| *key == id) {
        options.extras[i] = (options.extras[i] + 1) % EXTRA_OPTIONS[i].2.len() as u8;
        return;
    }
    let next = |value: u8, len: usize| (value + 1) % len as u8;
    match id {
        "lyrics" => options.style = next(options.style, STYLES.len()),
        "lyrics_size" => options.size = next(options.size, SIZES.len()),
        "lyrics_color" => {
            options.color = next(options.color, COLORS.len());
            options.extras[9] = 0;
        }
        "lyrics_opacity" => options.opacity = next(options.opacity, OPACITIES.len()),
        "lyrics_motion" => options.motion = next(options.motion, MOTIONS.len()),
        "lyrics_fights" => options.combat = next(options.combat, COMBAT.len()),
        // In sync, then later in quarter seconds, then earlier, back to 0.
        "lyrics_sync" => {
            options.offset = match options.offset {
                OFFSET_RANGE => -OFFSET_RANGE,
                n => n + 1,
            }
        }
        "lyrics_next" => options.next_line = !options.next_line,
        "lyrics_karaoke" => options.karaoke = !options.karaoke,
        "song_note" => options.toast = !options.toast,
        "lyrics_romanize" => options.romanize = !options.romanize,
        "lyrics_lobbies" => options.lobbies_only = !options.lobbies_only,
        _ => {}
    }
}

/// Where a world style hangs its line, for the renderer.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldLine {
    pub text: String,
    pub next: Option<String>,
    /// Compass direction (yaw, degrees) and height above the horizon.
    pub yaw: f32,
    pub elevation: f32,
    /// Label pixel size in blocks.
    pub scale: f32,
    pub color: [f32; 3],
    pub alpha: f32,
    /// Word-by-word choreography (`Sky animation`); empty draws `text` whole.
    pub words: Vec<SkyWord>,
    /// Arc: words follow the horizon around you instead of a flat line.
    pub arc: bool,
    /// Echo: the previous line and how far (0..1) it has risen and faded.
    pub previous: Option<(String, f32)>,
    /// Clouds: the previous line breaks apart word by word instead of rising.
    pub scatter: bool,
    /// The cover as 32 x 32 RGB pixels hung beside the line: 1 left, 2 right, 3 behind.
    pub cover: Option<(Vec<u8>, u8)>,
    /// Constellation: 0 off, else stars at the words joined by faint lines
    /// (the renderer's caller turns "at night" into on or off).
    pub stars: u8,
    /// Line-end flourish: kind (1 sparks, 2 notes) and progress 0..1 after
    /// the last word was sung.
    pub flourish: Option<(u8, f32)>,
    /// Aurora ribbon behind the line: two colours and a strength.
    pub aurora: Option<([f32; 3], [f32; 3], f32)>,
    /// Seconds since lyrics began showing, for slow ambient motion.
    pub time: f32,
    /// The beat: 1 as a word lands, decaying fast (stars and aurora pulse).
    pub pulse: f32,
    /// Chorus fireworks: progress 0..1 after a chorus line starts, and the
    /// cover's two colours.
    pub burst: Option<(f32, [f32; 3], [f32; 3])>,
    /// Shooting star: the line just sung (in `previous`) streaks away.
    pub shoot: bool,
    /// Messages: earlier lines as chat bubbles, newest first, each with its
    /// side (true right); the current line's side; seconds since it arrived.
    pub bubbles: Option<(Vec<(String, bool)>, bool, f32)>,
    /// Moon: wanted by the preset; the caller fills `moon` with the moon's
    /// compass direction and height while it is up.
    pub moon_wanted: bool,
    pub moon: Option<(f32, f32)>,
    /// Weather the caller fills in: rain strength and how near sunset or
    /// sunrise it is (0..1).
    pub rain: f32,
    pub sunset: f32,
}

/// Who sings the line and how loudly the stage should react to it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Voice {
    /// The line is part of a chorus (and Chorus stage is on).
    pub chorus: bool,
    /// Duet colours: singer (1, 2, 3 = together) and the two voices' colours.
    pub duet: Option<(u8, [f32; 3], [f32; 3])>,
}

/// One word of a sky line, relative to where the line would place it.
#[derive(Clone, Debug, PartialEq)]
pub struct SkyWord {
    pub text: String,
    /// Offset in label pixels; `dy` is up.
    pub dx: f32,
    pub dy: f32,
    /// Blocks farther away than the line.
    pub depth: f32,
    pub scale: f32,
    /// Roll in radians.
    pub spin: f32,
    pub alpha: f32,
    pub color: [f32; 3],
}

/// Per-word sky motion at `position` (absolute song seconds). Every preset
/// samples the same absolute word clock, so seeks and frame drops land on the
/// same pose. Reduced motion keeps only the sung/unsung contrast.
#[allow(clippy::too_many_arguments)]
pub fn sky_words(
    preset: u8,
    words: &[crate::now_playing::timing::Word],
    position: f64,
    seconds: f32,
    color: u8,
    karaoke: bool,
    reduced: bool,
    voice: Voice,
) -> Vec<SkyWord> {
    let n = words.len();
    // The word being sung now and how long ago it landed (Ripple, Heartbeat).
    let current = words.iter().rposition(|w| position >= w.start);
    let landed = current.map_or(f32::INFINITY, |k| (position - words[k].start) as f32);
    words
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let age = (position - w.start) as f32;
            let sung = age >= 0.0;
            let lit = if sung || !karaoke { 1.0 } else { 0.4 };
            let flash = if sung { (-age * 4.0).exp() } else { 0.0 };
            // Duets: each voice keeps its own colour; lines sung together alternate.
            let base = match voice.duet {
                Some((1, a, _)) => a,
                Some((2, _, b)) => b,
                Some((3, a, b)) => {
                    if i % 2 == 0 {
                        a
                    } else {
                        b
                    }
                }
                _ => rgb(word_color(color, i, n, seconds)),
            };
            let lift = if voice.chorus { 0.45 } else { 0.3 };
            let glow = base.map(|c| c + (1.0 - c) * lift * flash);
            let mut word = SkyWord {
                text: w.text.trim().to_owned(),
                dx: 0.0,
                dy: 0.0,
                depth: 0.0,
                scale: 1.0,
                spin: 0.0,
                alpha: lit,
                color: if sung { glow } else { base },
            };
            if reduced {
                return word;
            }
            // Words start moving a moment before they are sung, so they land on the beat.
            let enter = kinetic::spring(age + 0.25);
            match preset {
                // Glow (and Arc, Echo): a soft brightening and swell as each word lands.
                1 | 6 | 9 => word.scale = 1.0 + 0.08 * flash,
                // Rise: unsung words wait low and dim, then spring up into place.
                2 => {
                    word.dy = -7.0 * (1.0 - enter);
                    word.alpha = lit * (0.35 + 0.65 * enter.clamp(0.0, 1.0));
                }
                // Wave: a slow swell travels along the line; the sung word rides highest.
                3 => {
                    word.dy = (seconds * 3.2 - i as f32 * 0.7).sin() * 1.6 + 3.0 * flash;
                }
                // Pop: each word bursts in and settles, lifting clear of its
                // neighbours rather than swelling into them; unsung words sit small.
                4 => {
                    word.scale = if sung { 1.0 + 0.18 * flash } else { 0.9 };
                    word.dy = 4.0 * flash;
                }
                // Depth: words fly in from far behind the line and settle.
                5 => {
                    word.depth = 7.0 * (1.0 - enter);
                    word.alpha = lit * enter.clamp(0.0, 1.0).max(0.15);
                    word.dy = (seconds * 0.6 + i as f32).sin() * 0.6;
                }
                // Fall: words hang hidden above and drop into place with a bounce.
                7 => {
                    word.dy = 16.0 * (1.0 - enter);
                    word.alpha = if age < -0.6 {
                        0.0
                    } else {
                        lit * enter.clamp(0.0, 1.0)
                    };
                }
                // Spin: words roll in from a tilt while growing to size.
                8 => {
                    word.spin = (1.0 - enter) * 0.7;
                    word.scale = 0.7 + 0.3 * enter;
                    word.alpha = lit * (0.5 + 0.5 * enter.clamp(0.0, 1.0));
                }
                // Comet: each word streaks in from high and far to the right,
                // curving down into its place, and flares as it lands.
                10 => {
                    let away = 1.0 - enter;
                    word.dx = 46.0 * away;
                    word.dy = 22.0 * away * away;
                    word.depth = 6.0 * away;
                    word.alpha = if age < -0.6 {
                        0.0
                    } else {
                        lit * enter.clamp(0.0, 1.0)
                    };
                    word.scale = 1.0 + 0.12 * flash;
                }
                // Ripple: the word being sung sends a wave out along the line;
                // neighbours bob after it, less the farther they are.
                11 => {
                    if let Some(k) = current {
                        let far = (i as f32 - k as f32).abs();
                        let wave = (landed * 9.0 - far * 1.3).sin().max(0.0);
                        word.dy = 3.5 * wave * (-far * 0.45).exp() * (-landed * 2.2).exp();
                    }
                    word.scale = 1.0 + 0.06 * flash;
                }
                // Fireflies: words not yet sung drift faintly around their
                // spot like fireflies and settle into the line as they are sung.
                12 => {
                    let away = (1.0 - enter).clamp(0.0, 1.0);
                    let phase = word_hash(i as u32) * std::f32::consts::TAU;
                    word.dx = (seconds * 0.9 + phase).sin() * 9.0 * away;
                    word.dy = (seconds * 1.3 + phase * 1.7).cos() * 6.0 * away;
                    word.alpha =
                        lit * (1.0 - 0.6 * away * (0.5 + 0.5 * (seconds * 5.0 + phase).sin()));
                    word.scale = 1.0 - 0.15 * away;
                }
                // Heartbeat: the whole line thumps each time a word lands.
                13 => {
                    let thump = (-landed * 7.0).exp();
                    word.scale = 1.0 + 0.09 * thump;
                    word.dy = 1.2 * thump;
                }
                // Assemble: unsung words wait scattered and tumbled; each one
                // flies home and squares up as it is sung.
                14 => {
                    let away = 1.0 - enter;
                    let (a, b) = (word_hash(i as u32 * 3 + 1), word_hash(i as u32 * 3 + 2));
                    word.dx = (a - 0.5) * 60.0 * away;
                    word.dy = (b - 0.5) * 34.0 * away;
                    word.spin = (a - b) * 1.6 * away;
                    word.depth = 3.0 * away;
                    word.alpha = lit * (0.25 + 0.75 * enter.clamp(0.0, 1.0));
                }
                // Shooting star and Moon: a soft swell as each word lands.
                16 | 18 => word.scale = 1.0 + 0.1 * flash,
                // Messages: words appear as they are typed (sung), with a pop.
                17 => {
                    word.alpha = if sung || !karaoke { 1.0 } else { 0.0 };
                    word.scale = 1.0 + 0.12 * flash;
                }
                // Orbit: unsung words circle their place in small loops that
                // tighten to nothing as they are sung.
                15 => {
                    let away = (1.0 - enter).clamp(0.0, 1.0);
                    let turn = seconds * 2.4 + i as f32 * 0.9;
                    word.dx = turn.cos() * 7.0 * away;
                    word.dy = turn.sin() * 4.0 * away;
                    word.depth = turn.sin() * 1.5 * away;
                    word.alpha = lit * (0.4 + 0.6 * (1.0 - away));
                }
                _ => {}
            }
            // The chorus takes the stage: a little brighter when sung (the
            // whole line is drawn bigger, so words keep their spacing).
            if voice.chorus && sung {
                word.color = word.color.map(|c| c + (1.0 - c) * 0.12);
            }
            // Duet voices answer from either side of the sky.
            match voice.duet {
                Some((1, ..)) => word.dx -= 18.0,
                Some((2, ..)) => word.dx += 18.0,
                _ => {}
            }
            word
        })
        .collect()
}

/// A steady 0..1 value per word, so scattered and drifting words keep their
/// own paths from frame to frame.
fn word_hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// This frame's lyric, worked out once and drawn by whichever style is on.
#[derive(Clone, Debug)]
pub struct View {
    pub options: Options,
    pub title: String,
    pub artist: String,
    pub current: String,
    pub previous: Option<String>,
    pub words: Vec<crate::now_playing::timing::Word>,
    pub lyric_position: f64,
    pub next: Option<String>,
    /// The romanized row: `Some` while the song has readings and they're
    /// wanted (empty on a line without one, so the layout holds still).
    pub romanized: Option<String>,
    /// The cover and the colour taken from it (the lyric colour's first
    /// stop until the cover arrives).
    pub art: Option<std::sync::Arc<Art>>,
    pub accent: u32,
    /// Where the song is and how long it runs (0 when unknown), seconds.
    pub position: f32,
    pub duration: f32,
    /// Through the current line, 0 to 1.
    pub progress: f32,
    /// Seconds since the line started showing.
    pub age: f32,
    pub alpha: f32,
    /// The "Now playing" note's alpha.
    pub toast: f32,
    pub seconds: f32,
    pub world: Option<WorldLine>,
}

/// What changed when: the line, the song, the sky anchor.
#[derive(Default)]
pub struct Display {
    song: String,
    line: Option<(usize, Instant)>,
    song_at: Option<Instant>,
    anchor: f32,
    started: Option<Instant>,
    /// The hide key or Lobbies Only: fade out, then nothing.
    hidden: bool,
    hide_t: f32,
    last: Option<Instant>,
    track_offset: i8,
    offset_setting: i8,
}

impl Display {
    pub fn track_changed(&self, track: &crate::now_playing::Track) -> bool {
        self.song != track.key()
    }

    /// Hide (the Hide Lyrics key, or a game under Lobbies Only) or show;
    /// either way the lyric fades over a quarter second.
    pub fn set_hidden(&mut self, hidden: bool) {
        self.hidden = hidden;
    }

    /// This frame's view of `now`, or `None` when nothing should show.
    /// `fight` is seconds since your last hit landed or taken.
    pub fn view(
        &mut self,
        now: &Now,
        options: Options,
        yaw: f32,
        fight: Option<f32>,
        at: Instant,
    ) -> Option<View> {
        if options.style == 0 {
            return None;
        }
        let started = *self.started.get_or_insert(at);
        let key = now.track.key();
        if key != self.song {
            self.song = key;
            self.track_offset = 0;
            self.offset_setting = options.offset;
            self.song_at = Some(at);
            self.line = None;
            // Sky lines hang where you were looking when the song began.
            self.anchor = yaw;
        }
        if self.offset_setting != options.offset {
            self.track_offset = options.offset;
            self.offset_setting = options.offset;
        }
        let position = now.position - f64::from(self.track_offset) / 4.0;
        let (current, next, progress, index) = match &now.lyrics {
            Lyrics::Ready(lines) => match line_at(lines, position) {
                Some(i) => {
                    let line = &lines[i];
                    let end = lines.get(i + 1).map_or(line.start + 4.0, |n| n.start);
                    let span = (end - line.start).max(0.1);
                    let progress = ((position - line.start) / span).clamp(0.0, 1.0) as f32;
                    let text = if line.text.is_empty() {
                        "♪".to_owned()
                    } else {
                        line.text.clone()
                    };
                    let next = lines
                        .get(i + 1)
                        .map(|n| n.text.clone())
                        .filter(|t| !t.is_empty());
                    (text, next, progress, Some(i))
                }
                None => (
                    "♪".to_owned(),
                    lines.first().map(|l| l.text.clone()),
                    0.0,
                    None,
                ),
            },
            Lyrics::Loading => (String::new(), None, 0.0, None),
            Lyrics::Missing => (String::new(), None, 0.0, None),
        };
        let romanized = match (&now.lyrics, index) {
            (Lyrics::Ready(lines), Some(i)) => {
                let line = &lines[i];
                let any = options.romanize && lines.iter().any(|l| !l.romanized.is_empty());
                let reading = Some(line.romanized.clone())
                    .filter(|r| *r != line.text)
                    .unwrap_or_default();
                any.then_some(reading)
            }
            _ => None,
        };
        if self.line.map(|(i, _)| i) != index {
            self.line = index.map(|i| (i, at));
        }
        let age = self
            .line
            .map_or(9.0, |(_, since)| at.duration_since(since).as_secs_f32());
        let mut alpha = OPACITIES[usize::from(options.opacity) % OPACITIES.len()].1;
        let dt = self.last.map_or(0.0, |last| {
            at.saturating_duration_since(last).as_secs_f32().min(0.1)
        });
        self.last = Some(at);
        let step = dt / 0.25;
        self.hide_t = if self.hidden {
            (self.hide_t + step).min(1.0)
        } else {
            (self.hide_t - step).max(0.0)
        };
        if self.hidden && self.hide_t >= 1.0 {
            return None;
        }
        alpha *= 1.0 - self.hide_t * self.hide_t * (3.0 - 2.0 * self.hide_t);
        if !now.playing {
            alpha *= 0.5;
        }
        if let Some(seconds) = fight.filter(|&s| s < FIGHT_SECONDS) {
            // Ease back in over the last second.
            let back = (seconds - (FIGHT_SECONDS - 1.0)).clamp(0.0, 1.0);
            alpha *= match options.combat {
                0 => 0.3 + 0.7 * back,
                1 => back,
                _ => 1.0,
            };
        }
        let toast = self.song_at.map_or(0.0, |t| {
            let s = at.duration_since(t).as_secs_f32();
            if !options.toast || s > 4.0 {
                0.0
            } else {
                (s / 0.3).min(1.0) * ((4.0 - s) / 0.6).min(1.0)
            }
        });
        let seconds = at.duration_since(started).as_secs_f32();
        let words = match (&now.lyrics, index) {
            (Lyrics::Ready(lines), Some(i)) => crate::now_playing::timing::estimated(
                &lines[i],
                lines.get(i + 1).map_or(lines[i].start + 4.0, |l| l.start),
            ),
            _ => Vec::new(),
        };
        let previous = match (&now.lyrics, index) {
            (Lyrics::Ready(lines), Some(i)) if i > 0 => {
                Some(lines[i - 1].text.clone()).filter(|s| !s.is_empty())
            }
            _ => None,
        };
        let world = (options.style >= 3 && !current.is_empty()).then(|| {
            let (elevation, yaw) = if options.style == 3 {
                (24.0, self.anchor)
            } else {
                // Clouds: high up, drifting slowly across the sky.
                (40.0, self.anchor + (seconds * 1.5) % 360.0)
            };
            let fade = motion_alpha(options.motion, age);
            let sky = options.extras[13];
            let reduced = options.extras[12] != 0;
            let art = now.art.clone().unwrap_or_else(sample_cover);
            let line = match (&now.lyrics, index) {
                (Lyrics::Ready(lines), Some(i)) => Some((lines.as_ref(), &lines[i])),
                _ => None,
            };
            // Chorus: named by the source, else a line the song repeats 3+ times.
            let is_chorus = |lines: &[crate::now_playing::Line], l: &crate::now_playing::Line| {
                l.chorus
                    || (!lines.iter().any(|x| x.chorus) && !l.text.trim().is_empty() && {
                        let key = l.text.trim().to_lowercase();
                        lines
                            .iter()
                            .filter(|x| x.text.trim().to_lowercase() == key)
                            .count()
                            >= 3
                    })
            };
            let chorus =
                options.extras[15] != 0 && line.is_some_and(|(lines, l)| is_chorus(lines, l));
            // The first line of a chorus run (fireworks).
            let chorus_start = chorus
                && match (line, index) {
                    (Some((lines, _)), Some(i)) => i
                        .checked_sub(1)
                        .is_none_or(|j| !is_chorus(lines, &lines[j])),
                    _ => false,
                };
            let (accent, second) = (rgb(art.accent), rgb(art.variants.secondary));
            // Cover colours can sit close to the sky's own blue: voices are
            // lifted toward white so the words stay readable, and the aurora
            // is pushed to full saturation so it reads as light, not haze.
            let (voice_a, voice_b) = (lift(accent, 0.4), lift(second, 0.4));
            let singer = line.map_or(0, |(_, l)| l.singer);
            let voice = Voice {
                chorus,
                duet: (options.extras[16] != 0 && singer != 0)
                    .then_some((singer, voice_a, voice_b)),
            };
            // Flourish: the 0.9 s after the line's last word ends.
            let flourish = words.last().and_then(|w| {
                let after = (position - w.end) as f32 / 0.9;
                let kind = options.extras[18];
                (kind != 0 && !reduced && (0.0..1.0).contains(&after)).then_some((kind, after))
            });
            let aurora = match options.extras[19] {
                1 => Some((vivid(accent), vivid(second))),
                2 => Some((
                    rgb(word_color(options.color, 0, 2, seconds)),
                    rgb(word_color(options.color, 1, 2, seconds)),
                )),
                _ => None,
            }
            .map(|(a, b)| (a, b, if chorus { 1.0 } else { 0.6 }));
            let cover = (options.extras[14] != 0)
                .then(|| {
                    let t = usize::from(options.extras[2]).min(art.variants.raw32.len().max(1) - 1);
                    art.variants.raw32.get(t).cloned()
                })
                .flatten()
                .filter(|px| px.len() == 32 * 32 * 3)
                .map(|px| (px, options.extras[14]));
            // Echo rises the line just sung; Clouds breaks it apart instead.
            let scatter = options.style == 4;
            // The beat: the latest word to land.
            let pulse = words
                .iter()
                .rev()
                .find(|w| position >= w.start)
                .map_or(0.0, |w| (-(position - w.start) as f32 * 6.0).exp());
            // Chorus fireworks over the first 1.6 s of a chorus line.
            let burst = words.first().and_then(|w| {
                let p = (position - w.start) as f32 / 1.6;
                (chorus_start && !reduced && (0.0..1.0).contains(&p)).then_some((
                    p,
                    vivid(accent),
                    vivid(second),
                ))
            });
            // Messages: up to three earlier lines, alternating sides.
            let bubbles = (sky == 17).then(|| {
                let (lines, i) = match (&now.lyrics, index) {
                    (Lyrics::Ready(lines), Some(i)) => (lines.as_slice(), i),
                    _ => (&[][..], 0),
                };
                // Sides alternate by sung lines, skipping blank ones, so a
                // bubble keeps its side as it scrolls up.
                let side = |j: usize| {
                    lines[..j.min(lines.len())]
                        .iter()
                        .filter(|l| !l.text.trim().is_empty())
                        .count()
                        % 2
                        == 1
                };
                let history = (0..i)
                    .rev()
                    .filter_map(|j| {
                        let text = lines.get(j)?.text.trim();
                        (!text.is_empty()).then(|| (text.to_owned(), side(j)))
                    })
                    .take(3)
                    .collect::<Vec<_>>();
                (history, side(i), age)
            });
            WorldLine {
                text: shown(options.motion, &current, age).replace('♪', "~ ~ ~"),
                next: next.clone().filter(|_| options.next_line),
                yaw,
                elevation,
                scale: 0.18
                    * options.scale()
                    * if options.style == 4 { 1.4 } else { 1.0 }
                    * if chorus { 1.18 } else { 1.0 },
                color: rgb(word_color(options.color, 0, 1, seconds)),
                alpha: alpha * if sky == 0 { fade } else { 1.0 },
                words: if sky == 0 {
                    Vec::new()
                } else {
                    sky_words(
                        sky,
                        &words,
                        position,
                        seconds,
                        options.color,
                        options.karaoke,
                        reduced,
                        voice,
                    )
                },
                arc: sky == 6 && !reduced,
                previous: previous
                    .clone()
                    .filter(|_| (sky == 9 || sky == 16 || scatter) && age < 1.2 && !reduced)
                    .map(|p| (p, age / 1.2)),
                scatter,
                cover,
                stars: options.extras[17],
                flourish,
                aurora,
                time: if reduced { 0.0 } else { seconds },
                pulse: if reduced { 0.0 } else { pulse },
                burst,
                shoot: sky == 16 && !reduced,
                bubbles,
                moon_wanted: sky == 18,
                moon: None,
                rain: 0.0,
                sunset: 0.0,
            }
        });
        Some(View {
            words,
            lyric_position: position,
            previous,
            options,
            title: now.track.title.clone(),
            artist: now.track.artist.clone(),
            current,
            next,
            romanized,
            art: Some(now.art.clone().unwrap_or_else(sample_cover)),
            accent: now.art.as_ref().map_or_else(
                || word_color(options.color, 0, 1, seconds),
                |art| art.accent,
            ),
            position: now.position as f32,
            duration: now.track.duration as f32,
            progress,
            age,
            alpha,
            toast,
            seconds,
            world,
        })
    }
}

/// Moves a colour `amount` of the way to white.
fn lift(c: [f32; 3], amount: f32) -> [f32; 3] {
    c.map(|v| v + (1.0 - v) * amount)
}

/// The same hue at full brightness and at least 75% saturation.
fn vivid(c: [f32; 3]) -> [f32; 3] {
    let max = c[0].max(c[1]).max(c[2]);
    if max <= 0.0 {
        return [1.0; 3];
    }
    let min = c[0].min(c[1]).min(c[2]);
    if max - min < 0.04 {
        // Grey has no hue to saturate: a pale glow instead.
        return [0.85; 3];
    }
    let saturation = ((max - min) / max).max(0.75);
    let scaled = c.map(|v| v / max);
    let low = 1.0 - saturation;
    let span = (1.0 - min / max).max(1e-4);
    scaled.map(|v| low + (v - min / max) / span * saturation)
}

fn rgb(color: u32) -> [f32; 3] {
    [(color >> 16) & 255, (color >> 8) & 255, color & 255].map(|c| c as f32 / 255.0)
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |shift: u32| {
        let (x, y) = (((a >> shift) & 255) as f32, ((b >> shift) & 255) as f32);
        ((x + (y - x) * t).round() as u32) << shift
    };
    ch(16) | ch(8) | ch(0)
}

/// `h` in turns, full saturation, bright.
fn hue(h: f32) -> u32 {
    let h = h.rem_euclid(1.0) * 6.0;
    let x = 1.0 - (h % 2.0 - 1.0).abs();
    let (r, g, b) = match h as u32 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    let soft = |c: f32| ((0.55 + 0.45 * c) * 255.0) as u32;
    soft(r) << 16 | soft(g) << 8 | soft(b)
}

/// The colour of word `i` of `n`.
pub fn word_color(color: u8, i: usize, n: usize, seconds: f32) -> u32 {
    let (_, [a, b]) = COLORS[usize::from(color) % COLORS.len()];
    let t = if n > 1 {
        i as f32 / (n - 1) as f32
    } else {
        0.0
    };
    if color as usize == COLORS.len() - 1 {
        return hue(t * 0.6 + seconds * 0.05);
    }
    mix(a, b, t)
}

/// Rise: the line springs up from `px` below, overshoots a touch and
/// settles.
fn spring_rise(motion: u8, age: f32, px: f32) -> f32 {
    if motion != 1 {
        return 0.0;
    }
    px * (-age * 11.0).exp() * (age * 17.0).cos()
}

/// A word just sung hops up and back, `age` seconds after it lit.
fn motion_alpha(motion: u8, age: f32) -> f32 {
    match motion {
        0..=2 => (age / 0.25).min(1.0),
        _ => 1.0,
    }
}

/// Type: characters appear over a third of a second.
fn shown(motion: u8, text: &str, age: f32) -> String {
    if motion != 2 {
        return text.to_owned();
    }
    let count = text.chars().count();
    let n = ((age / 0.35).min(1.0) * count as f32).ceil() as usize;
    text.chars().take(n).collect()
}

fn argb(alpha: f32, rgb: u32) -> u32 {
    ((alpha.clamp(0.0, 1.0) * 255.0) as u32) << 24 | (rgb & 0xFF_FFFF)
}

/// The line in its colours, wrapped to `max`, filled as it's sung: words
/// already sung full, the rest at 40%. `centred` centres each row on `x`.
#[allow(clippy::too_many_arguments)]
fn line(
    canvas: &mut Canvas<'_>,
    view: &View,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    weight: Weight,
    alpha: f32,
    max: f32,
    centred: bool,
) {
    if kinetic::draw(canvas, view, x, y, size, weight, alpha, max, centred) {
        return;
    }
    // Line-timed lyrics: the whole line fills with the line's progress.
    let words: Vec<&str> = text.split_whitespace().collect();
    let space = canvas.system_width(" ", size, weight);
    let widths: Vec<f32> = words
        .iter()
        .map(|w| canvas.system_width(w, size, weight))
        .collect();
    let rows = kinetic::rows(canvas, widths.iter().copied(), space, max);
    let total = text.chars().count().max(1) as f32;
    let sung = if view.options.karaoke {
        view.progress * total
    } else {
        total
    };
    let mut seen = 0.0;
    for (r, &(start, width)) in rows.iter().enumerate() {
        let end = rows.get(r + 1).map_or(words.len(), |next| next.0);
        let mut cx = if centred { x - width / 2.0 } else { x };
        let cy = y + r as f32 * (size + 3.0);
        for i in start..end {
            let color = word_color(view.options.color, i, words.len(), view.seconds);
            let lit = if seen + 0.5 < sung { 1.0 } else { 0.4 };
            seen += words[i].chars().count() as f32 + 1.0;
            canvas.system_text(
                words[i],
                cx + 0.6,
                cy + 0.6,
                size,
                weight,
                argb(alpha * 0.45, 0),
            );
            canvas.system_text(words[i], cx, cy, size, weight, argb(alpha * lit, color));
            cx += widths[i] + space;
        }
    }
}

/// Rows `text` wraps to at `max` wide.
fn row_count(canvas: &Canvas<'_>, text: &str, size: f32, weight: Weight, max: f32) -> f32 {
    let space = canvas.system_width(" ", size, weight);
    kinetic::rows(
        canvas,
        text.split_whitespace()
            .map(|w| canvas.system_width(w, size, weight)),
        space,
        max,
    )
    .len() as f32
}

/// The sung line's size: half again the song details, times the Size option.
fn lyric_size(view: &View) -> f32 {
    LINE * 1.5 * view.options.scale()
}

fn line_width(canvas: &Canvas<'_>, text: &str, size: f32, weight: Weight) -> f32 {
    canvas.system_width(text, size, weight)
}

const LINE: f32 = 8.0;
/// The sung line: Barlow Semi Condensed ExtraBold, the face of the rest of
/// Bob Client's interface, larger than the song details around it.
const LYRIC: Weight = Weight::Label;
/// The card's widest line, before it wraps.
const CARD_MAX: f32 = 220.0;

/// `text` cut to `max` wide, with an ellipsis.
fn fit(canvas: &Canvas<'_>, text: &str, size: f32, weight: Weight, max: f32) -> String {
    if canvas.system_width(text, size, weight) <= max {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let cut = |n: usize| chars[..n].iter().collect::<String>().trim_end().to_owned() + "…";
    let (mut lo, mut hi) = (0, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if canvas.system_width(&cut(mid), size, weight) <= max {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    cut(lo)
}

/// The Lyrics card's content size at scale 1 (its HUD card scale applies
/// on top): the song with its cover and seek bar, then the lines.
fn content_size(canvas: &Canvas<'_>, view: &View) -> (f32, f32) {
    let size = lyric_size(view);
    let w = [
        line_width(canvas, &view.title, LINE, Weight::Body),
        line_width(canvas, &view.current, size, LYRIC),
        view.next
            .as_deref()
            .map_or(0.0, |s| line_width(canvas, s, LINE, Weight::Regular)),
    ]
    .into_iter()
    .fold(140.0f32, f32::max)
    .min(CARD_MAX)
    .ceil();
    let rows = row_count(canvas, &view.current, size, LYRIC, w);
    let h = 26.0
        + kinetic::height(view, size, rows)
        + if view.options.next_line {
            LINE + 2.0
        } else {
            0.0
        }
        + if view.romanized.is_some() {
            LINE + 2.0
        } else {
            0.0
        };
    (w, h)
}
fn cover_side(options: Options) -> f32 {
    [16.0, 24.0, 32.0, 48.0, 64.0][options.extras[4] as usize]
}
fn cover_gap(options: Options) -> f32 {
    f32::from(options.extras[5]) * 4.0
}
pub fn card_size(canvas: &Canvas<'_>, view: Option<&View>) -> (f32, f32) {
    let Some(view) = view else {
        return (140.0, 42.0);
    };
    let (w, h) = content_size(canvas, view);
    let side = cover_side(view.options);
    let gap = cover_gap(view.options);
    match view.options.extras[3] {
        0 | 1 => (w + side + gap, h.max(side)),
        2 | 3 => (w.max(side), h + side + gap),
        _ => (w, h),
    }
}

/// Independent anchor stays in screen coordinates while the lyrics card moves.
pub fn detached_bounds(options: Options, layout: crate::ui::Layout) -> [f32; 4] {
    let side = cover_side(options);
    let x = (options.art_anchor[0] * layout.width).min((layout.width - side).max(0.0));
    let y = (options.art_anchor[1] * layout.height).min((layout.height - side).max(0.0));
    [x, y, x + side, y + side]
}

fn draw_cover(canvas: &mut Canvas<'_>, view: &View, rect: [f32; 4]) {
    let Some(art) = view.art.as_ref() else { return };
    let a = view.alpha * f32::from(view.options.extras[6] + 1) / 5.0;
    if view.options.extras[8] != 0 {
        canvas.art(
            crate::art::Image::Poster(8, [744, 0, 84, 84]),
            [rect[0] - 1.5, rect[1] - 1.5, rect[2] + 1.5, rect[3] + 1.5],
            a,
        );
    }
    let (key, png) = crate::now_playing::covers::select(
        art,
        view.options.extras[1],
        view.options.extras[2],
        view.options.extras[7],
    );
    canvas.icon_faded(
        key,
        png,
        [rect[0], rect[1], rect[2] - rect[0], rect[3] - rect[1]],
        a,
    );
}

fn song_line(view: &View) -> String {
    if view.artist.is_empty() {
        format!("♪ {}", view.title)
    } else {
        format!("♪ {} · {}", view.title, view.artist)
    }
}

/// The card's contents from (x, y): the cover, title, artist and time, a
/// seek bar in the cover's colour, then the line, its reading and the
/// next line.
pub fn draw_card(canvas: &mut Canvas<'_>, view: Option<&View>, x: f32, y: f32, muted: u32) {
    let Some(view) = view else {
        let art = sample_cover();
        canvas.icon(art.key, &art.png, [x, y, 24.0, 24.0]);
        canvas.system_text(
            "Nothing playing",
            x + 30.0,
            y,
            LINE,
            Weight::Semibold,
            muted,
        );
        canvas.system_text("Preview", x + 30.0, y + 12.0, LINE, Weight::Regular, muted);
        return;
    };
    let (w, h) = content_size(canvas, view);
    let side = cover_side(view.options);
    let gap = cover_gap(view.options);
    let placement = view.options.extras[3];
    let (tx, ty) = match placement {
        0 => (x + side + gap, y),
        2 => (x, y + side + gap),
        _ => (x, y),
    };
    let cover = match placement {
        0 => Some([x, y, x + side, y + side]),
        1 => Some([x + w + gap, y, x + w + gap + side, y + side]),
        2 => Some([x + (w - side) / 2.0, y, x + (w + side) / 2.0, y + side]),
        3 => Some([
            x + (w - side) / 2.0,
            y + h + gap,
            x + (w + side) / 2.0,
            y + h + gap + side,
        ]),
        4 => Some([x + w - side, y, x + w, y + side]),
        _ => None,
    };
    if placement == 6
        && let Some(art) = view.art.as_ref()
    {
        canvas.icon_faded(
            art.key.wrapping_add(0xA11B_0000),
            &art.variants.ambient,
            [x, y, w, h],
            view.alpha * 0.16 * f32::from(view.options.extras[6] + 1) / 5.0,
        );
    }
    if let Some(rect) = cover {
        draw_cover(canvas, view, rect);
    }
    if placement == 5 {
        let (scale, shift, warp) = (canvas.scale, canvas.shift, canvas.warp);
        canvas.scale = 1.0;
        canvas.shift = [0.0; 2];
        canvas.warp = None;
        draw_cover(canvas, view, detached_bounds(view.options, canvas.layout));
        canvas.scale = scale;
        canvas.shift = shift;
        canvas.warp = warp;
    }
    let a = view.alpha;
    let title_room = if placement == 4 { w - side - gap } else { w };
    let title = fit(canvas, &view.title, LINE, Weight::Semibold, title_room);
    let artist = fit(
        canvas,
        &view.artist,
        LINE,
        Weight::Regular,
        title_room * 0.65,
    );
    canvas.system_text(&title, tx, ty, LINE, Weight::Body, argb(a, 0xF4E9D6));
    canvas.system_text(
        &artist,
        tx,
        ty + 10.0,
        LINE,
        Weight::Regular,
        argb(a * 0.6, 0xF4E9D6),
    );
    // A hairline of the song's progress instead of a clock.
    if view.duration > 0.0 && placement != 4 {
        let done = (view.position / view.duration).clamp(0.0, 1.0);
        canvas.rect(tx, ty + 20.0, tx + w, ty + 21.0, argb(a * 0.18, 0xF4E9D6));
        canvas.rect(
            tx,
            ty + 20.0,
            tx + w * done,
            ty + 21.0,
            argb(a * 0.7, view.accent),
        );
    }
    let size = lyric_size(view);
    let ly = ty + 26.0;
    let text = match view.current.as_str() {
        "" => "…",
        // The interface faces have no note glyph: an instrumental reads as dots.
        "♪" => "· · ·",
        current => current,
    };
    line(canvas, view, text, tx, ly, size, LYRIC, a, w, false);
    let rows = row_count(canvas, &view.current, size, LYRIC, w);
    let mut ny = ly + kinetic::height(view, size, rows);
    if let Some(reading) = view.romanized.as_deref().filter(|s| !s.is_empty()) {
        canvas.system_text(
            reading,
            tx,
            ny,
            LINE,
            Weight::Regular,
            argb(a * 0.65, view.accent),
        );
        ny += LINE + 2.0;
    }
    if view.options.next_line
        && let Some(next) = view.next.as_ref()
    {
        let next = fit(canvas, next, LINE, Weight::Regular, w);
        canvas.system_text(
            &next,
            tx,
            ny,
            LINE,
            Weight::Regular,
            argb(a * 0.4, 0xF4E9D6),
        );
    }
}

/// No live track is invented: this only keeps the configured cover layout
/// available while the system reports no media.
pub fn idle() -> Now {
    Now {
        track: crate::now_playing::Track {
            title: "Nothing playing".into(),
            artist: String::new(),
            album: String::new(),
            duration: 0.0,
            app: "Idle".into(),
        },
        position: 0.0,
        playing: false,
        lyrics: Lyrics::Missing,
        art: Some(sample_cover()),
    }
}

/// Subtitle style and the song note, centred on the screen.
pub fn draw_overlay(canvas: &mut Canvas<'_>, view: &View) {
    let (w, h) = (canvas.layout.width, canvas.layout.height);
    if view.toast > 0.0 {
        let text = song_line(view);
        let tw = canvas.system_width(&text, LINE, Weight::Semibold);
        let (x0, y0) = ((w - tw) / 2.0 - 6.0, 6.0);
        canvas.rect(
            x0,
            y0,
            x0 + tw + 12.0,
            y0 + LINE + 6.0,
            argb(view.toast * 0.55, 0),
        );
        canvas.system_text(
            &text,
            x0 + 6.0,
            y0 + 3.0,
            LINE,
            Weight::Semibold,
            argb(view.toast, 0xFFFFFF),
        );
    }
    if view.options.style != 2 || view.current.is_empty() {
        return;
    }
    let size = lyric_size(view) * 1.15;
    let current = if view.current == "♪" {
        "· · ·"
    } else {
        view.current.as_str()
    };
    let text = shown(view.options.motion, current, view.age);
    let fade = motion_alpha(view.options.motion, view.age);
    let rise = spring_rise(view.options.motion, view.age, 5.0);
    let row = |shown: bool| if shown { LINE + 2.0 } else { 0.0 };
    // Captions wrap at two thirds of the screen, centred row by row.
    let max = (w * 0.66).min(360.0);
    let rows = row_count(canvas, current, size, LYRIC, max);
    let block = kinetic::height(view, size, rows);
    // Above the hotbar, health and the action bar; reserved rows keep the
    // line from jumping when the next line or a reading comes and goes.
    let base = h - 70.0 - block - row(view.options.next_line) - row(view.romanized.is_some());
    // The plate spans the widest of the line and the next one under it.
    let next_width = view
        .next
        .as_deref()
        .filter(|_| view.options.next_line)
        .map_or(0.0, |n| canvas.system_width(n, LINE, Weight::Regular));
    let tw = canvas
        .system_width(current, size, LYRIC)
        .min(max)
        .max(next_width);
    // A soft plate so the line reads over bright sky and water.
    let below = row(view.romanized.as_deref().is_some_and(|r| !r.is_empty()))
        + row(view.options.next_line && view.next.is_some());
    let (px, py) = ((w - tw) / 2.0 - 8.0, base - 4.0);
    canvas.rect(
        px,
        py,
        px + tw + 16.0,
        py + block + below + 6.0,
        argb(view.alpha * fade * 0.42, 0x0E0E10),
    );
    line(
        canvas,
        view,
        &text,
        w / 2.0,
        base + rise,
        size,
        LYRIC,
        view.alpha * fade,
        max,
        true,
    );
    let mut ny = base + block;
    if let Some(reading) = view.romanized.as_deref().filter(|r| !r.is_empty()) {
        let rw = canvas.system_width(reading, LINE, Weight::Regular);
        let color = word_color(view.options.color, 0, 1, view.seconds);
        canvas.system_text(
            reading,
            (w - rw) / 2.0,
            ny,
            LINE,
            Weight::Regular,
            argb(view.alpha * fade * 0.75, color),
        );
        ny += LINE + 2.0;
    }
    if view.options.next_line
        && let Some(next) = &view.next
    {
        let nw = canvas.system_width(next, LINE, Weight::Regular);
        canvas.system_text(
            next,
            (w - nw) / 2.0,
            ny,
            LINE,
            Weight::Regular,
            argb(view.alpha * 0.45, 0xFFFFFF),
        );
    }
}

/// The sample song's cover (the owner's art), loaded once.
static SAMPLE: std::sync::OnceLock<std::sync::Arc<Art>> = std::sync::OnceLock::new();
pub fn prewarm() {
    let _ = std::thread::Builder::new()
        .name("sample-cover".into())
        .spawn(|| {
            if let Some(art) = crate::now_playing::covers::prepare(
                include_bytes!("../art/sample-cover.png"),
                "Floating Stone",
            ) {
                let _ = SAMPLE.set(std::sync::Arc::new(art));
            }
        });
}
pub fn sample_cover() -> std::sync::Arc<Art> {
    SAMPLE.get().cloned().unwrap_or_else(|| {
        static RAW: std::sync::OnceLock<std::sync::Arc<Art>> = std::sync::OnceLock::new();
        RAW.get_or_init(|| {
            std::sync::Arc::new(Art {
                key: 0xB0B5_C0FE,
                png: include_bytes!("../art/sample-cover.png").to_vec(),
                accent: 0x5478FF,
                variants: Default::default(),
            })
        })
        .clone()
    })
}
pub fn preview_time() -> f64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64() % 16.0
}

/// A sample song for captures and the HUD editor.
pub fn sample(seconds: f64) -> Now {
    use crate::now_playing::{Line, Track};
    let lines = [
        "Under a sky of floating stone",
        "we build the bridge one block at a time",
        "",
        "and every beat is a step toward home",
    ];
    Now {
        track: Track {
            title: "Floating Stone".into(),
            artist: "Bob Client".into(),
            album: String::new(),
            duration: 200.0,
            app: "Sample".into(),
        },
        position: seconds,
        playing: true,
        art: Some(sample_cover()),
        lyrics: Lyrics::Ready(std::sync::Arc::new(
            lines
                .iter()
                .enumerate()
                .map(|(i, t)| Line {
                    start: i as f64 * 4.0,
                    text: (*t).to_owned(),
                    romanized: String::new(),
                    words: {
                        let line = Line {
                            start: i as f64 * 4.0,
                            text: (*t).to_owned(),
                            romanized: String::new(),
                            words: Vec::new(),
                            ..Default::default()
                        };
                        crate::now_playing::timing::estimated(&line, (i + 1) as f64 * 4.0)
                    },
                    // A small duet: two voices, then the chorus line together,
                    // so the preview shows Duet colours and Chorus stage.
                    singer: [1, 2, 0, 3][i],
                    chorus: i == 3,
                })
                .collect(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vivid_keeps_hue_and_saturates() {
        let blue = vivid([0.2, 0.4, 0.9]);
        assert!((blue[2] - 1.0).abs() < 1e-5 && blue[0] < blue[1] && blue[1] < blue[2]);
        let pale = vivid([0.6, 0.7, 0.8]);
        assert!((pale[0] - 0.25).abs() < 1e-4 && (pale[2] - 1.0).abs() < 1e-5);
        assert_eq!(vivid([0.5; 3]), [0.85; 3]);
        assert!(vivid([0.0; 3]).iter().all(|v| v.is_finite()));
    }
    use std::time::Duration;

    #[test]
    fn timing_nudge_is_track_scoped_and_positive_means_later() {
        let at = Instant::now();
        let song = sample(1.0);
        let mut display = Display::default();
        let mut options = Options {
            style: 1,
            ..Options::default()
        };
        display.view(&song, options, 0.0, None, at).unwrap();
        options.offset = 2;
        assert_eq!(
            display
                .view(&song, options, 0.0, None, at)
                .unwrap()
                .lyric_position,
            0.5
        );
        let mut next = song.clone();
        next.track.title = "A different track".into();
        assert_eq!(
            display
                .view(&next, options, 0.0, None, at)
                .unwrap()
                .lyric_position,
            1.0
        );
    }

    #[test]
    fn sky_effects_default_off_and_reset_once_then_keep_choices() {
        assert!(Options::default().extras[14..=19].iter().all(|&v| v == 0));
        // Old saves (no sky_defaults) had every effect on: they reset.
        let old = json!({"lyrics_sky_cover": 1, "lyrics_sky_stars": 2, "lyrics_sky_chorus": 1});
        assert!(
            Options::parse(Some(&old)).extras[14..=19]
                .iter()
                .all(|&v| v == 0)
        );
        // Choices made after the reset are kept.
        for cover in 0..=3 {
            let mut options = Options::default();
            options.extras[14] = cover;
            assert_eq!(Options::parse(Some(&options.to_json())).extras[14], cover);
        }
    }

    #[test]
    fn options_round_trip_and_reject_bad_values() {
        let options = Options {
            style: 3,
            size: 2,
            color: 6,
            opacity: 1,
            motion: 2,
            combat: 1,
            next_line: false,
            karaoke: false,
            toast: false,
            romanize: false,
            lobbies_only: true,
            offset: -3,
            ..Options::default()
        };
        assert_eq!(Options::parse(Some(&options.to_json())), options);
        let bad = json!({"style": 9, "offset": 40, "size": "big"});
        assert_eq!(Options::parse(Some(&bad)), Options::default());
        assert_eq!(options.offset_label(), "-0.75 s");
    }

    #[test]
    fn the_view_follows_the_song_and_fights_dim_it() {
        let mut display = Display::default();
        let at = Instant::now();
        let options = Options {
            style: 2,
            ..Options::default()
        };
        let view = display.view(&sample(5.0), options, 30.0, None, at).unwrap();
        assert_eq!(view.current, "we build the bridge one block at a time");
        assert!((view.progress - 0.25).abs() < 1e-4);
        assert_eq!(
            view.next.as_deref(),
            None,
            "the gap after it is not a next line"
        );
        let calm = view.alpha;
        let hit = display
            .view(&sample(5.0), options, 30.0, Some(0.5), at)
            .unwrap();
        assert!((hit.alpha - calm * 0.3).abs() < 1e-4);
        let hide = Options {
            combat: 1,
            ..options
        };
        assert_eq!(
            display
                .view(&sample(5.0), hide, 30.0, Some(0.5), at)
                .unwrap()
                .alpha,
            0.0
        );
        let gap = display
            .view(
                &sample(9.0),
                options,
                30.0,
                None,
                at + Duration::from_secs(4),
            )
            .unwrap();
        assert_eq!(gap.current, "♪");
        assert_eq!(gap.age, 0.0, "a new line restarts its motion");
        // Hiding fades it over a quarter second, then nothing shows.
        let later = at + Duration::from_secs(4);
        display.set_hidden(true);
        let half = display
            .view(
                &sample(9.0),
                options,
                30.0,
                None,
                later + Duration::from_millis(100),
            )
            .unwrap();
        assert!(half.alpha > 0.0 && half.alpha < calm);
        let step = |display: &mut Display, ms: u64| {
            display.view(
                &sample(9.0 + ms as f64 / 1000.0),
                options,
                30.0,
                None,
                later + Duration::from_millis(ms),
            )
        };
        assert!(step(&mut display, 200).is_some(), "still fading");
        assert!(step(&mut display, 300).is_none());
        display.set_hidden(false);
        let back = step(&mut display, 400).unwrap();
        assert!(back.alpha > 0.0);
        assert!(back.romanized.is_none(), "the sample has no readings");
        assert_eq!((back.duration, back.art.is_some()), (200.0, true));
    }

    #[test]
    fn rise_springs_back_and_settles() {
        assert_eq!(spring_rise(0, 0.0, 4.0), 0.0);
        assert_eq!(spring_rise(1, 0.0, 4.0), 4.0);
        assert!(spring_rise(1, 0.15, 4.0) < 0.0, "it overshoots");
        assert!(spring_rise(1, 0.6, 4.0).abs() < 0.01, "and settles");
    }

    #[test]
    fn sky_words_follow_the_absolute_word_clock() {
        use crate::now_playing::timing::Word;
        let words: Vec<Word> = ["one ", "block ", "at ", "a ", "time"]
            .iter()
            .enumerate()
            .map(|(i, t)| Word {
                text: (*t).to_owned(),
                start: 10.0 + i as f64 * 0.5,
                end: 10.5 + i as f64 * 0.5,
            })
            .collect();
        // Same position, same pose: seeks and dropped frames land identically.
        for preset in 0..19 {
            assert_eq!(
                sky_words(preset, &words, 11.1, 3.0, 0, true, false, Voice::default()),
                sky_words(preset, &words, 11.1, 3.0, 0, true, false, Voice::default())
            );
        }
        let fall = sky_words(7, &words, 10.6, 0.0, 0, true, false, Voice::default());
        assert_eq!(fall[0].text, "one");
        assert!(fall[0].alpha > 0.5, "sung words have landed");
        assert_eq!(fall[4].alpha, 0.0, "words far from their time stay hidden");
        // Reduce motion: no movement, only sung/unsung contrast.
        for preset in 1..19 {
            for w in sky_words(preset, &words, 11.1, 3.0, 0, true, true, Voice::default()) {
                assert_eq!(
                    (w.dx, w.dy, w.depth, w.scale, w.spin),
                    (0.0, 0.0, 0.0, 1.0, 0.0)
                );
            }
        }
        let karaoke = sky_words(1, &words, 10.6, 0.0, 0, true, true, Voice::default());
        assert!(karaoke[0].alpha > karaoke[4].alpha);
    }

    #[test]
    fn sky_lines_hang_where_you_looked_when_the_song_began() {
        let mut display = Display::default();
        let at = Instant::now();
        let options = Options {
            style: 3,
            ..Options::default()
        };
        let first = display
            .view(&sample(1.0), options, 120.0, None, at)
            .unwrap();
        let later = display
            .view(
                &sample(6.0),
                options,
                -40.0,
                None,
                at + Duration::from_secs(5),
            )
            .unwrap();
        assert_eq!(first.world.unwrap().yaw, 120.0);
        assert_eq!(later.world.unwrap().yaw, 120.0);
        assert_eq!(word_color(0, 0, 3, 0.0), 0xFFFFFF);
        assert_eq!(word_color(1, 2, 3, 0.0), 0x7CD84C);
    }
}
