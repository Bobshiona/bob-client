//! Bob's first-person item animations, on top of the vanilla poses in
//! `hand`: Item Inspect (a show-off animation per kind of item, for any
//! texture since it moves the item's own model), swing styles, and the
//! throw when an item is dropped. All are visual only.
use glam::{Mat4, Vec3};

use horizon_protocol_47::nbt::Item;

/// Where the hand holds an item in view space (`transformFirstPersonItem`).
const HAND: Vec3 = Vec3::new(0.56, -0.52, -0.72);

/// Which inspect animation an item gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectKind {
    /// Swords and axes: lifted, rolled to show both faces, tipped toward
    /// the camera, twirled and caught.
    Blade,
    /// Bows: turned side-on, rolled over, settled.
    Bow,
    /// Sticks, blaze rods and bones: twirled like a baton.
    Stick,
    /// Fishing rods and carrots on sticks: wound back and flicked.
    Rod,
    /// Ender pearls, eyes of ender, snowballs and eggs: brought up close,
    /// turned to look at, flicked up in a flip and caught.
    Orb,
    /// Food: brought down to the mouth, a lean in as if for a bite, turned
    /// to show the other side.
    Snack,
    /// Potions: lifted and swirled.
    Potion,
    /// Blocks and everything else: tossed up spinning and caught.
    Toss,
}

pub fn inspect_kind(item: &Item) -> InspectKind {
    match item.id {
        267 | 268 | 272 | 276 | 283 | 258 | 271 | 275 | 279 | 286 => InspectKind::Blade,
        261 => InspectKind::Bow,
        280 | 369 | 352 => InspectKind::Stick,
        346 | 398 => InspectKind::Rod,
        368 | 381 | 332 | 344 => InspectKind::Orb,
        260 | 282 | 297 | 319 | 320 | 322 | 349 | 350 | 357 | 360 | 363 | 364 | 365 | 366 | 367
        | 391 | 392 | 393 | 394 | 396 | 400 | 411 | 412 | 413 | 423 | 424 => InspectKind::Snack,
        373 => InspectKind::Potion,
        _ => InspectKind::Toss,
    }
}

/// A key: seconds, then the view-space offset (x, y, z), turns about the
/// hand (pitch, yaw, roll, degrees) and a spin about the item's own long
/// axis (degrees). Every track starts and ends at rest.
type Key = (f32, [f32; 7]);

/// Raise towards the centre (held back so it stays in frame), overshoot and
/// settle, admire, flip to the other face, tip towards the camera, return
/// with a small overshoot. Weighted like a CS inspect: every move eases out
/// and lands a touch past before settling.
const BLADE: &[Key] = &[
    (0.0, [0.0; 7]),
    (0.30, [-0.22, 0.10, -0.10, 14.0, 38.0, 22.0, 0.0]),
    (0.42, [-0.24, 0.12, -0.11, 16.0, 44.0, 26.0, 0.0]),
    (0.60, [-0.23, 0.11, -0.10, 15.0, 41.0, 24.0, 0.0]),
    (1.10, [-0.22, 0.12, -0.10, 12.0, 52.0, 20.0, 0.0]),
    (1.35, [-0.22, 0.13, -0.10, 12.0, 52.0, 20.0, 120.0]),
    (1.55, [-0.22, 0.13, -0.10, 12.0, 50.0, 20.0, 180.0]),
    (1.75, [-0.18, 0.08, -0.06, -22.0, 30.0, 8.0, 180.0]),
    (2.05, [-0.17, 0.07, -0.05, -26.0, 28.0, 6.0, 200.0]),
    (2.35, [-0.04, 0.02, 0.0, 4.0, 6.0, 2.0, 340.0]),
    (2.50, [0.01, -0.01, 0.0, -2.0, -1.0, 0.0, 362.0]),
    (2.65, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 360.0]),
];

