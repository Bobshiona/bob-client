//! HUD mods drawn as translucent graphite cards (no blur, so the world
//! reads through and they cost nothing extra): keystrokes, CPS, FPS,
//! armour, potion effects, coordinates and ping. The HUD editor marks each
//! card with cobalt corner brackets. Each card's placement comes from
//! `Settings`; drawing returns the card rectangles for the HUD editor.
use crate::{
    art::{Image, Skin, Slice, Theme},
    settings::{Hud, HudKind, Settings},
    style,
    sysfont::Weight,
    terrain::Registry,
    ui::Canvas,
};
use horizon_physics_189::player::Keys;
use horizon_protocol_47::nbt::Item;

/// What the HUD mods show this frame.
pub struct ModFrame<'a> {
    pub settings: &'a Settings,
    pub keys: Keys,
    /// Left and right mouse buttons held.
    pub buttons: [bool; 2],
    pub cps: [u32; 2],
    pub fps: Option<u32>,
    /// Smoothed CPU work per frame in milliseconds, without display waits.
    pub frame_ms: Option<f32>,
    /// Helmet, chestplate, leggings, boots.
    pub armor: &'a [Option<Item>; 4],
    /// Effect, amplifier and remaining ticks.
    pub potions: &'a [(u8, i8, i32)],
    pub position: [f64; 3],
    pub yaw: f32,
    pub ping: Option<i32>,
    /// Local seconds since midnight, for the clock.
    pub clock: Option<u32>,
    /// The player's 36 inventory slots: the main 27, then the hotbar.
    pub inventory: &'a [Option<Item>],
    pub held: Option<&'a Item>,
    pub food: i32,
    pub saturation: f32,
    /// `host` or `host:port` of the server.
    pub server: &'a str,
    /// The highest selected resource pack's name, or "Default".
    pub pack: &'a str,
    /// The game's resident memory in bytes.
    pub memory: Option<u64>,
    /// The world's time of day in ticks.
    pub time_of_day: i64,
    /// Combo Counter's landed hits in a row.
    pub combo: u32,
    /// Bridge Trainer and its pace (0 is Auto), when its mode shows the
    /// graph.
    pub bridge: Option<(&'a crate::bridge::Trainer, f32)>,
    /// This frame's lyric, when a song with lyrics is playing.
    pub lyrics: Option<&'a crate::lyrics::View>,
    /// Cooldowns: what is cooling down and the seconds left.
    pub cooldowns: &'a [(&'static str, f32)],
    /// Stopwatch: seconds so far and whether it runs; `None` before a start.
    pub stopwatch: Option<(f32, bool)>,
    /// Seconds since the game opened.
    pub playtime: u64,
}

/// What a counter row counts: an item id and, for potions, which kind.
#[derive(Clone, Copy)]
struct Counted {
    id: i16,
    /// `damage & 15` must equal this (`PotionHelper`'s potion kinds).
    kind: Option<i16>,
    /// The item drawn beside the count.
    shown: i16,
    damage: i16,
}

const fn counted(id: i16, damage: i16) -> Counted {
    Counted {
        id,
        kind: None,
        shown: id,
        damage,
    }
}

/// Item Counter's rows: arrows, ender pearls, golden apples, then healing
/// and speed potions (any strength, drink or splash).
const ITEM_ROWS: [Counted; 5] = [
    counted(262, 0),
    counted(368, 0),
    counted(322, 0),
    Counted {
        id: 373,
        kind: Some(5),
        shown: 373,
        damage: 16421,
    },
    Counted {
        id: 373,
        kind: Some(2),
        shown: 373,
        damage: 8226,
    },
];

/// Bed Wars' currencies: iron, gold, diamonds, emeralds.
const RESOURCE_ROWS: [Counted; 4] = [
    counted(265, 0),
    counted(266, 0),
    counted(264, 0),
    counted(388, 0),
];

/// A counter's rows with their totals: those carried, or all of them while
/// the HUD editor shows the card.
fn counter_rows(kind: HudKind, inventory: &[Option<Item>], editing: bool) -> Vec<(Item, u32)> {
    let rows: &[Counted] = match kind {
        HudKind::Items => &ITEM_ROWS,
        HudKind::Resources => &RESOURCE_ROWS,
        _ => &[],
    };
    rows.iter()
        .map(|row| {
            let total = inventory
                .iter()
                .flatten()
                .filter(|item| {
                    item.id == row.id && row.kind.is_none_or(|kind| item.damage & 15 == kind)
                })
                .map(|item| u32::from(item.count.max(0) as u8))
                .sum::<u32>();
            let shown = Item {
                id: row.shown,
                count: 1,
                damage: row.damage,
                nbt: None,
            };
            (shown, total)
        })
        .filter(|(_, total)| editing || *total > 0)
        .collect()
}

/// Held Item Info's two lines: the name, then durability or the stack size.
fn held_lines(frame: &ModFrame<'_>, canvas: &Canvas<'_>) -> Option<(String, String)> {
    let item = frame.held?;
    let name = crate::tooltip::display_name(item, canvas.res);
    let max = crate::tooltip::max_damage(item);
    let detail = if max > 0 {
        let left = max.saturating_sub(item.damage.max(0) as u16);
        format!("{left} / {max}")
    } else {
        format!("x{}", item.count)
    };
    Some((name, detail))
}

/// An item's durability left and its maximum, for items that wear out.
fn durability(item: &Item) -> Option<(u16, u16)> {
    let max = crate::tooltip::max_damage(item);
    (max > 0).then(|| (max.saturating_sub(item.damage.max(0) as u16), max))
}

/// The compass strip's width in GUI pixels at scale 1.
const STRIP: f32 = 100.0;

/// Direction HUD: the bearing (0 north, clockwise) from Minecraft's yaw
/// (0 south, clockwise from above: 90 west).
fn bearing(yaw: f32) -> f32 {
    (yaw + 180.0).rem_euclid(360.0)
}

const PAD: f32 = 4.0;
/// System-font line box, in GUI pixels.
const LINE: f32 = 8.0;
const TEXT: u32 = style::TEXT;
const DIM: u32 = style::MUTED;

/// A card's content size for `kind`, in GUI pixels at scale 1.
fn content(kind: HudKind, frame: &ModFrame<'_>, canvas: &Canvas<'_>, editing: bool) -> (f32, f32) {
    let width = |s: &str| canvas.system_width(s, LINE, Weight::Regular);
    match kind {
        HudKind::Direction => (STRIP, LINE + 6.0),
        HudKind::Items | HudKind::Resources => {
            let rows = counter_rows(kind, frame.inventory, editing);
            let w = rows
                .iter()
                .map(|(_, n)| width(&n.to_string()))
                .fold(width("0"), f32::max);
            (
                (28.0 + w.ceil()).max(
                    width(if kind == HudKind::Items {
                        "Items"
                    } else {
                        "Resources"
                    }) + 16.0,
                ),
                14.0 + (rows.len().max(1) as f32) * 18.0 - 2.0,
            )
        }
        HudKind::Held => {
            let (name, detail) = held_lines(frame, canvas).unwrap_or_else(|| {
                (
                    "No item held".to_owned(),
                    "Equip an item to preview".to_owned(),
                )
            });
            (24.0 + width(&name).max(width(&detail)).ceil(), 24.0)
        }
        HudKind::Keystrokes => (3.0 * KEY + 2.0 * GAP, 4.0 * KEY + 3.0 * GAP - 8.0),
        // The poster set's pieces, each with what's left in percent.
        HudKind::Armor if frame.settings.hud(HudKind::Armor).style == 0 => {
            let rows = armor_rows(frame, editing).len().max(1) as f32;
            let w = canvas.system_width("100%", ARMOR_TEXT, Weight::Mono);
            (ARMOR_ROW + 3.0 + w.ceil(), rows * ARMOR_ROW - 2.0)
        }
        HudKind::Armor if frame.settings.toggles.armor_durability => {
            // The widest durability shown (or a placeholder in the editor).
            let w = frame
                .armor
                .iter()
                .flatten()
                .filter_map(durability)
                .map(|(left, _)| width(&left.to_string()))
                .fold(width("000"), f32::max);
            (20.0 + w.ceil(), 4.0 * 17.0)
        }
        HudKind::Armor => (18.0, 4.0 * 17.0),
        HudKind::Bridge => (BRIDGE_W, 2.0 * LINE + 4.0 + BRIDGE_H),
        HudKind::Lyrics => {
            let (w, h) = crate::lyrics::card_size(canvas, frame.lyrics);
            (w + 16.0, h + 12.0)
        }
        HudKind::Potions => {
            let lines = potion_lines(frame, canvas);
            if lines.is_empty() {
                // The editor's placeholder.
                return (width(PLACEHOLDER).ceil(), LINE);
            }
            let w = lines
                .iter()
                .map(|(a, b)| width(a).max(width(b)))
                .fold(0.0f32, f32::max);
            (w.ceil() + 22.0, lines.len() as f32 * 22.0 - 2.0)
        }
        _ => {
            let lines = text_lines(kind, frame);
            let w = lines.iter().map(|l| width(l)).fold(0.0f32, f32::max);
            (w.ceil(), lines.len() as f32 * (LINE + 1.0) - 1.0)
        }
    }
}

