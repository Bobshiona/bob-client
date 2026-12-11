//! The radial picker the emote wheel and Quickplay share: the supplied
//! screen-print ring (`art/ui/wheel/`), eight wedges a page, the one the
//! mouse points at printed in cream, and the hub naming it. The mouse aims
//! while it is open, the scroll wheel turns the page and releasing the key
//! picks.
use crate::art::{Image, Ui};
use crate::glass::Panel;
use crate::sysfont::Weight;
use crate::ui::Canvas;

/// How far the mouse must move from the centre before anything is picked.
pub const DEAD_ZONE: f64 = 24.0;
/// Wedges on the ring, and so choices a page.
pub const PAGE: usize = 8;

const CREAM: u32 = 0xF4E9D6;
/// Multiplying the cream ink by this prints it charcoal (`#14131A`).
pub const ON_CREAM: u32 = 0xFF15151F;

/// The choice `aim` points at, clockwise from the top, out of `n`.
pub fn pick(aim: [f64; 2], n: usize) -> Option<usize> {
    if n == 0 || aim[0].hypot(aim[1]) < DEAD_ZONE {
        return None;
    }
    let turn = aim[0].atan2(-aim[1]).rem_euclid(std::f64::consts::TAU);
    Some((turn / std::f64::consts::TAU * n as f64).round() as usize % n)
}

/// Pages for `n` choices.
pub fn pages(n: usize) -> usize {
    n.div_ceil(PAGE).max(1)
}

/// The choice `aim` points at on `page` (wrapping), out of `n`.
pub fn pick_paged(aim: [f64; 2], n: usize, page: usize) -> Option<usize> {
    let i = page % pages(n) * PAGE + pick(aim, PAGE)?;
    (i < n).then_some(i)
}

/// The supplied mockups' 1920 x 1200 pixels, fitted into the window and
/// centred: where every part of the wheel and the locker goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    /// GUI pixels per mockup pixel.
    pub u: f32,
    pub origin: [f32; 2],
}

impl Fit {
    pub fn new(width: f32, height: f32) -> Self {
        let u = (width / 1920.0).min(height / 1200.0);
        Self {
            u,
            origin: [(width - 1920.0 * u) / 2.0, (height - 1200.0 * u) / 2.0],
        }
    }

    pub fn p(&self, x: f32, y: f32) -> [f32; 2] {
        [self.origin[0] + x * self.u, self.origin[1] + y * self.u]
    }

    /// A mockup rectangle (x, y, w, h) as GUI corners (x0, y0, x1, y1).
    pub fn r(&self, x: f32, y: f32, w: f32, h: f32) -> [f32; 4] {
        let [x0, y0] = self.p(x, y);
        [x0, y0, x0 + w * self.u, y0 + h * self.u]
    }

    /// Mockup pixels back from GUI pixels.
    pub fn back(&self, at: (f32, f32)) -> [f32; 2] {
        [
            (at.0 - self.origin[0]) / self.u.max(1e-3),
            (at.1 - self.origin[1]) / self.u.max(1e-3),
        ]
    }
}

pub fn argb(alpha: f32, rgb: u32) -> u32 {
    ((alpha.clamp(0.0, 1.0) * 255.0) as u32) << 24 | rgb
}

/// `text` centred on mockup point (x, y) at `size` mockup pixels.
pub fn centred(
    canvas: &mut Canvas<'_>,
    fit: Fit,
    text: &str,
    [x, y]: [f32; 2],
    size: f32,
    weight: Weight,
    color: u32,
) {
    let size = size * fit.u;
    let width = canvas.system_width(text, size, weight);
    let [cx, cy] = fit.p(x, y);
    canvas.system_text(text, cx - width / 2.0, cy - size / 2.0, size, weight, color);
}

/// The largest size up to `size` at which `text` fits `width` (mockup px).
pub fn fitted(
    canvas: &Canvas<'_>,
    fit: Fit,
    text: &str,
    size: f32,
    width: f32,
    weight: Weight,
) -> f32 {
    let wide = canvas.system_width(text, size * fit.u, weight) / fit.u.max(1e-3);
    if wide > width {
        (size * width / wide).max(size * 0.4)
    } else {
        size
    }
}

/// One choice on the wheel: its name and, for emotes, its pictogram.
pub struct Choice<'a> {
    pub name: &'a str,
    pub icon: Option<Image>,
}