const BOW: &[Key] = &[
    (0.0, [0.0; 7]),
    (0.30, [-0.20, 0.08, -0.10, 5.0, -50.0, 10.0, 0.0]),
    (0.42, [-0.21, 0.09, -0.11, 6.0, -54.0, 11.0, 0.0]),
    (0.90, [-0.20, 0.10, -0.12, 5.0, -55.0, 12.0, 180.0]),
    (1.50, [-0.19, 0.10, -0.10, -15.0, -40.0, 5.0, 360.0]),
    (1.90, [-0.05, 0.03, 0.0, 0.0, -8.0, 0.0, 360.0]),
    (2.05, [0.01, -0.01, 0.0, 1.0, 1.0, 0.0, 360.0]),
    (2.20, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 360.0]),
];

/// A baton twirl in the middle of the view: up, two quick turns, a catch.
const STICK: &[Key] = &[
    (0.0, [0.0; 7]),
    (0.25, [-0.24, 0.16, -0.06, 0.0, 10.0, 60.0, 0.0]),
    (0.55, [-0.26, 0.19, -0.07, 0.0, 10.0, 300.0, 0.0]),
    (0.85, [-0.26, 0.19, -0.07, 0.0, 10.0, 560.0, 0.0]),
    (1.10, [-0.25, 0.17, -0.06, 0.0, 10.0, 700.0, 0.0]),
    (1.25, [-0.24, 0.16, -0.06, 0.0, 10.0, 725.0, 0.0]),
    (1.55, [-0.04, 0.03, 0.0, 0.0, 2.0, 721.0, 0.0]),
    (1.80, [0.0, 0.0, 0.0, 0.0, 0.0, 720.0, 0.0]),
];

const ROD: &[Key] = &[
    (0.0, [0.0; 7]),
    (0.18, [0.0, 0.06, 0.05, 35.0, 0.0, 0.0, 0.0]),
    (0.36, [0.0, -0.02, -0.12, -45.0, 0.0, 0.0, 0.0]),
    (0.55, [0.0, 0.0, -0.06, -28.0, 0.0, 0.0, 0.0]),
    (0.75, [0.0, 0.0, -0.04, -36.0, 0.0, 0.0, 0.0]),
    (0.95, [0.0, 0.0, -0.03, -30.0, 0.0, 0.0, 0.0]),
    (1.25, [0.0, 0.0, 0.0, -6.0, 0.0, 0.0, 0.0]),
    (1.50, [0.0; 7]),
];

/// Close to the eye, turned one way then the other, a flick up with a flip,
/// caught, back.
const ORB: &[Key] = &[
    (0.0, [0.0; 7]),
    (0.28, [-0.34, 0.18, -0.08, 8.0, 40.0, 6.0, 0.0]),
    (0.40, [-0.35, 0.19, -0.07, 10.0, 44.0, 8.0, 0.0]),
    (0.55, [-0.345, 0.185, -0.075, 9.0, 42.0, 7.0, 0.0]),
    (0.95, [-0.345, 0.19, -0.075, 8.0, 68.0, 4.0, 0.0]),
    (1.40, [-0.345, 0.19, -0.075, 10.0, 18.0, 10.0, 0.0]),
    (1.62, [-0.35, 0.35, -0.08, 0.0, 36.0, 0.0, 200.0]),
    (1.84, [-0.34, 0.19, -0.08, 8.0, 42.0, 5.0, 360.0]),
    (1.94, [-0.34, 0.17, -0.08, 10.0, 42.0, 6.0, 362.0]),
    (2.20, [-0.03, 0.01, 0.0, 2.0, 4.0, 0.0, 360.0]),
    (2.35, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 360.0]),
];

