//! A radial picker in the menus' liquid glass: every choice a frosted pill
//! round an ellipse, the one the mouse points at filled in cream, and a
//! glass hub naming it. The emote wheel and Quickplay share it; the mouse
//! aims while it is open and releasing the key picks.
use crate::glass::Panel;
use crate::sysfont::Weight;
use crate::ui::Canvas;

/// How far the mouse must move from the centre before anything is picked.
pub const DEAD_ZONE: f64 = 24.0;

/// The choice `aim` points at, clockwise from the top, out of `n`.
pub fn pick(aim: [f64; 2], n: usize) -> Option<usize> {
    if n == 0 || aim[0].hypot(aim[1]) < DEAD_ZONE {
        return None;
    }
    let turn = aim[0].atan2(-aim[1]).rem_euclid(std::f64::consts::TAU);
    Some((turn / std::f64::consts::TAU * n as f64).round() as usize % n)
}

/// Draws the wheel: `idle` in the hub until something is aimed at, then its
/// name and `release`.
pub fn draw(canvas: &mut Canvas<'_>, aim: [f64; 2], names: &[&str], idle: &str, release: &str) {
    const CREAM: u32 = 0xF4E9D6;
    let argb = |alpha: f32, rgb: u32| ((alpha.clamp(0.0, 1.0) * 255.0) as u32) << 24 | rgb;
    let (w, h) = (canvas.layout.width, canvas.layout.height);
    let (cx, cy) = (w / 2.0, h / 2.0);
    let radius = (w.min(h) * 0.34).clamp(64.0, 132.0);
    let stretch = 1.5;
    canvas.overlay();
    canvas.rect(0.0, 0.0, w, h, 0x4000_0000);
    let picked = pick(aim, names.len());
    let n = names.len().max(1) as f32;

    // The hub.
    let hub = radius * 0.42;
    let mut panel = Panel::new(cx - hub, cy - hub, cx + hub, cy + hub);
    panel.radius = hub;
    panel.shadow = 0.4;
    panel.tint = [0.05, 0.06, 0.08, 0.5];
    canvas.glass(panel);
    let name = picked.map_or(idle, |i| names[i]);
    let size = 15.0;
    let tw = canvas.system_width(name, size, Weight::Display);
    canvas.system_text(
        name,
        cx - tw / 2.0,
        cy - size * 0.8,
        size,
        Weight::Display,
        argb(1.0, CREAM),
    );
    let hint = if picked.is_some() {
        release
    } else {
        "Flick toward one"
    };
    let hw = canvas.system_width(hint, 8.0, Weight::Regular);
    canvas.system_text(
        hint,
        cx - hw / 2.0,
        cy + 5.0,
        8.0,
        Weight::Regular,
        argb(0.6, CREAM),
    );

    // The pills.
    for (i, label_text) in names.iter().enumerate() {
        let turn = i as f32 / n * std::f32::consts::TAU;
        let (x, y) = (cx + turn.sin() * radius * stretch, cy - turn.cos() * radius);
        let lit = picked == Some(i);
        let label = 9.0;
        let half = canvas.system_width(label_text, label, Weight::Body) / 2.0 + 7.0;
        let tall = if lit { 9.5 } else { 8.0 };
        let mut pill = Panel::new(x - half, y - tall, x + half, y + tall);
        pill.radius = tall;
        pill.shadow = if lit { 0.45 } else { 0.25 };
        pill.highlight = if lit { 0.9 } else { 0.55 };
        pill.tint = if lit {
            [0.96, 0.91, 0.84, 0.9]
        } else {
            [0.06, 0.07, 0.1, 0.45]
        };
        canvas.glass(pill);
        let colour = if lit {
            argb(1.0, 0x14131A)
        } else {
            argb(0.92, CREAM)
        };
        canvas.system_text(
            label_text,
            x - half + 7.0,
            y - label / 2.0,
            label,
            Weight::Body,
            colour,
        );
    }

    // Where the mouse points: a cream bead on the hub's rim.
    let length = aim[0].hypot(aim[1]);
    if length > 1.0 {
        let (ux, uy) = ((aim[0] / length) as f32, (aim[1] / length) as f32);
        let reach = hub + 4.0;
        let (bx, by) = (cx + ux * reach, cy + uy * reach);
        canvas.rect(bx - 1.5, by - 1.5, bx + 1.5, by + 1.5, argb(0.95, CREAM));
    }
}

/// Request Popups: a glass card at the top right naming the request, with
/// the keys that answer it, fading out over its last two seconds.
pub fn request_popup(
    canvas: &mut Canvas<'_>,
    request: &crate::hypixel::Request,
    age: std::time::Duration,
) {
    const CREAM: u32 = 0xF4E9D6;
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
}