const KEY: f32 = 20.0;
/// Bridge Trainer's graph, in GUI pixels.
const BRIDGE_W: f32 = 112.0;
const BRIDGE_H: f32 = 22.0;
const IN_TIME: u32 = 0xFF7C_D84C;
const EARLY: u32 = 0xFFF2_C230;
const LATE: u32 = 0xFFF0_5050;

/// Bridge Trainer's two lines: pace and steadiness, then target and sneak.
fn bridge_lines(frame: &ModFrame<'_>) -> [String; 2] {
    let Some((trainer, target)) = frame.bridge else {
        return [String::new(), String::new()];
    };
    let pace = match (trainer.bps(), trainer.steadiness()) {
        (Some(bps), Some(steady)) => format!("{bps:.1} BPS · {steady}% steady"),
        (Some(bps), None) => format!("{bps:.1} BPS"),
        _ => "-- BPS".to_owned(),
    };
    let aim = if target > 0.0 {
        format!("Pace {target:.0} BPS")
    } else {
        "Your rhythm".to_owned()
    };
    let detail = match trainer.sneak_lead() {
        Some(ms) => format!("{aim} · sneak {ms:.0} ms"),
        None => aim,
    };
    [pace, detail]
}

/// A bar per placement, its height the interval (twice the target fills
/// the graph, so in-rhythm bars reach the target line at half height).
fn bridge_graph(canvas: &mut Canvas<'_>, frame: &ModFrame<'_>, area: [f32; 4]) {
    let Some((trainer, target_bps)) = frame.bridge else {
        return;
    };
    let [x0, y0, x1, y1] = area;
    canvas.rect(x0, y0, x1, y1, 0x30FF_FFFF);
    let mid = (y0 + y1) / 2.0;
    canvas.rect(x0, mid - 0.5, x1, mid + 0.5, style::MUTED);
    let target = trainer.target_ticks(target_bps);
    let slot = (x1 - x0) / 16.0;
    let count = trainer.beats().count();
    for (i, (ticks, beat)) in trainer.beats().enumerate() {
        let full = 2.0 * target.unwrap_or(ticks);
        let share = (ticks / full).clamp(0.08, 1.0);
        let left = x0 + (16 - count + i) as f32 * slot;
        let color = match beat {
            crate::bridge::Beat::Early => EARLY,
            crate::bridge::Beat::Late => LATE,
            crate::bridge::Beat::InTime | crate::bridge::Beat::First => IN_TIME,
        };
        canvas.rect(
            left + 0.5,
            y1 - share * (y1 - y0),
            left + slot - 0.5,
            y1,
            color,
        );
    }
}
/// What the potion card says in the editor with no effects active.
const PLACEHOLDER: &str = "Potion Effects";
const GAP: f32 = 2.0;

fn text_lines(kind: HudKind, frame: &ModFrame<'_>) -> Vec<String> {
    match kind {
        HudKind::Cps => vec![format!("{} | {} CPS", frame.cps[0], frame.cps[1])],
        HudKind::Fps => vec![fps_line(frame.fps, frame.frame_ms)],
        HudKind::Ping => vec![
            frame
                .ping
                .map_or_else(|| "-- ms".to_owned(), |p| format!("{p} ms")),
        ],
        HudKind::Clock => vec![frame.clock.map_or_else(|| "--:--".to_owned(), clock)],
        HudKind::Saturation => vec![format!(
            "Saturation {:.1} · Food {}",
            frame.saturation, frame.food
        )],
        HudKind::Server => vec![frame.server.to_owned()],
        HudKind::Pack => vec![frame.pack.to_owned()],
        HudKind::Memory => vec![frame.memory.map_or_else(
            || "Memory --".to_owned(),
            |bytes| format!("Memory {} MB", bytes / (1024 * 1024)),
        )],
        HudKind::Day => vec![format!("Day {}", frame.time_of_day.max(0) / 24_000 + 1)],
        HudKind::Combo => vec![match frame.combo {
            1 => "1 Hit".to_owned(),
            n => format!("{n} Combo"),
        }],
        HudKind::Cooldowns if frame.cooldowns.is_empty() => vec!["Pearl 15.0s".to_owned()],
        HudKind::Cooldowns => frame
            .cooldowns
            .iter()
            .map(|(what, left)| format!("{what} {left:.1}s"))
            .collect(),
        HudKind::Stopwatch => vec![match frame.stopwatch {
            None => "Stopwatch 0:00.00".to_owned(),
            Some((seconds, _)) => stopwatch(seconds),
        }],
        HudKind::Playtime => vec![playtime(frame.playtime)],
        HudKind::Coordinates => {
            let [x, y, z] = frame.position;
            vec![
                format!("X {:.1}", x),
                format!("Y {:.1}", y),
                format!("Z {:.1}", z),
                facing(frame.yaw).to_owned(),
            ]
        }
        _ => Vec::new(),
    }
}

/// `1:02.35`: minutes, seconds and hundredths.
fn stopwatch(seconds: f32) -> String {
    let hundredths = (seconds.max(0.0) * 100.0) as u64;
    format!(
        "{}:{:02}.{:02}",
        hundredths / 6000,
        hundredths / 100 % 60,
        hundredths % 100
    )
}

/// `Played 1h 05m`, or minutes alone under an hour.
fn playtime(seconds: u64) -> String {
    let (h, m) = (seconds / 3600, seconds / 60 % 60);
    if h == 0 {
        format!("Played {m}m")
    } else {
        format!("Played {h}h {m:02}m")
    }
}

/// The local time now as `3:07 PM`, where the OS gives the time zone.
pub fn local_clock() -> Option<String> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs() as i64;
    let local = now + horizon_threads::utc_offset()?;
    Some(clock(u32::try_from(local.rem_euclid(86_400)).ok()?))
}

/// `3:07 PM` from local seconds since midnight.
fn clock(seconds: u32) -> String {
    let (h, m) = (seconds / 3600 % 24, seconds / 60 % 60);
    let (twelve, half) = (
        if h % 12 == 0 { 12 } else { h % 12 },
        if h < 12 { "AM" } else { "PM" },
    );
    format!("{twelve}:{m:02} {half}")
}