/// Down in front of the mouth, a quick lean in, back a touch, turned over, returned.
const SNACK: &[Key] = &[
    (0.0, [0.0; 7]),
    (0.30, [-0.36, 0.07, -0.04, -6.0, 40.0, 0.0, 0.0]),
    (0.42, [-0.37, 0.08, -0.03, -8.0, 44.0, 0.0, 0.0]),
    (0.70, [-0.36, 0.07, -0.04, -4.0, 38.0, 0.0, 0.0]),
    (0.84, [-0.36, 0.05, 0.02, -12.0, 38.0, 0.0, 0.0]),
    (0.96, [-0.36, 0.08, -0.05, -5.0, 38.0, 0.0, 0.0]),
    (1.32, [-0.35, 0.09, -0.05, -18.0, 62.0, 6.0, 0.0]),
    (1.62, [-0.04, 0.0, 0.0, 0.0, 6.0, 0.0, 0.0]),
    (1.78, [0.0; 7]),
];

/// Lifted, swirled side to side with the swings dying away, lowered.
const POTION: &[Key] = &[
    (0.0, [0.0; 7]),
    (0.28, [-0.31, 0.17, -0.08, 0.0, 40.0, 0.0, 0.0]),
    (0.40, [-0.32, 0.18, -0.08, 0.0, 42.0, -6.0, 0.0]),
    (0.55, [-0.32, 0.18, -0.08, 0.0, 42.0, 18.0, 0.0]),
    (0.70, [-0.32, 0.18, -0.08, 0.0, 42.0, -18.0, 0.0]),
    (0.85, [-0.32, 0.18, -0.08, 0.0, 42.0, 13.0, 0.0]),
    (1.00, [-0.32, 0.18, -0.08, 0.0, 42.0, -9.0, 0.0]),
    (1.15, [-0.32, 0.18, -0.08, 0.0, 42.0, 4.0, 0.0]),
    (1.45, [-0.04, 0.02, 0.0, 0.0, 6.0, 0.0, 0.0]),
    (1.60, [0.0; 7]),
];

const TOSS: &[Key] = &[
    (0.0, [0.0; 7]),
    (0.15, [0.0, -0.04, 0.0, -5.0, 0.0, 0.0, 0.0]),
    (0.45, [-0.05, 0.32, 0.0, 0.0, 0.0, 0.0, 180.0]),
    (0.75, [-0.05, 0.36, 0.0, 0.0, 0.0, 0.0, 360.0]),
    (1.00, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 540.0]),
    (1.10, [0.0, -0.04, 0.0, 4.0, 0.0, 0.0, 600.0]),
    (1.30, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 720.0]),
];

fn track(kind: InspectKind) -> &'static [Key] {
    match kind {
        InspectKind::Blade => BLADE,
        InspectKind::Bow => BOW,
        InspectKind::Stick => STICK,
        InspectKind::Rod => ROD,
        InspectKind::Orb => ORB,
        InspectKind::Snack => SNACK,
        InspectKind::Potion => POTION,
        InspectKind::Toss => TOSS,
    }
}

/// How long an item's inspect lasts.
pub fn inspect_length(kind: InspectKind) -> f32 {
    track(kind).last().map_or(0.0, |k| k.0)
}

/// Catmull-Rom through the keys, held at the ends.
fn sample(keys: &[Key], t: f32) -> [f32; 7] {
    let last = keys.len() - 1;
    if t <= keys[0].0 {
        return keys[0].1;
    }
    if t >= keys[last].0 {
        return keys[last].1;
    }
    let i = keys
        .iter()
        .rposition(|k| k.0 <= t)
        .unwrap_or(0)
        .min(last - 1);
    let (t0, t1) = (keys[i].0, keys[i + 1].0);
    let u = ((t - t0) / (t1 - t0).max(1e-4)).clamp(0.0, 1.0);
    let p0 = keys[i.saturating_sub(1)].1;
    let p1 = keys[i].1;
    let p2 = keys[i + 1].1;
    let p3 = keys[(i + 2).min(last)].1;
    let (u2, u3) = (u * u, u * u * u);
    std::array::from_fn(|c| {
        0.5 * ((2.0 * p1[c])
            + (-p0[c] + p2[c]) * u
            + (2.0 * p0[c] - 5.0 * p1[c] + 4.0 * p2[c] - p3[c]) * u2
            + (-p0[c] + 3.0 * p1[c] - 3.0 * p2[c] + p3[c]) * u3)
    })
}

