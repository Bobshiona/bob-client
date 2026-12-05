//! Lyrics: the Now Playing song's synced lines, drawn in one of several
//! styles. Card and Subtitle sit on the HUD; Sky hangs the line far off in
//! the sky like the sun, and Clouds drifts it along the cloud layer, both
//! behind the world, so terrain and players cover them. Fights dim or hide
//! them; nothing here reads the world or other players.
use std::time::Instant;

use serde_json::{Value, json};

use crate::now_playing::{Art, Lyrics, Now, line_at};
use crate::sysfont::Weight;
use crate::ui::Canvas;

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
/// While you fight (a hit landed or taken in the last few seconds).
pub const COMBAT: [&str; 3] = ["Dim", "Hide", "Keep"];
/// Sync nudges, in quarter seconds.
pub const OFFSET_RANGE: i8 = 8;
/// How long after a hit lyrics stay dimmed or hidden.
pub const FIGHT_SECONDS: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    pub style: u8,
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
        json!({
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
        })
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
    let next = |value: u8, len: usize| (value + 1) % len as u8;
    match id {
        "lyrics" => options.style = next(options.style, STYLES.len()),
        "lyrics_size" => options.size = next(options.size, SIZES.len()),
        "lyrics_color" => options.color = next(options.color, COLORS.len()),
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
}

/// This frame's lyric, worked out once and drawn by whichever style is on.
#[derive(Clone, Debug)]
pub struct View {
    pub options: Options,
    pub title: String,
    pub artist: String,
    pub current: String,
    pub next: Option<String>,
    /// The romanized row: `Some` while the song has readings and they're
    /// wanted (empty on a line without one, so the layout holds still).
    pub romanized: Option<String>,
    /// The current line's length in seconds.
    pub span: f32,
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
}