/// Shown frames per second, and how long each takes to make: the display
/// caps the first, the second is the client's own cost.
fn fps_line(fps: Option<u32>, ms: Option<f32>) -> String {
    let fps = fps.map_or_else(|| "--".to_owned(), |f| f.to_string());
    match ms {
        Some(ms) => format!("{fps} FPS · {ms:.1} ms"),
        None => format!("{fps} FPS"),
    }
}

/// `EnumFacing` from the yaw, as the debug screen names it.
fn facing(yaw: f32) -> &'static str {
    match ((yaw.rem_euclid(360.0) + 45.0) / 90.0) as i32 % 4 {
        0 => "South (+Z)",
        1 => "West (-X)",
        2 => "North (-Z)",
        _ => "East (+X)",
    }
}

/// `Potion.getStatusIconIndex` by effect ID (inventory.png from y 198).
const ICONS: [Option<u8>; 24] = [
    None,
    Some(0),
    Some(1),
    Some(2),
    Some(3),
    Some(4),
    None,
    None,
    Some(10),
    Some(11),
    Some(7),
    Some(14),
    Some(15),
    Some(16),
    Some(8),
    Some(13),
    Some(12),
    Some(9),
    Some(5),
    Some(6),
    Some(17),
    Some(18),
    Some(18),
    None,
];

/// `Potion.getDurationString`: m:ss, or `**:**` for effects that never end.
fn duration(ticks: i32) -> String {
    if ticks >= 32767 {
        return "**:**".to_owned();
    }
    let seconds = ticks.max(0) / 20;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn potion_lines(frame: &ModFrame<'_>, canvas: &Canvas<'_>) -> Vec<(String, String)> {
    frame
        .potions
        .iter()
        .map(|&(effect, amplifier, ticks)| {
            let name = crate::tooltip::EFFECTS
                .get(usize::from(effect))
                .map_or_else(String::new, |key| {
                    canvas.res.translate(&format!("potion.{key}")).to_owned()
                });
            let level = match amplifier {
                1..=3 => format!(
                    " {}",
                    canvas
                        .res
                        .translate(&format!("enchantment.level.{}", amplifier + 1))
                ),
                _ => String::new(),
            };
            (format!("{name}{level}"), duration(ticks))
        })
        .collect()
}

/// How a card is marked in the HUD editor.
#[derive(Clone, Copy, PartialEq)]
enum Mark {
    /// Playing: no marks.
    None,
    /// Editing: muted brackets; dimmed when the mod is off.
    Idle { off: bool },
    /// The card being dragged: cobalt brackets.
    Active,
}

impl Mark {
    /// Skins fade like the plain cards' fill.
    fn opacity(self) -> f32 {
        match self {
            Mark::Idle { off: true } => 0.75,
            _ => 1.0,
        }
    }

    fn fill(self) -> u32 {
        match self {
            Mark::Idle { off: true } => style::fade(style::HUD, 0.75),
            _ => style::HUD,
        }
    }

    fn brackets(self, canvas: &mut Canvas<'_>, rect: [f32; 4]) {
        match self {
            Mark::None => {}
            Mark::Idle { .. } => style::brackets(canvas, rect, style::MUTED),
            Mark::Active => style::brackets(canvas, rect, style::ACCENT),
        }
    }
}

/// Expansion 3's skins draw at `UNIT` GUI pixels per source pixel, so a
/// plate's 98-pixel surface is one 16-pixel card line and every card keeps
/// the same 4-pixel corners.
const UNIT: f32 = 1.0 / 6.0;

/// The theme to draw with: `None` for the plain cards, or while the theme's
/// art loads (a few frames after it is first chosen).
fn skinned(canvas: &Canvas<'_>, theme: Option<Theme>) -> Option<Theme> {
    theme.filter(|&t| canvas.art_loaded(Image::Skin(t, Skin::Plate).place().0))
}

/// Original mockup HUD silhouettes, alpha-extracted by
/// tools/extract_bob_reference.py into the reserved chrome atlas tail.
const ARMOR_ICONS: [[u32; 4]; 4] = [
    [0, 896, 32, 29],
    [48, 896, 39, 35],
    [96, 896, 32, 33],
    [144, 896, 39, 30],
];
const ARMOR_ROW: f32 = 17.0;
const ARMOR_TEXT: f32 = 16.5;

/// The worn pieces with what's left of them in percent (100 for pieces
/// that don't wear); in the editor, every piece at 100.
fn armor_rows(frame: &ModFrame<'_>, editing: bool) -> Vec<(usize, u32)> {
    let worn: Vec<_> = frame
        .armor
        .iter()
        .enumerate()
        .filter_map(|(i, item)| {
            let item = item.as_ref()?;
            let percent = durability(item).map_or(100, |(left, max)| {
                u32::from(left) * 100 / u32::from(max.max(1))
            });
            Some((i, percent))
        })
        .collect();
    if worn.is_empty() && editing {
        return (0..4).map(|i| (i, 100)).collect();
    }
    worn
}

/// Text colours a card can take (the Appearance tab's swatches, then the
/// ones `+` steps through), 0xRRGGBB.
pub const TEXT_COLORS: [u32; 8] = [
    0xF1E2C0, 0x1E1E1A, 0x2B44D8, 0xE0432B, 0xE2B31E, 0x6FBF4A, 0xFFFFFF, 0x6FD3E8,
];
/// Background colours, 0xRRGGBB: the dark card first.
pub const FILL_COLORS: [u32; 6] = [0x171816, 0xF0E0BE, 0x2B44D8, 0xE0432B, 0xE2B31E, 0x4F7A3A];

/// One card's appearance, from its settings.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    text: u32,
    dim: u32,
    /// The background, `None` when it's off.
    fill: Option<u32>,
    corners: u8,
    /// A theme skin's opacity: its own at the default 66%.
    alpha: f32,
}

impl Look {
    fn of(hud: crate::settings::Hud) -> Self {
        let a = f32::from(hud.opacity.min(100)) / 100.0;
        let rgb = TEXT_COLORS[usize::from(hud.text) % TEXT_COLORS.len()];
        let fill = FILL_COLORS[usize::from(hud.fill) % FILL_COLORS.len()];
        Look {
            text: 0xFF00_0000 | rgb,
            dim: if hud.text == 0 {
                DIM
            } else {
                0xB000_0000 | rgb
            },
            fill: hud
                .background
                .then(|| ((a * 255.0).round() as u32) << 24 | fill),
            corners: hud.corners,
            alpha: if hud.background {
                (a / 0.66).min(1.0)
            } else {
                0.0
            },
        }
    }
}

fn card(
    canvas: &mut Canvas<'_>,
    kind: HudKind,
    theme: Option<Theme>,
    rect: [f32; 4],
    mark: Mark,
    look: Look,
) {
    card_skin(canvas, kind, theme, Skin::Plate, rect, mark, look);
}

/// A rectangle with corners rounded `radius` GUI pixels, built from one
/// strip per physical pixel row near the corners.
pub(crate) fn rounded(
    canvas: &mut Canvas<'_>,
    [x0, y0, x1, y1]: [f32; 4],
    radius: f32,
    color: u32,
) {
    let r = radius.min((x1 - x0) / 2.0).min((y1 - y0) / 2.0).max(0.0);
    let t = style::hairline(canvas).max(0.25);
    canvas.rect(x0, y0 + r, x1, y1 - r, color);
    let rows = (r / t).ceil() as usize;
    for i in 0..rows {
        let top = i as f32 * t;
        let mid = r - top - t / 2.0;
        let inset = r - (r * r - mid * mid).max(0.0).sqrt();
        let bottom = (top + t).min(r);
        canvas.rect(x0 + inset, y0 + top, x1 - inset, y0 + bottom, color);
        canvas.rect(x0 + inset, y1 - bottom, x1 - inset, y1 - top, color);
    }
}