/// The extra placement of the held item `seconds` into its inspect: a
/// view-space transform (applied before the vanilla pose) and a spin about
/// the item's long axis. None once it is over.
pub fn inspect_pose(kind: InspectKind, seconds: f32) -> Option<(Mat4, f32)> {
    if seconds < 0.0 || seconds >= inspect_length(kind) {
        return None;
    }
    let [x, y, z, pitch, yaw, roll, spin] = sample(track(kind), seconds);
    let view = Mat4::from_translation(Vec3::new(x, y, z))
        * about(
            HAND,
            Mat4::from_rotation_z(roll.to_radians())
                * Mat4::from_rotation_y(yaw.to_radians())
                * Mat4::from_rotation_x(pitch.to_radians()),
        );
    Some((view, spin))
}

/// `turn` about `pivot`.
fn about(pivot: Vec3, turn: Mat4) -> Mat4 {
    Mat4::from_translation(pivot) * turn * Mat4::from_translation(-pivot)
}

/// A spin about an item model's own long axis, in its model space (the
/// unit cube): flat items along their diagonal (blade, stick, rod), blocks
/// and tossed items about the vertical.
pub fn spin(kind: InspectKind, degrees: f32, flat: bool) -> Mat4 {
    if degrees.abs() < 1e-3 {
        return Mat4::IDENTITY;
    }
    let axis = if flat && kind != InspectKind::Toss {
        Vec3::new(1.0, 1.0, 0.0).normalize()
    } else {
        Vec3::Y
    };
    about(
        Vec3::splat(0.5),
        Mat4::from_axis_angle(axis, degrees.to_radians()),
    )
}

/// Swing styles: vanilla, or one of Bob's (the Swing Style mod).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwingStyle {
    Vanilla,
    /// The vanilla arc, eased so it starts and lands softly.
    Smooth,
    /// A diagonal slash across the view.
    Slash,
    /// The vanilla arc with the item spinning once about its length.
    Spin,
    /// A straight jab forward.
    Push,
    /// An overhead chop.
    Chop,
}