impl Display {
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
        let key = format!("{}\u{1}{}", now.track.artist, now.track.title);
        if key != self.song {
            self.song = key;
            self.song_at = Some(at);
            self.line = None;
            // Sky lines hang where you were looking when the song began.
            self.anchor = yaw;
        }
        let position = now.position + f64::from(options.offset) / 4.0;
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
        let (romanized, span) = match (&now.lyrics, index) {
            (Lyrics::Ready(lines), Some(i)) => {
                let line = &lines[i];
                let end = lines.get(i + 1).map_or(line.start + 4.0, |n| n.start);
                let any = options.romanize && lines.iter().any(|l| !l.romanized.is_empty());
                let reading = Some(line.romanized.clone())
                    .filter(|r| *r != line.text)
                    .unwrap_or_default();
                (any.then_some(reading), (end - line.start).max(0.1) as f32)
            }
            _ => (None, 4.0),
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
        let world = (options.style >= 3 && !current.is_empty()).then(|| {
            let (elevation, yaw) = if options.style == 3 {
                (24.0, self.anchor)
            } else {
                // Clouds: high up, drifting slowly across the sky.
                (40.0, self.anchor + (seconds * 1.5) % 360.0)
            };
            let fade = motion_alpha(options.motion, age);
            WorldLine {
                text: shown(options.motion, &current, age).replace('♪', "~ ~ ~"),
                next: next.clone().filter(|_| options.next_line),
                yaw,
                elevation,
                scale: 0.18 * options.scale() * if options.style == 4 { 1.4 } else { 1.0 },
                color: rgb(word_color(options.color, 0, 1, seconds)),
                alpha: alpha * fade,
            }
        });
        Some(View {
            options,
            title: now.track.title.clone(),
            artist: now.track.artist.clone(),
            current,
            next,
            romanized,
            span,
            art: now.art.clone(),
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
fn word_pop(age: f32) -> f32 {
    if !(0.0..0.3).contains(&age) {
        return 0.0;
    }
    1.6 * (std::f32::consts::PI * age / 0.3).sin()
}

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

/// The line in its colours, filled left to right as it's sung: words
/// already sung full, the rest at a third.
fn line(
    canvas: &mut Canvas<'_>,
    view: &View,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    weight: Weight,
    alpha: f32,
) {
    let words: Vec<&str> = text.split(' ').collect();
    let total = text.chars().count().max(1) as f32;
    let sung = if view.options.karaoke {
        view.progress * total
    } else {
        total
    };
    let mut cx = x;
    let mut seen = 0.0;
    for (i, word) in words.iter().enumerate() {
        let piece = if i + 1 < words.len() {
            format!("{word} ")
        } else {
            (*word).to_owned()
        };
        let color = word_color(view.options.color, i, words.len(), view.seconds);
        let pop = if view.options.karaoke && view.options.motion != 3 {
            word_pop((view.progress - (seen + 0.5) / total) * view.span)
        } else {
            0.0
        };
        let y = y - pop;
        let lit = if seen + 0.5 < sung { 1.0 } else { 0.38 };
        seen += piece.chars().count() as f32;
        // A soft shadow keeps it readable over bright sky.
        canvas.system_text(
            &piece,
            cx + 0.5,
            y + 0.5,
            size,
            weight,
            argb(alpha * 0.45, 0),
        );
        cx += canvas.system_text(&piece, cx, y, size, weight, argb(alpha * lit, color));
    }
}

fn line_width(canvas: &Canvas<'_>, text: &str, size: f32, weight: Weight) -> f32 {
    canvas.system_width(text, size, weight)
}

const LINE: f32 = 8.0;

/// The cover's side on the card.
const COVER: f32 = 22.0;

fn clock(seconds: f32) -> String {
    let s = seconds.max(0.0) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

fn times(view: &View) -> String {
    if view.duration > 0.0 {
        format!("{} / {}", clock(view.position), clock(view.duration))
    } else {
        clock(view.position)
    }
}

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
pub fn card_size(canvas: &Canvas<'_>, view: Option<&View>) -> (f32, f32) {
    let Some(view) = view else {
        return (150.0, 3.0 * LINE + 6.0);
    };
    let size = LINE * 1.25 * view.options.scale();
    let head = COVER + 5.0;
    let w = [
        head + line_width(canvas, &view.title, LINE, Weight::Semibold),
        head + line_width(canvas, &view.artist, LINE, Weight::Regular)
            + 8.0
            + line_width(canvas, &times(view), LINE, Weight::Regular),
        line_width(canvas, &view.current, size, Weight::Semibold),
        view.next
            .as_deref()
            .map_or(0.0, |n| line_width(canvas, n, LINE, Weight::Regular)),
        view.romanized
            .as_deref()
            .map_or(0.0, |r| line_width(canvas, r, LINE, Weight::Regular)),
    ]
    .into_iter()
    .fold(140.0f32, f32::max);
    let row = |shown: bool| if shown { LINE + 2.0 } else { 0.0 };
    let rows = COVER + 8.0 + size + row(view.options.next_line) + row(view.romanized.is_some());
    (w.min(320.0).ceil(), rows)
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
        canvas.system_text("♪ Lyrics", x, y, LINE, Weight::Semibold, muted);
        canvas.system_text(
            "Play a song on your Mac",
            x,
            y + LINE + 2.0,
            LINE,
            Weight::Regular,
            muted,
        );
        return;
    };
    let a = view.alpha;
    let (w, _) = card_size(canvas, Some(view));
    let cover = [x, y, COVER, COVER];
    let drawn = view
        .art
        .as_ref()
        .is_some_and(|art| canvas.icon_faded(art.key, &art.png, cover, a));
    if !drawn {
        // A plate with a note until the cover arrives.
        canvas.rect(
            x,
            y,
            x + COVER,
            y + COVER,
            argb(a * 0.6, mix(view.accent, 0, 0.7)),
        );
        let nw = canvas.system_width("♪", LINE, Weight::Semibold);
        canvas.system_text(
            "♪",
            x + (COVER - nw) / 2.0,
            y + (COVER - LINE) / 2.0,
            LINE,
            Weight::Semibold,
            argb(a, view.accent),
        );
    }
    let tx = x + COVER + 5.0;
    let time = times(view);
    let tw = canvas.system_width(&time, LINE, Weight::Regular);
    let title = fit(canvas, &view.title, LINE, Weight::Semibold, x + w - tx);
    canvas.system_text(
        &title,
        tx,
        y + 1.0,
        LINE,
        Weight::Semibold,
        argb(a, 0xFFFFFF),
    );
    let artist = fit(
        canvas,
        &view.artist,
        LINE,
        Weight::Regular,
        x + w - tx - tw - 8.0,
    );
    let ay = y + LINE + 4.0;
    canvas.system_text(
        &artist,
        tx,
        ay,
        LINE,
        Weight::Regular,
        argb(a * 0.6, 0xFFFFFF),
    );
    canvas.system_text(
        &time,
        x + w - tw,
        ay,
        LINE,
        Weight::Regular,
        argb(a * 0.6, 0xFFFFFF),
    );
    // The seek bar.
    let by = y + COVER + 3.0;
    canvas.rect(x, by, x + w, by + 2.0, argb(a * 0.18, 0xFFFFFF));
    if view.duration > 0.0 {
        let t = (view.position / view.duration).clamp(0.0, 1.0);
        canvas.rect(x, by, x + w * t, by + 2.0, argb(a, view.accent));
    }
    let ly = y + COVER + 8.0;
    let size = LINE * 1.25 * view.options.scale();
    let rise = spring_rise(view.options.motion, view.age, 4.0);
    let fade = motion_alpha(view.options.motion, view.age);
    let text = if view.current.is_empty() {
        "…".to_owned()
    } else {
        shown(view.options.motion, &view.current, view.age)
    };
    line(
        canvas,
        view,
        &text,
        x,
        ly + rise,
        size,
        Weight::Semibold,
        a * fade,
    );
    let mut ny = ly + size + 2.0;
    if let Some(reading) = &view.romanized {
        let color = word_color(view.options.color, 0, 1, view.seconds);
        canvas.system_text(
            reading,
            x,
            ny,
            LINE,
            Weight::Regular,
            argb(a * fade * 0.75, color),
        );
        ny += LINE + 2.0;
    }
    if view.options.next_line
        && let Some(next) = &view.next
    {
        canvas.system_text(next, x, ny, LINE, Weight::Regular, argb(a * 0.45, 0xFFFFFF));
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
    let size = LINE * 1.25 * view.options.scale();
    let text = shown(view.options.motion, &view.current, view.age);
    let fade = motion_alpha(view.options.motion, view.age);
    let rise = spring_rise(view.options.motion, view.age, 5.0);
    let row = |shown: bool| if shown { LINE + 2.0 } else { 0.0 };
    // Above the hotbar, health and the action bar; reserved rows keep the
    // line from jumping when the next line or a reading comes and goes.
    let base = h - 72.0 - size - row(view.options.next_line) - row(view.romanized.is_some());
    let tw = canvas.system_width(&view.current, size, Weight::Semibold);
    // A soft plate so the line reads over bright sky and water.
    let below = row(view.romanized.as_deref().is_some_and(|r| !r.is_empty()))
        + row(view.options.next_line && view.next.is_some());
    let (px, py) = ((w - tw) / 2.0 - 6.0, base - 3.0);
    canvas.rect(
        px,
        py,
        px + tw + 12.0,
        py + size + below + 6.0,
        argb(view.alpha * fade * 0.35, 0),
    );
    line(
        canvas,
        view,
        &text,
        (w - tw) / 2.0,
        base + rise,
        size,
        Weight::Semibold,
        view.alpha * fade,
    );
    let mut ny = base + size + 2.0;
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

/// The sample song's cover: a cobalt-to-red screen-print gradient, made
/// once.
fn sample_cover() -> std::sync::Arc<Art> {
    static COVER: std::sync::OnceLock<std::sync::Arc<Art>> = std::sync::OnceLock::new();
    COVER
        .get_or_init(|| {
            let mut rgb = Vec::with_capacity(32 * 32 * 3);
            for y in 0..32u32 {
                for x in 0..32u32 {
                    let t = (x + y) as f32 / 62.0;
                    let c = mix(0x2E4BD8, 0xE8452C, t);
                    rgb.extend([(c >> 16) as u8, (c >> 8) as u8, c as u8]);
                }
            }
            let mut png_bytes = Vec::new();
            {
                let mut encoder = png::Encoder::new(&mut png_bytes, 32, 32);
                encoder.set_color(png::ColorType::Rgb);
                encoder.set_depth(png::BitDepth::Eight);
                if let Ok(mut writer) = encoder.write_header() {
                    let _ = writer.write_image_data(&rgb);
                }
            }
            let accent = crate::now_playing::accent(&png_bytes).unwrap_or(0xE8452C);
            std::sync::Arc::new(Art {
                key: 0xB0B5_C0FE,
                png: png_bytes,
                accent,
            })
        })
        .clone()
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
                })
                .collect(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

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
        assert_eq!(clock(83.7), "1:23");
    }

    #[test]
    fn rise_springs_back_and_sung_words_hop_once() {
        assert_eq!(spring_rise(0, 0.0, 4.0), 0.0);
        assert_eq!(spring_rise(1, 0.0, 4.0), 4.0);
        assert!(spring_rise(1, 0.15, 4.0) < 0.0, "it overshoots");
        assert!(spring_rise(1, 0.6, 4.0).abs() < 0.01, "and settles");
        assert_eq!(word_pop(-0.1), 0.0);
        assert!((word_pop(0.15) - 1.6).abs() < 1e-4);
        assert_eq!(word_pop(0.4), 0.0);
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