/// A card on one of the theme's surfaces (the plain card without a theme),
/// as its Appearance asks: no background, or soft or square corners on its
/// own colour.
fn status_tab(kind: HudKind) -> Option<usize> {
    Some(match kind {
        HudKind::Clock => 0,
        HudKind::Day => 1,
        HudKind::Server => 2,
        HudKind::Pack => 3,
        HudKind::Memory => 4,
        HudKind::Fps => 5,
        HudKind::Cps => 6,
        HudKind::Ping => 7,
        _ => return None,
    })
}
fn liner(c: &mut Canvas<'_>, r: [f32; 4], opacity: f32) {
    let [x, y, w, h] = crate::art::refinements::LINER;
    let cut = 64.0;
    c.art_slice(
        Slice {
            layer: 3,
            us: [
                x as f32,
                x as f32 + cut,
                (x + w) as f32 - cut,
                (x + w) as f32,
            ],
            vs: [
                y as f32,
                y as f32 + cut,
                (y + h) as f32 - cut,
                (y + h) as f32,
            ],
            edges: [6.0; 4],
        },
        r,
        1.0,
        opacity,
    );
}

fn card_skin(
    canvas: &mut Canvas<'_>,
    kind: HudKind,
    theme: Option<Theme>,
    skin: Skin,
    rect: [f32; 4],
    mark: Mark,
    look: Look,
) {
    if look.fill.is_some() && look.corners == 0 {
        if kind == HudKind::Lyrics {
            liner(canvas, rect, mark.opacity() * look.alpha);
            mark.brackets(canvas, rect);
            return;
        }
        if let Some(index) = status_tab(kind) {
            if let Some(t) = skinned(canvas, theme) {
                canvas.art_slice(
                    Slice::of(t, Skin::Plate),
                    rect,
                    UNIT,
                    mark.opacity() * look.alpha,
                );
            } else if let Some(fill) = look.fill {
                rounded(canvas, rect, 2.0, fill);
            }
            canvas.art(
                Image::Refined(crate::art::refinements::TABS[index]),
                [rect[0] + 2.0, rect[1] + 2.0, rect[0] + 14.0, rect[1] + 14.0],
                mark.opacity(),
            );
            mark.brackets(canvas, rect);
            return;
        }
        if kind == HudKind::Held {
            if let Some(t) = skinned(canvas, theme) {
                canvas.art_slice(
                    Slice::of(t, Skin::Plate),
                    rect,
                    UNIT,
                    mark.opacity() * look.alpha,
                );
            } else if let Some(fill) = look.fill {
                rounded(canvas, rect, 2.0, fill);
            }
            mark.brackets(canvas, rect);
            return;
        }
    }
    let off = matches!(mark, Mark::Idle { off: true });
    match (look.fill, look.corners) {
        (None, _) => {}
        (Some(fill), 0) => match skinned(canvas, theme) {
            Some(Theme::Ink) => {
                let opacity = mark.opacity() * look.alpha;
                if matches!(kind, HudKind::Items | HudKind::Resources | HudKind::Bridge)
                    || rect[3] - rect[1] > 30.0
                {
                    // A list grows through quiet printed stock; its illustration
                    // remains a small, undistorted header emblem.
                    canvas.art_slice(Slice::of(Theme::Ink, Skin::Plate), rect, UNIT, opacity);
                    let (layer, [u, v, w, h]) = Image::Hud(kind).place();
                    let emblem_w = (w as f32 * 0.21) as u32;
                    let emblem_h = 11.0 * h as f32 / emblem_w as f32;
                    canvas.art_loaded(layer);
                    canvas.art(
                        Image::Stock(crate::art::generated::KEYS[8]),
                        [
                            rect[0] + 1.0,
                            rect[1] + 1.0,
                            rect[0] + 12.0,
                            rect[1] + emblem_h + 1.0,
                        ],
                        opacity,
                    );
                    // This crop selects the original generated symbol, without
                    // stretching it down the full height of an inventory list.
                    canvas.layer_corners(
                        layer,
                        [u, v, emblem_w, h],
                        [
                            [rect[0] + 1.0, rect[1] + 1.0],
                            [rect[0] + 12.0, rect[1] + 1.0],
                            [rect[0] + 12.0, rect[1] + emblem_h + 1.0],
                            [rect[0] + 1.0, rect[1] + emblem_h + 1.0],
                        ],
                        opacity,
                    );
                } else {
                    canvas.art(Image::Hud(kind), rect, opacity);
                }
            }
            Some(t) => {
                canvas.art_slice(Slice::of(t, skin), rect, UNIT, mark.opacity() * look.alpha)
            }
            None => {
                let fill = if off { style::fade(fill, 0.75) } else { fill };
                style::panel(canvas, rect, fill, style::fade(style::EDGE, 0.7));
            }
        },
        (Some(fill), corners) => {
            let fill = if off { style::fade(fill, 0.75) } else { fill };
            if corners == 1 {
                rounded(canvas, rect, 3.0, fill);
            } else {
                canvas.rect(rect[0], rect[1], rect[2], rect[3], fill);
            }
        }
    }
    mark.brackets(canvas, rect);
}

/// The theme's empty slot behind a 16-pixel item at (x, y); nothing on the
/// plain cards.
fn slot(canvas: &mut Canvas<'_>, theme: Option<Theme>, x: f32, y: f32, mark: Mark) {
    if let Some(t) = skinned(canvas, theme) {
        let rect = [x - 1.0, y - 1.0, x + 17.0, y + 17.0];
        canvas.art_slice(Slice::of(t, Skin::Slot), rect, UNIT * 0.75, mark.opacity());
    }
}

/// Where a card of unscaled `size` sits on a `screen`-sized interface:
/// its saved corner, scaled, kept fully on screen and on whole pixels.
fn place(hud: Hud, size: (f32, f32), screen: (f32, f32)) -> [f32; 4] {
    let scale = hud.scale.clamp(0.5, 3.0);
    let (w, h) = (size.0 * scale, size.1 * scale);
    let x = (hud.x * screen.0)
        .clamp(0.0, (screen.0 - w).max(0.0))
        .floor();
    let y = (hud.y * screen.1)
        .clamp(0.0, (screen.1 - h).max(0.0))
        .floor();
    clear_of_hotbar([x, y, x + w, y + h], screen)
}

