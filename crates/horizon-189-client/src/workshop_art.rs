//! Original, texture-free workshop artwork. Rectangles are [left, top, right, bottom].
//! Helpers paint only: callers own input, labels, layout and Canvas scale.
use crate::ui::Canvas;

pub const PAPER: u32 = 0xFFFF_EED7;
pub const INK: u32 = 0xFF27_2328;
pub const LIME: u32 = 0xFF91_E51B;
pub const PURPLE: u32 = 0xFFB3_70C9;
pub const MUTED: u32 = 0xFF7C_7068;
pub const LIGHT: u32 = 0xFFFF_F8E9;
pub const SHADE: u32 = 0xFFD4_BB9B;
pub const GREEN: u32 = 0xFF4E_8C20;
const STEEL: u32 = 0xFFB8_B5C2;
const STEEL_LIGHT: u32 = 0xFFE3_DFE7;
const STEEL_DARK: u32 = 0xFF76_7084;
const WOOD: u32 = 0xFF9F_632E;
const WOOD_LIGHT: u32 = 0xFFD0_934B;
const WOOD_DARK: u32 = 0xFF60_3D27;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Keys,
    Fps,
    Mouse,
    Sprint,
    Armor,
    Potions,
    Cube,
    Monitor,
    Sliders,
    Layers,
    Gear,
    Brush,
}

/// A local pixel grid. Its clipping also protects tiny or narrow caller rectangles.
struct Pixels<'a, 'b> {
    c: &'a mut Canvas<'b>,
    r: [f32; 4],
    origin: [f32; 2],
    unit: f32,
    opacity: f32,
}
impl<'a, 'b> Pixels<'a, 'b> {
    fn new(c: &'a mut Canvas<'b>, r: [f32; 4], w: f32, h: f32, opacity: f32) -> Self {
        let unit = ((r[2] - r[0]) / w).min((r[3] - r[1]) / h).max(0.0);
        let origin = [
            r[0] + ((r[2] - r[0]) - w * unit) * 0.5,
            r[1] + ((r[3] - r[1]) - h * unit) * 0.5,
        ];
        Self {
            c,
            r,
            origin,
            unit,
            opacity,
        }
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        let x0 = (self.origin[0] + x * self.unit).max(self.r[0]);
        let y0 = (self.origin[1] + y * self.unit).max(self.r[1]);
        let x1 = (self.origin[0] + (x + w) * self.unit).min(self.r[2]);
        let y1 = (self.origin[1] + (y + h) * self.unit).min(self.r[3]);
        if x1 > x0 && y1 > y0 {
            self.c
                .rect(x0, y0, x1, y1, crate::style::fade(color, self.opacity));
        }
    }
    fn tile(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        self.rect(x + 1.0, y, w - 2.0, h, INK);
        self.rect(x, y + 1.0, w, h - 2.0, INK);
        self.rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0, color);
    }
    fn letter(&mut self, x: f32, y: f32, rows: [u8; 5], color: u32) {
        for (dy, row) in rows.into_iter().enumerate() {
            for dx in 0..3 {
                if row & (4 >> dx) != 0 {
                    self.rect(x + dx as f32, y + dy as f32, 1.0, 1.0, color);
                }
            }
        }
    }
}

fn stepped(c: &mut Canvas<'_>, r: [f32; 4], step: f32, color: u32) {
    let [x0, y0, x1, y1] = r;
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let s = step.min((x1 - x0) * 0.25).min((y1 - y0) * 0.25);
    c.rect(x0 + 2.0 * s, y0, x1 - 2.0 * s, y1, color);
    c.rect(x0 + s, y0 + s, x1 - s, y1 - s, color);
    c.rect(x0, y0 + 2.0 * s, x1, y1 - 2.0 * s, color);
}

/// Stepped parchment edge with a warm lower bevel; selection adds a lime inner seam.
pub fn panel(c: &mut Canvas<'_>, r: [f32; 4], fill: u32, highlight: bool, opacity: f32) {
    let f = |color: u32| crate::style::fade(color, opacity);
    let [x0, y0, x1, y1] = r;
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let p = ((x1 - x0).min(y1 - y0) / 48.0).clamp(0.5, 2.0);
    stepped(c, r, p, f(INK));
    stepped(c, [x0 + p, y0 + p, x1 - p, y1 - p], p, f(SHADE));
    stepped(c, [x0 + p, y0 + p, x1 - p, y1 - 3.0 * p], p, f(fill));
    let seam = if highlight { LIME } else { LIGHT };
    if x1 - x0 > 8.0 * p && y1 - y0 > 8.0 * p {
        c.rect(x0 + 3.0 * p, y0 + p, x1 - 3.0 * p, y0 + 2.0 * p, f(seam));
        c.rect(x0 + p, y0 + 3.0 * p, x0 + 2.0 * p, y1 - 3.0 * p, f(seam));
    }
}

