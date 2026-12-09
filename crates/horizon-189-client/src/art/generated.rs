//! Image-generated source crops, packed by tools/pack_bob_generated_hud.py.
use crate::settings::HudKind;
pub(super) fn plate(kind: HudKind) -> (u32, [u32; 4]) {
    match kind {
        HudKind::Keystrokes => (5, [512, 0, 248, 42]),
        HudKind::Cps => (5, [256, 0, 248, 51]),
        HudKind::Fps => (5, [512, 0, 248, 42]),
        HudKind::Armor => (6, [528, 0, 76, 256]),
        HudKind::Potions | HudKind::Cooldowns => (5, [0, 128, 248, 63]),
        HudKind::Coordinates => (5, [256, 128, 248, 50]),
        HudKind::Ping => (5, [512, 128, 248, 63]),
        HudKind::Clock | HudKind::Stopwatch => (5, [768, 128, 248, 46]),
        HudKind::Direction => (5, [0, 256, 248, 43]),
        HudKind::Items => (5, [256, 256, 248, 48]),
        HudKind::Resources => (5, [512, 256, 248, 45]),
        HudKind::Saturation => (5, [768, 256, 248, 63]),
        HudKind::Held => (5, [0, 384, 248, 61]),
        HudKind::Server => (5, [256, 384, 248, 41]),
        HudKind::Pack => (5, [512, 384, 248, 56]),
        HudKind::Memory => (5, [768, 384, 248, 65]),
        HudKind::Day | HudKind::Playtime => (5, [0, 512, 248, 65]),
        HudKind::Combo => (5, [256, 512, 248, 86]),
        HudKind::Bridge => (5, [512, 512, 248, 61]),
        HudKind::Lyrics => (5, [768, 512, 248, 90]),
    }
}
pub const KEYS: [[u32; 4]; 16] = [
    [0, 0, 118, 120],
    [128, 0, 118, 120],
    [256, 0, 117, 120],
    [384, 0, 120, 120],
    [0, 128, 120, 58],
    [128, 128, 120, 59],
    [256, 128, 120, 58],
    [384, 128, 120, 58],
    [0, 256, 120, 113],
    [128, 256, 120, 113],
    [256, 256, 120, 113],
    [384, 256, 120, 112],
    [0, 384, 120, 30],
    [128, 384, 120, 31],
    [256, 384, 120, 31],
    [384, 384, 120, 31],
];
#[cfg(test)]
pub const TOPBAR: [u32; 4] = [0, 640, 1024, 75];
pub const SHELL: [[u32; 4]; 4] = [
    [0, 0, 512, 509],
    [512, 0, 512, 506],
    [0, 512, 512, 507],
    [512, 512, 512, 505],
];