/// Organize: the shown cards into corner stacks by kind. Performance then
/// combat fill the left from the top down to the chat; info fills the
/// right from the top; music sits bottom right above the hotbar's height.
/// Cards are 2 pixels apart and wrap into new columns, never past the
/// crosshair's column; a card with no room left keeps its place. `cards`
/// are the drawn rectangles, which give each card's size; scale is kept.
pub fn organize(settings: &mut Settings, cards: &[(HudKind, [f32; 4])], screen: (f32, f32)) {
    const GAP: f32 = 2.0;
    let (w, h) = screen;
    let shown = |kind: HudKind| match kind {
        HudKind::Bridge => crate::bridge::graph(settings.toggles.bridge_trainer),
        HudKind::Lyrics => settings.lyrics.style == 1,
        _ => settings.hud(kind).enabled,
    };
    use HudKind::*;
    let left: &[HudKind] = &[
        Fps, Ping, Memory, Server, Pack, Keystrokes, Cps, Combo, Bridge, Armor, Potions, Items,
        Resources, Held, Saturation,
    ];
    let right: &[HudKind] = &[Coordinates, Direction, Clock, Day];
    // (kinds, from the right, from the bottom, top, floor).
    let stacks: [(&[HudKind], bool, bool, f32, f32); 3] = [
        (left, false, false, GAP, h - 140.0),
        (right, true, false, GAP, h / 2.0),
        (&[Lyrics], true, true, h / 2.0, h - 61.0),
    ];
    let room = w / 2.0 - 42.0;
    let mut moves = Vec::new();
    for (kinds, from_right, from_bottom, top, floor) in stacks {
        let (mut column, mut widest) = (GAP, 0.0f32);
        let mut cursor = if from_bottom { floor } else { top };
        let order = kinds.iter().filter(|&&k| shown(k));
        for (kind, r) in order.filter_map(|&k| cards.iter().find(|(c, _)| *c == k)) {
            let (cw, ch) = (r[2] - r[0], r[3] - r[1]);
            let fits = |cursor: f32| {
                if from_bottom {
                    cursor - ch >= top
                } else {
                    cursor + ch <= floor
                }
            };
            if !fits(cursor) {
                column += widest + GAP;
                widest = 0.0;
                cursor = if from_bottom { floor } else { top };
            }
            if !fits(cursor) || column + cw > room {
                continue;
            }
            let y = if from_bottom { cursor - ch } else { cursor };
            cursor = if from_bottom { y - GAP } else { y + ch + GAP };
            widest = widest.max(cw);
            let x = if from_right { w - column - cw } else { column };
            moves.push((*kind, x, y));
        }
    }
    for (kind, x, y) in moves {
        let hud = settings.hud_mut(kind);
        hud.x = (x / w).clamp(0.0, 1.0);
        hud.y = (y / h).clamp(0.0, 1.0);
    }
}

/// The vanilla bar stack at the bottom centre: the 182-wide hotbar, the
/// experience bar, and health, armor, hunger and air above it
/// (`GuiIngame.renderGameOverlay`), 59 GUI pixels tall.
fn hotbar_zone(screen: (f32, f32)) -> [f32; 4] {
    let mid = (screen.0 / 2.0).floor();
    [mid - 92.0, screen.1 - 59.0, mid + 92.0, screen.1]
}

/// A card that would cover the hotbar stack moves just clear of it: up
/// above it, or out to whichever side is nearer when it fits there. Only
/// the drawn spot moves; the saved position is kept, so a larger window
/// puts the card back where it was.
pub fn clear_of_hotbar(rect: [f32; 4], screen: (f32, f32)) -> [f32; 4] {
    let zone = hotbar_zone(screen);
    let [x0, y0, x1, y1] = rect;
    if x1 <= zone[0] || x0 >= zone[2] || y1 <= zone[1] || y0 >= zone[3] {
        return rect;
    }
    let (w, h) = (x1 - x0, y1 - y0);
    let left = zone[0] - w;
    let right = zone[2];
    let up = zone[1] - h;
    // The nearest side that fits on screen, by distance moved.
    let mut best: Option<(f32, [f32; 4])> = None;
    for (fits, moved, at) in [
        (up >= 0.0, y0 - up, [x0, up]),
        (left >= 0.0, x0 - left, [left, y0]),
        (right + w <= screen.0, right - x0, [right, y0]),
    ] {
        if fits && best.is_none_or(|(d, _)| moved < d) {
            best = Some((moved, [at[0], at[1], at[0] + w, at[1] + h]));
        }
    }
    best.map_or(rect, |(_, r)| r.map(f32::floor))
}