/// Paint a compact raised control, leaving hit testing and text to its caller.
pub fn button(c: &mut Canvas<'_>, r: [f32; 4], fill: u32, hover: bool, opacity: f32) {
    panel(c, r, fill, hover, opacity);
}

/// A sparse cluster of grass rooted at the lower edge of the supplied rectangle.
pub fn grass(c: &mut Canvas<'_>, r: [f32; 4], opacity: f32) {
    let mut p = Pixels::new(c, r, 22.0, 10.0, opacity);
    for (x, y, w, h, color) in [
        (0., 7., 22., 3., GREEN),
        (1., 2., 2., 7., LIME),
        (4., 5., 3., 4., GREEN),
        (8., 0., 2., 9., GREEN),
        (10., 4., 2., 5., LIME),
        (14., 6., 2., 3., LIME),
        (17., 3., 2., 6., GREEN),
        (19., 6., 3., 3., LIME),
    ] {
        p.rect(x, y, w, h, color);
    }
}

/// A small four-point purple separator. Its entire footprint is `size` squared.
pub fn ornament(c: &mut Canvas<'_>, x: f32, y: f32, size: f32, opacity: f32) {
    let mut p = Pixels::new(c, [x, y, x + size, y + size], 7.0, 7.0, opacity);
    p.rect(3., 0., 1., 7., PURPLE);
    p.rect(2., 1., 3., 5., PURPLE);
    p.rect(1., 2., 5., 3., PURPLE);
    p.rect(0., 3., 7., 1., PURPLE);
    p.rect(3., 2., 1., 1., LIGHT);
}