/// Draws the wheel's `page` of `choices`: `idle` in the hub until one is
/// aimed at, then its name; page dots when there is more than one page.
pub fn draw(
    canvas: &mut Canvas<'_>,
    aim: [f64; 2],
    choices: &[Choice<'_>],
    page: usize,
    idle: &str,
) {
    let (w, h) = (canvas.layout.width, canvas.layout.height);
    let fit = Fit::new(w, h);
    canvas.overlay();
    canvas.rect(0.0, 0.0, w, h, 0x8010_0F14);
    let count = pages(choices.len());
    let page = page % count;
    let picked = pick_paged(aim, choices.len(), page);
    let opened = seconds_open();
    canvas.art(Image::Ui(Ui::Ring), fit.r(480.0, 120.0, 960.0, 960.0), 1.0);
    let (cx, cy) = (960.0f32, 600.0f32);
    for k in 0..PAGE {
        let i = page * PAGE + k;
        let lit = picked == Some(i);
        let turn = k as f32 * std::f32::consts::TAU / PAGE as f32;
        let (sin, cos) = turn.sin_cos();
        // The wheel's moment: wedges fan out from the hub one after another
        // as it opens, and the aimed one steps out toward the mouse.
        let (grow, push) = fan(opened, k, lit);
        // The top wedge's corners turned clockwise about the centre.
        let corners = [
            (768.0, 120.0),
            (1152.0, 120.0),
            (1152.0, 460.0),
            (768.0, 460.0),
        ]
        .map(|(x, y): (f32, f32)| {
            let (dx, dy) = ((x - cx) * grow, (y - cy - push) * grow);
            fit.p(cx + dx * cos - dy * sin, cy + dx * sin + dy * cos)
        });
        let part = if lit { Ui::SlotLit } else { Ui::Slot };
        canvas.art_corners(Image::Ui(part), corners, 1.0);
        let Some(choice) = choices.get(i) else {
            continue;
        };
        let reach = (315.0 + push) * grow;
        let at = [cx + sin * reach, cy - cos * reach];
        match choice.icon {
            Some(icon) => {
                let rect = fit.r(at[0] - 52.0, at[1] - 52.0, 104.0, 104.0);
                if lit {
                    canvas.art_tinted(icon, rect, ON_CREAM);
                } else {
                    canvas.art(icon, rect, 1.0);
                }
            }
            None => {
                // No pictogram: the name in two lines, game over mode.
                let upper = choice.name.to_uppercase();
                let (top, bottom) = upper.rsplit_once(' ').unwrap_or((upper.as_str(), ""));
                let color = if lit {
                    argb(1.0, 0x14131A)
                } else {
                    argb(0.95, CREAM)
                };
                let size = fitted(canvas, fit, top, 30.0, 170.0, Weight::Label);
                centred(
                    canvas,
                    fit,
                    top,
                    [at[0], at[1] - 17.0],
                    size,
                    Weight::Label,
                    color,
                );
                centred(
                    canvas,
                    fit,
                    bottom,
                    [at[0], at[1] + 17.0],
                    30.0,
                    Weight::Label,
                    color,
                );
            }
        }
    }
    canvas.art(Image::Ui(Ui::Hub), fit.r(800.0, 440.0, 320.0, 320.0), 1.0);
    centred(
        canvas,
        fit,
        "BOB CLIENT",
        [960.0, 522.0],
        19.0,
        Weight::Mono,
        argb(0.72, CREAM),
    );
    let title = picked.map_or(idle, |i| choices[i].name).to_uppercase();
    let size = fitted(canvas, fit, &title, 86.0, 250.0, Weight::Display);
    centred(
        canvas,
        fit,
        &title,
        [960.0, 614.0],
        size,
        Weight::Display,
        argb(1.0, CREAM),
    );
    if count > 1 {
        for d in 0..count {
            let x = 960.0 + (d as f32 - (count - 1) as f32 / 2.0) * 24.0;
            let alpha = if d == page { 1.0 } else { 0.35 };
            centred(
                canvas,
                fit,
                "\u{2022}",
                [x, 680.0],
                40.0,
                Weight::Mono,
                argb(alpha, CREAM),
            );
        }
    }
}

/// Seconds since the wheel opened: a wheel not drawn for a moment is new.
fn seconds_open() -> f32 {
    use std::sync::Mutex;
    use std::time::Instant;
    static SEEN: Mutex<Option<(Instant, Instant)>> = Mutex::new(None);
    let now = Instant::now();
    let Ok(mut seen) = SEEN.lock() else {
        return 1.0;
    };
    let opened = match *seen {
        Some((opened, last)) if now.duration_since(last).as_secs_f32() < 0.25 => opened,
        _ => now,
    };
    *seen = Some((opened, now));
    now.duration_since(opened).as_secs_f32()
}

/// Wedge `k`'s scale and outward step `seconds` after the wheel opened:
/// each fans out 25 ms after the one before with a small overshoot, and the
/// aimed wedge stands 14 units proud.
fn fan(seconds: f32, k: usize, lit: bool) -> (f32, f32) {
    let x = ((seconds - k as f32 * 0.025) / 0.28).clamp(0.0, 1.0);
    let (c1, c3) = (1.70158, 2.70158);
    let ease = 1.0 + c3 * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2);
    (0.55 + 0.45 * ease, if lit { 14.0 } else { 0.0 })
}