impl SwingStyle {
    pub fn from_choice(choice: u8) -> Self {
        match choice {
            1 => SwingStyle::Smooth,
            2 => SwingStyle::Slash,
            3 => SwingStyle::Spin,
            4 => SwingStyle::Push,
            5 => SwingStyle::Chop,
            _ => SwingStyle::Vanilla,
        }
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A styled swing: the view-space transform to put before the vanilla pose
/// (which is then given `swing` back for its own arc), the swing that pose
/// should use, and a spin about the item's length.
pub fn styled_swing(style: SwingStyle, swing: f32) -> (Mat4, f32, f32) {
    let arc = (swing * std::f32::consts::PI).sin();
    match style {
        SwingStyle::Vanilla => (Mat4::IDENTITY, swing, 0.0),
        SwingStyle::Smooth => (Mat4::IDENTITY, smooth(swing) * 0.9, 0.0),
        SwingStyle::Slash => (
            Mat4::from_translation(Vec3::new(-0.22 * arc, 0.10 * arc, -0.10 * arc))
                * about(
                    HAND,
                    Mat4::from_rotation_z((55.0 * arc).to_radians())
                        * Mat4::from_rotation_x((-30.0 * arc).to_radians()),
                ),
            0.0,
            0.0,
        ),
        SwingStyle::Spin => (Mat4::IDENTITY, swing, 360.0 * smooth(swing)),
        SwingStyle::Push => (
            Mat4::from_translation(Vec3::new(-0.05 * arc, 0.04 * arc, -0.38 * arc))
                * about(HAND, Mat4::from_rotation_x((-18.0 * arc).to_radians())),
            0.0,
            0.0,
        ),
        SwingStyle::Chop => {
            // Raised fast, brought down hard: the arc on an eased clock.
            let down = (smooth(swing) * std::f32::consts::PI).sin();
            (
                Mat4::from_translation(Vec3::new(-0.08 * down, 0.16 * down, -0.12 * arc))
                    * about(HAND, Mat4::from_rotation_x((70.0 * down).to_radians())),
                0.0,
                0.0,
            )
        }
    }
}

/// How long a dropped item flies out of the hand.
pub const THROW: f32 = 0.42;

/// A thrown copy's flight `seconds` after the drop, in view space, put
/// before the vanilla pose, and its tumble. None once it has gone.
pub fn throw_pose(seconds: f32) -> Option<(Mat4, f32)> {
    if !(0.0..THROW).contains(&seconds) {
        return None;
    }
    let u = seconds / THROW;
    let lift = 0.22 * (u * std::f32::consts::PI).sin() - 0.55 * u * u;
    let view = Mat4::from_translation(Vec3::new(-0.12 * u, lift, -1.5 * u))
        * about(HAND, Mat4::from_rotation_x((-80.0 * u).to_radians()));
    Some((view, 540.0 * u))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_inspect_starts_and_ends_at_rest() {
        for kind in [
            InspectKind::Blade,
            InspectKind::Bow,
            InspectKind::Stick,
            InspectKind::Rod,
            InspectKind::Orb,
            InspectKind::Snack,
            InspectKind::Potion,
            InspectKind::Toss,
        ] {
            let (start, s0) = inspect_pose(kind, 0.0).unwrap();
            assert!(start.abs_diff_eq(Mat4::IDENTITY, 1e-5), "{kind:?}");
            assert_eq!(s0, 0.0);
            // Just before the end: back home, whole turns only.
            let (end, spin) = inspect_pose(kind, inspect_length(kind) - 1e-4).unwrap();
            assert!(end.abs_diff_eq(Mat4::IDENTITY, 2e-3), "{kind:?} {end}");
            assert!((spin / 360.0 - (spin / 360.0).round()).abs() < 1e-2);
            assert!(inspect_pose(kind, inspect_length(kind)).is_none());
        }
    }

    #[test]
    fn swords_get_the_blade_inspect_and_blocks_the_toss() {
        let item = |id| Item {
            id,
            count: 1,
            damage: 0,
            nbt: None,
        };
        assert_eq!(inspect_kind(&item(276)), InspectKind::Blade);
        assert_eq!(inspect_kind(&item(261)), InspectKind::Bow);
        assert_eq!(inspect_kind(&item(280)), InspectKind::Stick);
        assert_eq!(inspect_kind(&item(346)), InspectKind::Rod);
        assert_eq!(inspect_kind(&item(368)), InspectKind::Orb);
        assert_eq!(inspect_kind(&item(322)), InspectKind::Snack);
        assert_eq!(inspect_kind(&item(373)), InspectKind::Potion);
        assert_eq!(inspect_kind(&item(1)), InspectKind::Toss);
    }

    #[test]
    fn swing_styles_rest_at_both_ends_and_vanilla_is_untouched() {
        for style in 0..6 {
            let style = SwingStyle::from_choice(style);
            for swing in [0.0f32, 1.0] {
                let (m, _, spin) = styled_swing(style, swing);
                assert!(m.abs_diff_eq(Mat4::IDENTITY, 1e-4), "{style:?} {swing}");
                assert!((spin / 360.0 - (spin / 360.0).round()).abs() < 1e-4);
            }
        }
        assert_eq!(styled_swing(SwingStyle::Vanilla, 0.4).1, 0.4);
    }
}