/// Draw every enabled card (all of them while editing) at its own scale;
/// returns their on-screen rectangles in GUI pixels.
pub fn draw(
    canvas: &mut Canvas<'_>,
    registry: &Registry,
    frame: &ModFrame<'_>,
    editing: bool,
    dragging: Option<HudKind>,
) -> Vec<(HudKind, [f32; 4])> {
    let mut rects = Vec::new();
    let (screen_w, screen_h) = (canvas.layout.width, canvas.layout.height);
    let theme = frame.settings.toggles.theme();
    for kind in HudKind::ALL {
        let hud = frame.settings.hud(kind);
        let mut look = Look::of(hud);
        if theme == Some(Theme::Paper)
            && hud.text == 0
            && kind != HudKind::Lyrics
            && !(kind == HudKind::Armor && hud.style == 0)
        {
            look.text = 0xFF2A_2118;
            look.dim = 0xB02A_2118;
        }
        // Bridge Trainer's mode shows its card, and only while you bridge.
        let bridge = kind == HudKind::Bridge;
        if bridge && frame.bridge.is_none() {
            continue;
        }
        // The Lyrics card follows the Card style, and shows with a song.
        let lyrics = kind == HudKind::Lyrics;
        if lyrics
            && frame
                .lyrics
                .map_or(frame.settings.lyrics.style, |v| v.options.style)
                != 1
        {
            continue;
        }
        let enabled = hud.enabled || bridge || lyrics;
        if !enabled && !editing {
            continue;
        }
        let now = std::time::Instant::now();
        if bridge && !editing && !frame.bridge.is_some_and(|(t, _)| t.active(now)) {
            continue;
        }
        if kind == HudKind::Potions && frame.potions.is_empty() && !editing {
            continue;
        }
        if kind == HudKind::Armor && frame.armor.iter().all(Option::is_none) && !editing {
            continue;
        }
        let counter = matches!(kind, HudKind::Items | HudKind::Resources);
        if counter && counter_rows(kind, frame.inventory, false).is_empty() && !editing {
            continue;
        }
        if kind == HudKind::Held && frame.held.is_none() && !editing {
            continue;
        }
        if kind == HudKind::Combo && frame.combo == 0 && !editing {
            continue;
        }
        if kind == HudKind::Cooldowns && frame.cooldowns.is_empty() && !editing {
            continue;
        }
        let (w, h) = content(kind, frame, canvas, editing);
        let keys = kind == HudKind::Keystrokes;
        let illustration = if !keys
            && !matches!(kind, HudKind::Armor | HudKind::Held | HudKind::Lyrics)
            && (theme == Some(Theme::Ink) || status_tab(kind).is_some())
        {
            14.0
        } else {
            0.0
        };
        let (cw, ch) = if keys {
            (w, h)
        } else {
            (w + 2.0 * PAD + illustration, h + 2.0 * PAD)
        };
        let placed = place(hud, (cw, ch), (screen_w, screen_h));
        rects.push((kind, placed));
        // Draw in the card's own units under `GlStateManager.scale`.
        let scale = hud.scale.clamp(0.5, 3.0);
        canvas.scale = scale;
        let (x, y) = (placed[0] / scale + illustration, placed[1] / scale);
        let rect = [x - illustration, y, x - illustration + cw, y + ch];
        let disabled = editing && !enabled;
        let mark = if dragging == Some(kind) {
            Mark::Active
        } else if editing {
            Mark::Idle { off: disabled }
        } else {
            Mark::None
        };
        match kind {
            HudKind::Keystrokes => keystrokes(canvas, frame, theme, x, y, mark),
            HudKind::Armor if hud.style == 0 => {
                if hud.fill == 0 && hud.corners == 0 {
                    if hud.background {
                        canvas.art(
                            Image::Refined(crate::art::refinements::ARMOR_FADE),
                            rect,
                            mark.opacity() * f32::from(hud.opacity) / 100.0,
                        );
                    }
                    mark.brackets(canvas, rect);
                } else {
                    card(canvas, kind, theme, rect, mark, look);
                }
                for (i, (slot, percent)) in armor_rows(frame, editing).into_iter().enumerate() {
                    let ly = y + PAD + i as f32 * ARMOR_ROW;
                    let [u, v, w, h] = ARMOR_ICONS[slot];
                    // The four icons have different silhouettes in the reference;
                    // fit each to its own display box, with one shared centre.
                    let (iw, ih, dy) = [
                        (16.0, 14.5, -2.0),
                        (19.5, 17.5, -3.0),
                        (16.0, 16.5, -3.0),
                        (19.5, 15.0, -3.5),
                    ][slot];
                    let ix = x + PAD + 7.5 - iw / 2.0;
                    canvas.art(
                        crate::art::Image::Poster(2, [u, v, w, h]),
                        [ix, ly + dy, ix + iw, ly + dy + ih],
                        mark.opacity(),
                    );
                    let text = format!("{percent}%");
                    canvas.system_text(
                        &text,
                        x + PAD + 20.5,
                        ly - 4.0,
                        ARMOR_TEXT,
                        Weight::Mono,
                        look.text,
                    );
                }
            }
            HudKind::Armor => {
                card(canvas, kind, theme, rect, mark, look);
                for (i, item) in frame.armor.iter().enumerate() {
                    let (ix, iy) = (x + PAD + 1.0, y + PAD + i as f32 * 17.0);
                    slot(canvas, theme, ix, iy, mark);
                    if let Some(item) = item {
                        crate::hud::item_slot(canvas, registry, item, ix, iy);
                        // Armor Durability: what's left, green to red.
                        if let Some((left, max)) = durability(item)
                            && frame.settings.toggles.armor_durability
                        {
                            let share = f32::from(left) / f32::from(max);
                            let color = if share > 0.5 {
                                0xFF7C_D84C
                            } else if share > 0.25 {
                                0xFFF2_C230
                            } else {
                                0xFFF0_5050
                            };
                            canvas.system_text(
                                &left.to_string(),
                                ix + 19.0,
                                iy + 4.0,
                                LINE,
                                Weight::Semibold,
                                color,
                            );
                        }
                    }
                }
            }
            HudKind::Potions => {
                card(canvas, kind, theme, rect, mark, look);
                let lines = potion_lines(frame, canvas);
                if lines.is_empty() {
                    canvas.system_text(
                        PLACEHOLDER,
                        x + PAD,
                        y + PAD,
                        LINE,
                        Weight::Regular,
                        look.dim,
                    );
                }
                for (i, (name, time)) in lines.iter().enumerate() {
                    let ly = y + PAD + i as f32 * 22.0;
                    let icon = frame.potions.get(i).and_then(|&(effect, _, _)| {
                        ICONS.get(usize::from(effect)).copied().flatten()
                    });
                    if let Some(index) = icon {
                        let (u, v) = (
                            f32::from(index % 8) * 18.0,
                            198.0 + f32::from(index / 8) * 18.0,
                        );
                        canvas.sprite(
                            crate::ui::INVENTORY,
                            x + PAD,
                            ly,
                            u,
                            v,
                            18.0,
                            18.0,
                            [1.0; 4],
                        );
                    }
                    canvas.system_text(name, x + PAD + 20.0, ly, LINE, Weight::Semibold, look.text);
                    canvas.system_text(
                        time,
                        x + PAD + 20.0,
                        ly + 10.0,
                        LINE,
                        Weight::Regular,
                        look.dim,
                    );
                }
            }
            HudKind::Items | HudKind::Resources => {
                card(canvas, kind, theme, rect, mark, look);
                canvas.system_text(
                    if kind == HudKind::Items {
                        "Items"
                    } else {
                        "Resources"
                    },
                    x + PAD + 12.0,
                    y + PAD,
                    LINE,
                    Weight::Semibold,
                    look.text,
                );
                for (i, (item, total)) in counter_rows(kind, frame.inventory, editing)
                    .iter()
                    .enumerate()
                {
                    let ly = y + PAD + 14.0 + i as f32 * 18.0;
                    slot(canvas, theme, x + PAD, ly, mark);
                    crate::hud::item_slot(canvas, registry, item, x + PAD, ly);
                    let color = if *total == 0 { look.dim } else { look.text };
                    canvas.system_text(
                        &total.to_string(),
                        rect[2]
                            - PAD
                            - 4.0
                            - canvas.system_width(&total.to_string(), LINE, Weight::Semibold),
                        ly + 4.0,
                        LINE,
                        Weight::Semibold,
                        color,
                    );
                }
            }
            HudKind::Held => {
                card(canvas, kind, theme, rect, mark, look);
                if let Some(item) = frame.held {
                    slot(canvas, theme, x + PAD, y + PAD, mark);
                    crate::hud::item_slot(canvas, registry, item, x + PAD, y + PAD);
                } else {
                    canvas.art_fit(
                        Image::Module(crate::art::Module::HeldItemInfo),
                        [x + PAD, y + PAD, x + PAD + 16.0, y + PAD + 16.0],
                        mark.opacity(),
                    );
                }
                let (name, detail) = held_lines(frame, canvas).unwrap_or_else(|| {
                    (
                        "No item held".to_owned(),
                        "Equip an item to preview".to_owned(),
                    )
                });
                canvas.system_text(
                    &name,
                    x + PAD + 20.0,
                    y + PAD,
                    LINE,
                    Weight::Semibold,
                    look.text,
                );
                canvas.system_text(
                    &detail,
                    x + PAD + 20.0,
                    y + PAD + 12.0,
                    LINE,
                    Weight::Regular,
                    look.dim,
                );
            }
            HudKind::Direction => {
                card(canvas, kind, theme, rect, mark, look);
                compass(
                    canvas,
                    frame.yaw,
                    [x + PAD, y + PAD, x + PAD + STRIP, y + PAD + LINE + 6.0],
                    true,
                    look.text,
                    if theme == Some(Theme::Paper) {
                        look.text
                    } else {
                        look.dim
                    },
                );
            }
            HudKind::Combo => {
                // The burst plate, the count centred on it.
                card_skin(canvas, kind, theme, Skin::ComboBurst, rect, mark, look);
                let text = &text_lines(kind, frame)[0];
                let w = canvas.system_width(text, LINE, Weight::Semibold);
                let color = if disabled { look.dim } else { look.text };
                canvas.system_text(
                    text,
                    (rect[0] + rect[2] - w) / 2.0,
                    y + PAD,
                    LINE,
                    Weight::Semibold,
                    color,
                );
            }
            HudKind::Lyrics => {
                card(canvas, kind, theme, rect, mark, look);
                crate::lyrics::draw_card(
                    canvas,
                    frame.lyrics,
                    x + PAD + 8.0,
                    y + PAD + 6.0,
                    look.dim,
                );
            }
            HudKind::Bridge => {
                card(canvas, kind, theme, rect, mark, look);
                let [pace, detail] = bridge_lines(frame);
                let color = if disabled { look.dim } else { look.text };
                canvas.system_text(&pace, x + PAD, y + PAD, LINE, Weight::Semibold, color);
                let dy = y + PAD + LINE + 1.0;
                canvas.system_text(&detail, x + PAD, dy, LINE, Weight::Regular, look.dim);
                let top = y + PAD + 2.0 * LINE + 4.0;
                bridge_graph(
                    canvas,
                    frame,
                    [x + PAD, top, x + PAD + BRIDGE_W, top + BRIDGE_H],
                );
            }
            _ => {
                card(canvas, kind, theme, rect, mark, look);
                for (i, line) in text_lines(kind, frame).iter().enumerate() {
                    let color = if disabled { look.dim } else { look.text };
                    let ly = y + PAD + i as f32 * (LINE + 1.0);
                    canvas.system_text(line, x + PAD, ly, LINE, Weight::Semibold, color);
                }
            }
        }
        canvas.scale = 1.0;
    }
    rects
}