/// Request Popups: a glass card at the top right naming the request, with
/// the keys that answer it, fading out over its last two seconds.
pub fn request_popup(
    canvas: &mut Canvas<'_>,
    request: &crate::hypixel::Request,
    age: std::time::Duration,
) {
    let left = (12.0 - age.as_secs_f32()).clamp(0.0, 2.0) / 2.0;
    let rise = (age.as_secs_f32() * 6.0).min(1.0);
    let argb = |alpha: f32, rgb: u32| (((alpha * left).clamp(0.0, 1.0) * 255.0) as u32) << 24 | rgb;
    let title = request.title();
    let keys = if request.deny.is_some() {
        "Y accept  ·  Shift+Y decline"
    } else {
        "Y accept"
    };
    let w = canvas
        .system_width(&title, 9.0, Weight::Body)
        .max(canvas.system_width(keys, 8.0, Weight::Regular))
        + 20.0;
    let x1 = canvas.layout.width - 8.0;
    let y0 = 8.0 - (1.0 - rise) * 10.0;
    let mut panel = Panel::new(x1 - w, y0, x1, y0 + 34.0);
    panel.radius = 9.0;
    panel.shadow = 0.35 * left;
    panel.tint = [0.04, 0.05, 0.07, 0.78 * left];
    canvas.glass(panel);
    canvas.system_text(
        &title,
        x1 - w + 10.0,
        y0 + 6.0,
        9.0,
        Weight::Body,
        argb(1.0, CREAM),
    );
    canvas.system_text(
        keys,
        x1 - w + 10.0,
        y0 + 19.0,
        8.0,
        Weight::Regular,
        argb(0.65, CREAM),
    );
}

/// Hypixel games for Quickplay: the wheel's label and the `/play` id.
pub const QUICKPLAY: [(&str, &str); 10] = [
    ("Bed Wars Solo", "bedwars_eight_one"),
    ("Bed Wars Doubles", "bedwars_eight_two"),
    ("Bed Wars Fours", "bedwars_four_four"),
    ("SkyWars Solo", "solo_normal"),
    ("SkyWars Doubles", "teams_normal"),
    ("Classic Duel", "duels_classic_duel"),
    ("Bridge Duel", "duels_bridge_duel"),
    ("Sumo Duel", "duels_sumo_duel"),
    ("UHC Duel", "duels_uhc_duel"),
    ("Bow Duel", "duels_bow_duel"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_clockwise_from_the_top() {
        assert_eq!(pick([0.0, -100.0], 4), Some(0));
        assert_eq!(pick([100.0, 0.0], 4), Some(1));
        assert_eq!(pick([0.0, 100.0], 4), Some(2));
        assert_eq!(pick([-100.0, 0.0], 4), Some(3));
        assert_eq!(pick([5.0, 5.0], 4), None);
        assert_eq!(pick([0.0, -100.0], 0), None);
    }

    #[test]
    fn wedges_fan_out_in_turn_and_settle() {
        assert!((fan(0.0, 0, false).0 - 0.55).abs() < 1e-4);
        // Mid-open, earlier wedges are further out than later ones.
        assert!(fan(0.12, 0, false).0 > fan(0.12, 7, false).0);
        // A little overshoot, then everything rests at full size.
        assert!((0..8).any(|k| fan(0.2 + k as f32 * 0.025, k, false).0 > 1.0));
        for k in 0..8 {
            assert!((fan(1.0, k, false).0 - 1.0).abs() < 1e-4);
        }
        assert_eq!(fan(1.0, 3, true).1, 14.0);
    }

    #[test]
    fn pages_hold_eight_and_wrap() {
        assert_eq!(pages(0), 1);
        assert_eq!(pages(8), 1);
        assert_eq!(pages(23), 3);
        // Page 2 of 23: wedges 0..7 hold choices 16..22, the last is empty.
        assert_eq!(pick_paged([0.0, -100.0], 23, 2), Some(16));
        assert_eq!(pick_paged([-70.0, -70.0], 23, 2), None);
        assert_eq!(pick_paged([0.0, -100.0], 23, 3), Some(0));
        assert_eq!(pick_paged([2.0, 2.0], 23, 0), None);
    }

    #[test]
    fn the_fit_centres_the_mockup() {
        let fit = Fit::new(960.0, 540.0);
        assert!((fit.u - 0.45).abs() < 1e-6);
        assert_eq!(fit.p(960.0, 600.0), [480.0, 270.0]);
        assert_eq!(fit.back((480.0, 270.0)), [960.0, 600.0]);
    }
}