/// Original 32-pixel illustrations, aspect-preserving and centered inside `r`.
pub fn icon(c: &mut Canvas<'_>, kind: Icon, r: [f32; 4], opacity: f32) {
    let mut p = Pixels::new(c, r, 32.0, 32.0, opacity);
    match kind {
        Icon::Keys => {
            for (x, y, letter) in [
                (11., 3., [5, 5, 5, 7, 5]),
                (2., 15., [2, 5, 7, 5, 5]),
                (11., 15., [7, 4, 7, 1, 7]),
                (20., 15., [6, 5, 5, 5, 6]),
            ] {
                p.tile(x, y, 10., 12., STEEL_DARK);
                p.rect(x + 1., y + 1., 8., 8., STEEL);
                p.rect(x + 2., y + 1., 5., 1., STEEL_LIGHT);
                p.letter(x + 3., y + 3., letter, INK);
            }
        }
        Icon::Fps | Icon::Monitor => {
            p.tile(2., 5., 28., 19., STEEL_DARK);
            p.rect(3., 6., 26., 1., STEEL_LIGHT);
            p.rect(5., 8., 22., 12., INK);
            p.rect(13., 24., 6., 3., INK);
            p.rect(10., 27., 12., 2., STEEL_DARK);
            if kind == Icon::Fps {
                p.letter(9., 11., [7, 4, 6, 4, 4], LIGHT);
                p.letter(14., 11., [6, 5, 6, 4, 4], LIME);
                p.letter(19., 11., [7, 4, 7, 1, 7], LIME);
            } else {
                p.rect(7., 10., 17., 8., PAPER);
            }
        }
        Icon::Mouse => {
            p.tile(7., 3., 18., 26., STEEL_DARK);
            p.tile(5., 8., 22., 16., STEEL);
            p.rect(9., 5., 14., 6., STEEL_LIGHT);
            p.rect(15., 4., 1., 13., INK);
            p.rect(7., 16., 19., 1., INK);
            p.rect(14., 8., 3., 6., GREEN);
            p.rect(15., 8., 1., 4., LIME);
            p.rect(8., 19., 2., 4., STEEL_LIGHT);
        }
        Icon::Sprint => {
            for (x, y, w) in [(1., 9., 8.), (0., 15., 6.), (3., 21., 5.)] {
                p.rect(x, y, w, 2., LIME);
            }
            p.tile(19., 2., 10., 10., WOOD_DARK);
            p.rect(20., 6., 8., 5., 0xFFD9_9C70);
            p.rect(25., 7., 1., 1., INK);
            p.rect(18., 12., 8., 9., INK);
            p.rect(18., 12., 7., 7., 0xFF20_ABAC);
            p.tile(11., 14., 7., 5., 0xFFD9_9C70);
            p.tile(25., 16., 6., 5., 0xFFD9_9C70);
            p.tile(12., 21., 8., 5., 0xFF66_518C);
            p.tile(20., 23., 7., 5., 0xFF66_518C);
            p.rect(10., 25., 7., 3., WOOD_DARK);
            p.rect(24., 27., 6., 3., WOOD_DARK);
        }
        Icon::Armor => {
            p.tile(4., 4., 9., 12., 0xFF2C_AFAE);
            p.tile(19., 4., 9., 12., 0xFF2C_AFAE);
            p.tile(9., 9., 14., 20., 0xFF2C_AFAE);
            p.rect(6., 6., 5., 7., 0xFF63_F0DF);
            p.rect(21., 6., 5., 7., 0xFF63_F0DF);
            p.rect(11., 10., 10., 15., 0xFF63_F0DF);
            p.rect(12., 12., 3., 8., 0xFFCA_FFF4);
            p.rect(15., 10., 4., 3., 0xFFCA_FFF4);
            p.rect(11., 26., 10., 1., 0xFF1B_737B);
        }
        Icon::Potions => {
            for (x, y, liquid) in [
                (1., 10., 0xFFDD_3548),
                (12., 5., 0xFFAD_43CB),
                (23., 10., 0xFF57_9AE8),
            ] {
                bottle(&mut p, x, y, liquid);
            }
        }
        Icon::Cube => {
            p.tile(5., 8., 22., 19., WOOD_DARK);
            p.rect(6., 13., 10., 12., WOOD);
            p.rect(16., 13., 10., 12., MUTED);
            p.rect(7., 6., 18., 8., GREEN);
            p.rect(9., 4., 14., 2., GREEN);
            p.rect(8., 7., 15., 4., LIME);
            p.rect(7., 11., 3., 5., LIME);
            p.rect(12., 12., 2., 3., GREEN);
            p.rect(8., 20., 3., 2., WOOD_DARK);
            p.rect(20., 17., 3., 3., STEEL);
        }
        Icon::Sliders => {
            for (y, x) in [(8., 9.), (15., 21.), (22., 13.)] {
                p.rect(3., y + 1., 26., 2., INK);
                p.tile(x - 2., y - 2., 6., 7., PAPER);
                p.rect(x, y, 2., 3., WOOD);
            }
        }
        Icon::Layers => {
            for y in [19., 13., 7.] {
                p.rect(5., y, 22., 5., INK);
                p.rect(9., y - 2., 14., 9., INK);
                p.rect(12., y - 4., 8., 13., INK);
                p.rect(7., y + 1., 18., 2., PAPER);
                p.rect(11., y - 1., 10., 6., PAPER);
            }
        }
        Icon::Gear => {
            p.tile(7., 7., 18., 18., INK);
            for (x, y, w, h) in [
                (13., 2., 6., 28.),
                (2., 13., 28., 6.),
                (5., 5., 5., 5.),
                (22., 5., 5., 5.),
                (5., 22., 5., 5.),
                (22., 22., 5., 5.),
            ] {
                p.rect(x, y, w, h, INK);
            }
            p.tile(10., 10., 12., 12., PAPER);
        }
        Icon::Brush => {
            for i in 0..5 {
                p.rect(12. + i as f32 * 2., 14. - i as f32 * 2., 5., 5., INK);
            }
            p.rect(14., 14., 3., 3., WOOD_LIGHT);
            p.tile(5., 18., 10., 10., GREEN);
            p.rect(4., 26., 8., 3., LIME);
            p.rect(7., 20., 3., 4., LIME);
        }
    }
}

fn bottle(p: &mut Pixels<'_, '_>, x: f32, y: f32, liquid: u32) {
    p.tile(x + 2., y, 6., 4., WOOD_LIGHT);
    p.rect(x + 3., y + 4., 4., 6., INK);
    p.rect(x + 4., y + 4., 2., 5., STEEL_LIGHT);
    p.tile(x, y + 9., 10., 12., STEEL_LIGHT);
    p.rect(x + 2., y + 12., 6., 7., liquid);
    p.rect(x + 2., y + 11., 2., 4., LIGHT);
    p.rect(x + 6., y + 16., 2., 2., 0x55FF_FFFF);
}