/// The compass strip: the eight points 60 degrees either side of where the
/// player faces, faded toward the ends, and on the plain card a notch at the
/// centre (a skin brings its own marker).
fn compass(
    canvas: &mut Canvas<'_>,
    yaw: f32,
    [x0, y0, x1, y1]: [f32; 4],
    notch: bool,
    text: u32,
    dim: u32,
) {
    const POINTS: [(&str, f32); 8] = [
        ("N", 0.0),
        ("NE", 45.0),
        ("E", 90.0),
        ("SE", 135.0),
        ("S", 180.0),
        ("SW", 225.0),
        ("W", 270.0),
        ("NW", 315.0),
    ];
    let facing = bearing(yaw);
    let mid = (x0 + x1) / 2.0;
    let per_degree = (x1 - x0) / 120.0;
    for (label, at) in POINTS {
        let off = (at - facing + 540.0).rem_euclid(360.0) - 180.0;
        if off.abs() > 58.0 {
            continue;
        }
        let fade = 1.0 - (off.abs() / 60.0).powi(2);
        let cardinal = label.len() == 1;
        let color = style::fade(if cardinal { text } else { dim }, fade);
        let w = canvas.system_width(label, LINE, Weight::Semibold);
        canvas.system_text(
            label,
            mid + off * per_degree - w / 2.0,
            y0,
            LINE,
            Weight::Semibold,
            color,
        );
    }
    if notch {
        canvas.rect(mid - 0.5, y1 - 4.0, mid + 0.5, y1, style::ACCENT);
    }
}

fn keystrokes(
    canvas: &mut Canvas<'_>,
    frame: &ModFrame<'_>,
    theme: Option<Theme>,
    x: f32,
    y: f32,
    mark: Mark,
) {
    let theme = skinned(canvas, theme);
    let key =
        |canvas: &mut Canvas<'_>, kx: f32, ky: f32, w: f32, h: f32, label: &str, down: bool| {
            let rect = [kx, ky, kx + w, ky + h];
            if let Some(t) = theme {
                // The space bar is the wide keycap; it has no pressed form,
                // so a held jump lights it with the pressed keycap.
                let skin = match (label.is_empty(), down) {
                    (_, true) => Skin::KeycapPressed,
                    (true, false) => Skin::KeycapWide,
                    (false, false) => Skin::Keycap,
                };
                canvas.art_slice(Slice::of(t, skin), rect, UNIT, mark.opacity());
            } else if down {
                canvas.rect(kx, ky, kx + w, ky + h, style::HUD_DOWN);
            } else {
                style::panel(canvas, rect, mark.fill(), style::fade(style::EDGE, 0.7));
            }
            let color = if !down && theme.is_some() {
                0xFF2A_2118
            } else {
                TEXT
            };
            if label.is_empty() {
                // The space bar: a short drawn bar rather than dashes.
                let (bw, bh) = (w * 0.3, 1.0);
                let (bx, by) = (kx + (w - bw) / 2.0, ky + (h - bh) / 2.0);
                canvas.rect(bx, by, bx + bw, by + bh, color);
                return;
            }
            let size = if label.len() > 2 { 6.5 } else { LINE };
            let tw = canvas.system_width(label, size, Weight::Semibold);
            canvas.system_text(
                label,
                kx + (w - tw) / 2.0,
                ky + (h - size) / 2.0,
                size,
                Weight::Semibold,
                color,
            );
        };
    let k = frame.keys;
    let step = KEY + GAP;
    key(canvas, x + step, y, KEY, KEY, "W", k.forward);
    key(canvas, x, y + step, KEY, KEY, "A", k.left);
    key(canvas, x + step, y + step, KEY, KEY, "S", k.back);
    key(canvas, x + 2.0 * step, y + step, KEY, KEY, "D", k.right);
    let half = (3.0 * KEY + GAP) / 2.0;
    let left = format!("{} CPS", frame.cps[0]);
    let right = format!("{} CPS", frame.cps[1]);
    key(
        canvas,
        x,
        y + 2.0 * step,
        half,
        KEY,
        &left,
        frame.buttons[0],
    );
    key(
        canvas,
        x + half + GAP,
        y + 2.0 * step,
        half,
        KEY,
        &right,
        frame.buttons[1],
    );
    key(
        canvas,
        x,
        y + 3.0 * step,
        3.0 * KEY + 2.0 * GAP,
        KEY - 8.0,
        "",
        k.jump,
    );
    let size = (3.0 * KEY + 2.0 * GAP, 4.0 * step - 8.0 - GAP);
    mark.brackets(canvas, [x, y, x + size.0, y + size.1]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_look_uses_poster_cream_and_settings_change_it() {
        let look = Look::of(Hud::LOOK);
        assert_eq!(look.text, TEXT);
        assert_eq!(look.dim, DIM);
        assert_eq!(look.fill, Some(style::HUD));
        assert_eq!((look.corners, look.alpha), (0, 1.0));
        let custom = Look::of(Hud {
            text: 3,
            fill: 1,
            opacity: 40,
            corners: 2,
            ..Hud::LOOK
        });
        assert_eq!(custom.text, 0xFFE0_432B);
        assert_eq!(custom.fill, Some(0x66F0_E0BE));
        let bare = Look::of(Hud {
            background: false,
            ..Hud::LOOK
        });
        assert_eq!((bare.fill, bare.alpha), (None, 0.0));
    }

    #[test]
    fn scaled_cards_stay_on_screen_at_their_corner() {
        let hud = |x, y, scale| Hud {
            enabled: true,
            x,
            y,
            scale,
            ..Hud::LOOK
        };
        let screen = (480.0, 270.0);
        assert_eq!(
            place(hud(0.1, 0.2, 1.0), (40.0, 10.0), screen),
            [48.0, 54.0, 88.0, 64.0]
        );
        assert_eq!(
            place(hud(0.1, 0.2, 2.0), (40.0, 10.0), screen),
            [48.0, 54.0, 128.0, 74.0]
        );
        // Pushed back inside at the far edge, and out-of-range scales clamp.
        assert_eq!(
            place(hud(1.0, 1.0, 2.0), (40.0, 10.0), screen),
            [400.0, 250.0, 480.0, 270.0]
        );
        assert_eq!(
            place(hud(0.0, 0.0, 9.0), (40.0, 10.0), screen),
            [0.0, 0.0, 120.0, 30.0]
        );
    }

    #[test]
    fn stopwatch_and_playtime_read_naturally() {
        assert_eq!(stopwatch(0.0), "0:00.00");
        assert_eq!(stopwatch(62.355), "1:02.35");
        assert_eq!(playtime(59), "Played 0m");
        assert_eq!(playtime(3_900), "Played 1h 05m");
    }

    #[test]
    fn default_cards_do_not_overlap_in_the_editor() {
        // Bounds of the default empty editor previews, including the enlarged
        // Lyrics card and inventory headers. Bridge has no default graph/frame.
        let size = |kind| match kind {
            HudKind::Keystrokes => (66.0, 78.0),
            HudKind::Cps => (70.0, 16.0),
            HudKind::Fps => (80.0, 16.0),
            HudKind::Armor => (62.0, 76.0),
            HudKind::Potions => (84.0, 18.0),
            HudKind::Coordinates => (80.0, 43.0),
            HudKind::Ping => (40.0, 16.0),
            HudKind::Clock => (60.0, 16.0),
            HudKind::Direction => (122.0, 22.0),
            HudKind::Items => (62.0, 110.0),
            HudKind::Resources => (72.0, 92.0),
            HudKind::Saturation => (100.0, 16.0),
            HudKind::Held => (110.0, 32.0),
            HudKind::Server => (100.0, 16.0),
            HudKind::Pack => (64.0, 16.0),
            HudKind::Memory => (87.0, 16.0),
            HudKind::Day => (50.0, 16.0),
            HudKind::Combo => (60.0, 16.0),
            HudKind::Cooldowns => (70.0, 16.0),
            HudKind::Stopwatch => (90.0, 16.0),
            HudKind::Playtime => (72.0, 16.0),
            HudKind::Lyrics => (200.0, 70.0),
            HudKind::Bridge => unreachable!("not a default frame"),
        };
        let settings = Settings::default();
        for physical in [(960, 600), (1280, 800), (1671, 941)] {
            let layout = crate::ui::Layout::new(physical, 1.0, 0);
            let rects: Vec<_> = HudKind::ALL
                .iter()
                .filter(|&&k| k != HudKind::Bridge)
                .map(|&kind| {
                    (
                        kind,
                        place(
                            settings.hud(kind),
                            size(kind),
                            (layout.width, layout.height),
                        ),
                    )
                })
                .collect();
            for (i, (a, ra)) in rects.iter().enumerate() {
                for (b, rb) in &rects[i + 1..] {
                    let apart =
                        ra[2] <= rb[0] || rb[2] <= ra[0] || ra[3] <= rb[1] || rb[3] <= ra[1];
                    assert!(apart, "{physical:?}: {a:?} {ra:?} overlaps {b:?} {rb:?}");
                }
            }
        }
    }

    #[test]
    fn organize_stacks_cards_in_corners_clear_of_each_other() {
        let screen = (480.0, 270.0);
        let size = |kind| match kind {
            HudKind::Keystrokes => (66.0, 78.0),
            HudKind::Armor => (50.0, 76.0),
            HudKind::Potions => (110.0, 42.0),
            HudKind::Coordinates => (80.0, 43.0),
            HudKind::Items => (60.0, 92.0),
            _ => (80.0, 16.0),
        };
        let mut settings = Settings::default();
        for kind in [
            HudKind::Cps,
            HudKind::Coordinates,
            HudKind::Clock,
            HudKind::Combo,
            HudKind::Items,
        ] {
            settings.hud_mut(kind).enabled = true;
        }
        // Every card piled in the middle, as a messy layout might be.
        let pile = |kind| {
            let (w, h) = size(kind);
            (kind, [200.0, 120.0, 200.0 + w, 120.0 + h])
        };
        let cards: Vec<_> = HudKind::ALL.iter().map(|&k| pile(k)).collect();
        organize(&mut settings, &cards, screen);
        let placed: Vec<(HudKind, [f32; 4])> = HudKind::ALL
            .iter()
            .filter(|&&k| settings.hud(k).enabled)
            .map(|&k| (k, place(settings.hud(k), size(k), screen)))
            .collect();
        let centre = [200.0, 95.0, 280.0, 175.0];
        let apart =
            |a: [f32; 4], b: [f32; 4]| a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1];
        for (i, (a, ra)) in placed.iter().enumerate() {
            for (b, rb) in &placed[i + 1..] {
                assert!(apart(*ra, *rb), "{a:?} {ra:?} overlaps {b:?} {rb:?}");
            }
            assert!(apart(*ra, centre), "{a:?} {ra:?} covers the crosshair");
        }
        assert_eq!(
            &place(settings.hud(HudKind::Fps), size(HudKind::Fps), screen)[..2],
            &[2.0, 2.0]
        );
        let coordinates = place(
            settings.hud(HudKind::Coordinates),
            size(HudKind::Coordinates),
            screen,
        );
        assert_eq!(coordinates[2], 478.0);
    }

    #[test]
    fn cards_never_cover_the_hotbar_stack() {
        let screen = (480.0, 270.0);
        let zone = hotbar_zone(screen);
        // A counter dragged onto the hotbar row, a wide card over its middle,
        // and one hanging off its left end.
        for (x, y, w, h) in [
            (0.45, 0.97, 60.0, 16.0),
            (0.40, 0.90, 120.0, 30.0),
            (0.22, 0.95, 60.0, 40.0),
        ] {
            let hud = Hud {
                enabled: true,
                x,
                y,
                scale: 1.0,
                ..Hud::LOOK
            };
            let r = place(hud, (w, h), screen);
            let apart = r[2] <= zone[0] || r[0] >= zone[2] || r[3] <= zone[1] || r[1] >= zone[3];
            assert!(apart, "{r:?} covers the hotbar {zone:?}");
            assert_eq!((r[2] - r[0], r[3] - r[1]), (w, h));
            assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[2] <= screen.0 && r[3] <= screen.1);
        }
        // Cards elsewhere don't move.
        let corner = Hud {
            enabled: true,
            x: 0.0,
            y: 0.0,
            scale: 1.0,
            ..Hud::LOOK
        };
        assert_eq!(place(corner, (60.0, 16.0), screen), [0.0, 0.0, 60.0, 16.0]);
    }

    #[test]
    fn the_fps_card_shows_frame_cost() {
        assert_eq!(fps_line(Some(60), Some(1.26)), "60 FPS · 1.3 ms");
        assert_eq!(fps_line(None, None), "-- FPS");
    }

    #[test]
    fn durations_and_facing_follow_vanilla_formatting() {
        assert_eq!(duration(20 * 75), "1:15");
        assert_eq!(duration(19), "0:00");
        assert_eq!(duration(40000), "**:**");
        assert_eq!(facing(0.0), "South (+Z)");
        assert_eq!(facing(90.0), "West (-X)");
        assert_eq!(facing(-90.0), "East (+X)");
        assert_eq!(facing(180.0), "North (-Z)");
    }

    #[test]
    fn the_compass_bearing_agrees_with_the_facing_text() {
        // Yaw 0 faces south (+Z), 90 west, 180 north, -90 east.
        assert_eq!(bearing(0.0), 180.0);
        assert_eq!(bearing(90.0), 270.0);
        assert_eq!(bearing(180.0), 0.0);
        assert_eq!(bearing(-90.0), 90.0);
        assert_eq!(bearing(-450.0), 90.0);
    }

    #[test]
    fn durability_counts_down_from_the_items_maximum() {
        let item = |id, damage| Item {
            id,
            count: 1,
            damage,
            nbt: None,
        };
        // A diamond chestplate (ItemArmor: 16 * 33 = 528) with 100 used.
        assert_eq!(durability(&item(311, 100)), Some((428, 528)));
        // Blocks and other items that never wear show nothing.
        assert_eq!(durability(&item(1, 0)), None);
    }

    #[test]
    fn the_clock_reads_twelve_hour_time() {
        assert_eq!(clock(0), "12:00 AM");
        assert_eq!(clock(9 * 3600 + 7 * 60), "9:07 AM");
        assert_eq!(clock(12 * 3600), "12:00 PM");
        assert_eq!(clock(23 * 3600 + 59 * 60 + 59), "11:59 PM");
    }

    #[test]
    fn counters_total_stacks_and_tell_potions_apart() {
        let item = |id, count, damage| {
            Some(Item {
                id,
                count,
                damage,
                nbt: None,
            })
        };
        // Arrows in two stacks, a splash healing II (16421 & 15 == 5), a
        // speed potion (8226 & 15 == 2) and a poison one (8196 & 15 == 4).
        let inventory = [
            item(262, 64, 0),
            None,
            item(262, 3, 0),
            item(373, 1, 16421),
            item(373, 1, 8226),
            item(373, 1, 8196),
            item(264, 5, 0),
        ];
        let items = counter_rows(HudKind::Items, &inventory, false);
        let totals: Vec<_> = items.iter().map(|(i, n)| (i.id, i.damage, *n)).collect();
        assert_eq!(totals, [(262, 0, 67), (373, 16421, 1), (373, 8226, 1)]);
        let resources = counter_rows(HudKind::Resources, &inventory, false);
        assert_eq!(resources.len(), 1);
        assert_eq!((resources[0].0.id, resources[0].1), (264, 5));
        // The editor shows every row, empty ones too.
        assert_eq!(counter_rows(HudKind::Resources, &[], true).len(), 4);
        assert!(counter_rows(HudKind::Items, &[], false).is_empty());
    }
}