/// Small workbench still life, centered as a 72 by 30 pixel arrangement.
/// Chest, crafting table, anvil, hanging lantern and flowering terracotta pot.
pub fn header_props(c: &mut Canvas<'_>, r: [f32; 4], opacity: f32) {
    let mut p = Pixels::new(c, r, 72.0, 30.0, opacity);
    p.rect(1., 28., 70., 2., GREEN);
    // Chest: warm lid, recessed body, iron latch.
    p.tile(4., 19., 18., 10., WOOD);
    p.rect(5., 20., 16., 2., WOOD_LIGHT);
    p.rect(5., 23., 16., 1., WOOD_DARK);
    p.rect(12., 22., 3., 5., INK);
    p.rect(13., 23., 1., 3., STEEL_LIGHT);
    // Workbench: end grain and a deliberately hand-drawn 2x2 tooling grid.
    p.tile(24., 17., 14., 12., WOOD);
    p.rect(25., 18., 12., 3., WOOD_LIGHT);
    for x in [28., 33.] {
        p.rect(x, 18., 1., 3., WOOD_DARK);
    }
    p.rect(25., 20., 12., 1., WOOD_DARK);
    p.rect(26., 23., 2., 6., WOOD_DARK);
    p.rect(34., 23., 2., 6., WOOD_DARK);
    // Anvil: broad stepped horn and small foot.
    p.tile(40., 17., 19., 5., STEEL_DARK);
    p.rect(42., 18., 15., 1., STEEL);
    p.rect(46., 22., 7., 4., INK);
    p.tile(42., 26., 15., 3., STEEL_DARK);
    // Timber lantern bracket.
    p.rect(65., 1., 3., 28., WOOD_DARK);
    p.rect(48., 1., 20., 3., WOOD);
    p.rect(49., 1., 17., 1., WOOD_LIGHT);
    p.rect(62., 4., 3., 3., WOOD);
    p.rect(60., 6., 3., 3., WOOD);
    p.rect(53., 4., 1., 5., INK);
    p.tile(49., 9., 9., 9., WOOD_DARK);
    p.rect(51., 10., 5., 6., 0xFFFF_BB48);
    p.rect(52., 11., 2., 4., LIGHT);
    // Flower pot behind the chest.
    p.tile(9., 14., 9., 5., WOOD);
    p.rect(12., 8., 1., 6., GREEN);
    p.rect(16., 5., 1., 9., GREEN);
    p.rect(10., 9., 5., 3., PURPLE);
    p.rect(14., 4., 5., 3., PURPLE);
    p.rect(11., 10., 1., 1., LIGHT);
    p.rect(15., 5., 1., 1., LIGHT);
    p.rect(9., 12., 3., 1., LIME);
    p.rect(17., 10., 3., 1., GREEN);
    for (x, y) in [(1., 25.), (21., 26.), (38., 27.), (69., 26.)] {
        p.rect(x, y, 1., 30. - y, LIME);
    }
}

/// A five-pixel favourite star: filled purple when chosen, a pale outline otherwise.
pub fn star(c: &mut Canvas<'_>, r: [f32; 4], chosen: bool, opacity: f32) {
    let mut p = Pixels::new(c, r, 9.0, 9.0, opacity);
    let (edge, fill) = if chosen {
        (INK, PURPLE)
    } else {
        (MUTED, LIGHT)
    };
    for (x, y, w, h) in [
        (4., 0., 1., 9.),
        (0., 3., 9., 2.),
        (2., 2., 5., 5.),
        (1., 7., 2., 2.),
        (6., 7., 2., 2.),
    ] {
        p.rect(x, y, w, h, edge);
    }
    for (x, y, w, h) in [(4., 1., 1., 7.), (1., 4., 7., 1.), (3., 3., 3., 3.)] {
        p.rect(x, y, w, h, fill);
    }
}

/// A 20 by 10 switch: a lime track with a cream knob on the right when on,
/// a sand track with its knob on the left when off; `on` slides between.
pub fn pill(c: &mut Canvas<'_>, x: f32, y: f32, on: f32, opacity: f32) {
    let on = on.clamp(0.0, 1.0);
    let f = |color: u32| crate::style::fade(color, opacity);
    let track = if on >= 0.5 { LIME } else { SHADE };
    stepped(c, [x, y, x + 20.0, y + 10.0], 1.0, f(INK));
    stepped(c, [x + 1.0, y + 1.0, x + 19.0, y + 9.0], 1.0, f(track));
    let kx = x + 2.0 + 8.0 * on;
    stepped(c, [kx, y + 2.0, kx + 8.0, y + 8.0], 1.0, f(LIGHT));
}
