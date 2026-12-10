//! Screen-space interface in vanilla GUI pixels: `ScaledResolution`,
//! `Gui.drawRect`, `drawGradientRect`, `drawTexturedModalRect` and
//! `FontRenderer`. It draws after the world into a non-sRGB view of the
//! drawable, so translucent overlays blend in gamma space as 1.8.9's do.
use horizon_assets_189::{Assets, Texture};
use std::{collections::BTreeMap, error::Error, sync::Arc};

/// Atlas layers are 256 pixels square: the GUI sheets and unicode pages.
pub const ATLAS: u32 = 256;
pub const ASCII: u32 = 0;
pub const ICONS: u32 = 1;
pub const WIDGETS: u32 = 2;
pub const INVENTORY: u32 = 3;
pub const CHEST: u32 = 4;
pub const HOPPER: u32 = 5;
pub const DISPENSER: u32 = 6;
pub const CRAFTING: u32 = 7;
pub const FURNACE: u32 = 8;
/// The title screen's four side panorama faces, in layers 9 to 12.
pub const PANORAMA: u32 = 9;
/// `GuiScreenResourcePacks`' arrows.
pub const RESOURCE_PACKS: u32 = 13;
/// `drawBackground`'s dirt tile.
pub const OPTIONS_BACKGROUND: u32 = 14;
const SHEETS: [(&str, u32); 15] = [
    ("minecraft:font/ascii", ASCII),
    ("minecraft:gui/icons", ICONS),
    ("minecraft:gui/widgets", WIDGETS),
    ("minecraft:gui/container/inventory", INVENTORY),
    ("minecraft:gui/container/generic_54", CHEST),
    ("minecraft:gui/container/hopper", HOPPER),
    ("minecraft:gui/container/dispenser", DISPENSER),
    ("minecraft:gui/container/crafting_table", CRAFTING),
    ("minecraft:gui/container/furnace", FURNACE),
    ("minecraft:gui/title/background/panorama_0", PANORAMA),
    ("minecraft:gui/title/background/panorama_1", PANORAMA + 1),
    ("minecraft:gui/title/background/panorama_2", PANORAMA + 2),
    ("minecraft:gui/title/background/panorama_3", PANORAMA + 3),
    ("minecraft:gui/resource_packs", RESOURCE_PACKS),
    ("minecraft:gui/options_background", OPTIONS_BACKGROUND),
];
const FIXED_LAYERS: u32 = 16;
/// A fixed layer nothing writes: glyphs of absent pages sample transparency.
const EMPTY_LAYER: u32 = FIXED_LAYERS - 1;
const PAGE_LAYERS: u32 = 64;
/// Layers for system-font glyphs (`sysfont`), after the unicode pages.
const SYSTEM_LAYERS: u32 = 16;
/// Layers for covers and pack icons: 64 cells of 128 pixels each.
const ICON_LAYERS: u32 = 16;
const ICON_BASE: u32 = FIXED_LAYERS + PAGE_LAYERS + SYSTEM_LAYERS;
const ICON_CELL: u32 = 128;
const ICON_CELLS: u32 = (ATLAS / ICON_CELL) * (ATLAS / ICON_CELL);
pub const LAYERS: u32 = FIXED_LAYERS + PAGE_LAYERS + SYSTEM_LAYERS + ICON_LAYERS;
/// Vertex `layer` flag: coverage-alpha text, exempt from the alpha test.
pub const SMOOTH: u32 = 0x2000_0000;
/// Vertex `layer` flag: sample the 128-pixel entity/item array instead.
pub const ENTITY: u32 = 0x8000_0000;
pub const UNTEXTURED: u32 = u32::MAX;
/// With an entity layer: the enchantment glint over that item icon.
pub const GLINT: u32 = 0x4000_0000;

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 2],
    pub uv: [f32; 2],
    pub layer: u32,
    /// Gamma-space RGBA, multiplied with the texel.
    pub color: [f32; 4],
}

/// `FontRenderer`'s ascii.png order; NULs are unused cells.
const ASCII_CHARS: &str = "ÀÁÂÈÊËÍÓÔÕÚßãõğİıŒœŞşŴŵžȇ\0\0\0\0\0\0\0 !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~\0ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜø£Ø×ƒáíóúñÑªº¿®¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αβΓπΣσμτΦΘΩδ∞∅∈∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\0";

pub(crate) fn ascii_index(c: char) -> Option<usize> {
    let code = c as u32;
    if (32..127).contains(&code) {
        return Some(code as usize);
    }
    if c == '\0' {
        return None;
    }
    ASCII_CHARS.chars().position(|a| a == c)
}

/// `FontRenderer.colorCode`: sixteen colours, then their shadows.
pub(crate) fn color_code(index: usize) -> [f32; 3] {
    let i = index as u32;
    let j = (i >> 3 & 1) * 85;
    let mut r = (i >> 2 & 1) * 170 + j;
    let mut g = (i >> 1 & 1) * 170 + j;
    let mut b = (i & 1) * 170 + j;
    if i == 6 {
        r += 85;
    }
    if i >= 16 {
        (r, g, b) = (r / 4, g / 4, b / 4);
    }
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0]
}

/// `0xAARRGGBB` to gamma RGBA.
pub fn argb(color: u32) -> [f32; 4] {
    [
        (color >> 16 & 255) as f32 / 255.0,
        (color >> 8 & 255) as f32 / 255.0,
        (color & 255) as f32 / 255.0,
        (color >> 24) as f32 / 255.0,
    ]
}

/// Owned-jar sheets, fonts and language for the interface.
pub struct Resources {
    pub language: Arc<BTreeMap<String, String>>,
    widths: [u8; 256],
    /// ascii.png cells by advance, for obfuscated text.
    by_width: Vec<Vec<u16>>,
    glyph_sizes: Vec<u8>,
    sheets: Vec<(u32, Texture)>,
    pages: Vec<Option<Vec<u8>>>,
    /// The game's `pack.png`, for the packs screen's Default entry.
    pub default_icon: Option<Vec<u8>>,
    /// `misc/unknown_pack`, for packs without one.
    pub unknown_icon: Option<Vec<u8>>,
}

impl Resources {
    pub fn load(assets: &Assets) -> Result<Self, Box<dyn Error>> {
        let mut sheets = Vec::new();
        let mut widths = [6u8; 256];
        for (name, layer) in SHEETS {
            // A pack's HD sheet is averaged to the jar's size: every UV in
            // the interface is laid out in vanilla pixels.
            let texture = assets.texture_at_vanilla_size(name)?;
            if texture.width > ATLAS || texture.height > ATLAS {
                return Err(format!("{name} exceeds the interface atlas").into());
            }
            if layer == ASCII {
                widths = crate::models::glyph_widths(&texture.rgba, texture.width);
            }
            sheets.push((layer, texture));
        }
        let glyph_sizes = assets.read("font/glyph_sizes.bin", 1 << 16)?;
        if glyph_sizes.len() != 1 << 16 {
            return Err("glyph_sizes.bin is not 65536 bytes".into());
        }
        let pages = (0..=255u8)
            .map(|page| {
                assets
                    .read(
                        &format!("textures/font/unicode_page_{page:02x}.png"),
                        1 << 20,
                    )
                    .ok()
            })
            .collect();
        let mut by_width = vec![Vec::new(); 17];
        for (index, c) in ASCII_CHARS.chars().enumerate() {
            if c != '\0' && c != ' ' {
                by_width[usize::from(widths[index]).min(16)].push(index as u16);
            }
        }
        let mut language = assets.language()?;
        language.extend(serde_json::from_str::<BTreeMap<String, String>>(
            include_str!("pvp_lang.json"),
        )?);
        Ok(Self {
            language: Arc::new(language),
            widths,
            by_width,
            glyph_sizes,
            sheets,
            pages,
            default_icon: assets.default_pack_icon(),
            unknown_icon: assets.read("textures/misc/unknown_pack.png", 1 << 20).ok(),
        })
    }

    /// `glyph_sizes.bin`: each unicode glyph's first and last column.
    pub fn glyph_sizes(&self) -> &[u8] {
        &self.glyph_sizes
    }

    /// `unicode_page_XX.png` as read, if the font has that page.
    pub fn page_png(&self, page: u8) -> Option<&[u8]> {
        self.pages.get(usize::from(page))?.as_deref()
    }

    /// `I18n.format` without arguments: the key itself when absent.
    pub fn translate<'a>(&'a self, key: &'a str) -> &'a str {
        self.language.get(key).map_or(key, String::as_str)
    }

    /// `FontRenderer.getCharWidth`.
    pub fn char_width(&self, c: char) -> i32 {
        match c {
            '§' => -1,
            ' ' => 4,
            _ => match ascii_index(c) {
                Some(index) => i32::from(self.widths[index]),
                None => {
                    let size = self.glyph_sizes.get(c as usize).copied().unwrap_or(0);
                    if size == 0 {
                        0
                    } else {
                        let (start, end) = (i32::from(size >> 4), i32::from(size & 15) + 1);
                        (end - start) / 2 + 1
                    }
                }
            },
        }
    }

    /// `FontRenderer.getStringWidth`, including its quirk that colour codes
    /// do not end bold.
    pub fn width(&self, text: &str) -> i32 {
        let mut width = 0;
        let mut bold = false;
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            let mut w = self.char_width(c);
            if w < 0 {
                match chars.next() {
                    Some('l' | 'L') => bold = true,
                    Some('r' | 'R') => bold = false,
                    _ => {}
                }
                w = 0;
            }
            width += w;
            if bold && w > 0 {
                width += 1;
            }
        }
        width
    }

    /// `FontRenderer.sizeStringToWidth`: characters that fit, preferring the
    /// last space; a newline always ends the line.
    fn fit(&self, chars: &[char], width: i32) -> usize {
        let (mut used, mut space, mut bold) = (0, None, false);
        let mut k = 0;
        while k < chars.len() {
            let c = chars[k];
            match c {
                '\n' => {
                    return k;
                }
                '§' if k + 1 < chars.len() => {
                    k += 1;
                    match chars[k] {
                        'l' | 'L' => bold = true,
                        'r' | 'R' => bold = false,
                        c if c.is_ascii_hexdigit() => bold = false,
                        _ => {}
                    }
                }
                _ => {
                    if c == ' ' {
                        space = Some(k);
                    }
                    used += self.char_width(c).max(0);
                    if bold {
                        used += 1;
                    }
                }
            }
            if used > width {
                break;
            }
            k += 1;
        }
        match space {
            Some(space) if k != chars.len() && space < k => space,
            _ => k,
        }
    }

    /// `FontRenderer.wrapFormattedStringToWidth` with a tag per character:
    /// each continuation line starts with the formatting still in effect.
    pub fn wrap(&self, text: &str, tags: &[u16], width: i32) -> Vec<(String, Vec<u16>)> {
        let mut chars: Vec<char> = text.chars().collect();
        let mut tags: Vec<u16> = tags.to_vec();
        tags.resize(chars.len(), 0);
        let mut lines = Vec::new();
        loop {
            let end = self.fit(&chars, width).min(chars.len());
            if end >= chars.len() || lines.len() >= 64 {
                lines.push((chars.iter().collect(), tags));
                return lines;
            }
            let skip = usize::from(matches!(chars.get(end), Some(' ' | '\n')));
            // Always progress, even when one glyph is wider than the line.
            let end = if skip == 0 { end.max(1) } else { end };
            let head: String = chars[..end].iter().collect();
            let carry: Vec<char> = format_codes(&head).chars().collect();
            let mut next = carry.clone();
            next.extend_from_slice(&chars[(end + skip).min(chars.len())..]);
            let mut next_tags = vec![0; carry.len()];
            next_tags.extend_from_slice(&tags[(end + skip).min(tags.len())..]);
            lines.push((head, tags[..end].to_vec()));
            chars = next;
            tags = next_tags;
        }
    }

    /// `FontRenderer.trimStringToWidth` from the start, ignoring formatting.
    pub fn trim(&self, text: &str, width: i32) -> String {
        let mut out = String::new();
        let mut used = 0;
        for c in text.chars() {
            used += self.char_width(c).max(0);
            if used > width {
                break;
            }
            out.push(c);
        }
        out
    }
}

/// `FontRenderer.getFormatFromString`: the last colour and the styles after it.
pub fn format_codes(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '§' {
            continue;
        }
        match chars.next() {
            Some(code) if code.is_ascii_hexdigit() => {
                out = format!("§{code}");
            }
            Some(code @ ('k'..='o' | 'K'..='O' | 'r' | 'R')) => {
                out.push('§');
                out.push(code);
            }
            _ => {}
        }
    }
    out
}

/// `ScaledResolution` with automatic GUI scale on the logical (point) size,
/// as LWJGL 2 sees a Retina window, then rendered at backing resolution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// Physical pixels per GUI pixel.
    pub factor: f64,
    pub width: f32,
    pub height: f32,
    physical: (u32, u32),
}

impl Layout {
    /// Reference artwork uses physical dimensions without vanilla's logical
    /// size rounding, avoiding a one-pixel stretch on odd window sizes.
    pub fn precise_size(&self) -> (f32, f32) {
        (
            self.physical.0 as f32 / self.factor as f32,
            self.physical.1 as f32 / self.factor as f32,
        )
    }

    pub fn new(physical: (u32, u32), backing: f64, gui_scale: u32) -> Self {
        let backing = if backing.is_finite() && backing > 0.0 {
            backing
        } else {
            1.0
        };
        let logical = (
            (f64::from(physical.0) / backing).round().max(1.0) as u32,
            (f64::from(physical.1) / backing).round().max(1.0) as u32,
        );
        let limit = if gui_scale == 0 { 1000 } else { gui_scale };
        let mut scale = 1;
        while scale < limit && logical.0 / (scale + 1) >= 320 && logical.1 / (scale + 1) >= 240 {
            scale += 1;
        }
        let factor = f64::from(scale) * backing;
        Self {
            factor,
            width: (f64::from(physical.0) / factor).ceil() as f32,
            height: (f64::from(physical.1) / factor).ceil() as f32,
            physical,
        }
    }

    /// Window pixels to whole GUI pixels, as `Mouse.getX() * w / displayWidth`.
    pub fn gui(&self, cursor: (f64, f64)) -> (f32, f32) {
        (
            (cursor.0 / self.factor).floor() as f32,
            (cursor.1 / self.factor).floor() as f32,
        )
    }

    /// Clip-space scale for the vertex shader.
    fn scale(&self) -> [f32; 2] {
        [
            (2.0 * self.factor / f64::from(self.physical.0.max(1))) as f32,
            (2.0 * self.factor / f64::from(self.physical.1.max(1))) as f32,
        ]
    }
}

/// A finished poster page: page, the posters in its cells, its mip levels.
type PageBuild = (u32, Vec<Option<u64>>, Result<Vec<Vec<u8>>, String>);
type ArtUpload = (u32, Vec<Vec<u8>>, Option<(u32, Vec<Option<u64>>)>);

/// Unicode font pages resident in atlas layers, and the system font's
/// glyph cache in the layers after them.
pub struct Pages {
    resident: Vec<Option<u32>>,
    next: u32,
    pub system: std::cell::RefCell<crate::sysfont::SystemFont>,
    icons: std::cell::RefCell<Icons>,
    /// Art layers something drew from; uploaded ones draw, the rest load.
    art: std::cell::Cell<[bool; crate::art::LAYERS as usize]>,
    /// Art layers uploaded so far.
    art_resident: std::cell::Cell<[bool; crate::art::LAYERS as usize]>,
    /// The posters in view and the poster pages that hold them.
    pub posters: std::cell::RefCell<crate::art::PosterBook>,
}

/// Pack icons resident in the icon layers, least recently drawn replaced.
#[derive(Default)]
struct Icons {
    /// Per cell: key, last frame drawn, and the image's size.
    cells: Vec<Option<(u64, u64, [u32; 2])>>,
    frame: u64,
    /// Decoded icons to upload: layer, corner in it, image.
    pending: Vec<(u32, [u32; 2], Texture)>,
}

/// Layer and corner of an icon cell.
fn icon_cell(index: usize) -> (u32, [u32; 2]) {
    let index = index as u32;
    let (layer, cell) = (index / ICON_CELLS, index % ICON_CELLS);
    let across = ATLAS / ICON_CELL;
    (
        ICON_BASE + layer,
        [cell % across * ICON_CELL, cell / across * ICON_CELL],
    )
}

/// An icon at most one cell big: halved while it divides, else nearest
/// sampled down.
fn icon_image(png: &[u8]) -> Option<Texture> {
    let mut image = Assets::decode_png(png).ok()?;
    if image.width == 0 || image.height == 0 {
        return None;
    }
    while image.width > ICON_CELL || image.height > ICON_CELL {
        let (w, h) = (image.width / 2, image.height / 2);
        if image.width % 2 == 0 && image.height % 2 == 0 && w > 0 && h > 0 {
            image = horizon_assets_189::downscale(image, w, h);
        } else {
            let scale = ICON_CELL as f32 / image.width.max(image.height) as f32;
            let w = ((image.width as f32 * scale) as u32).clamp(1, ICON_CELL);
            let h = ((image.height as f32 * scale) as u32).clamp(1, ICON_CELL);
            let mut rgba = Vec::with_capacity((w * h * 4) as usize);
            for y in 0..h {
                let sy = (y * image.height / h).min(image.height - 1);
                for x in 0..w {
                    let sx = (x * image.width / w).min(image.width - 1);
                    let at = ((sy * image.width + sx) * 4) as usize;
                    rgba.extend_from_slice(&image.rgba[at..at + 4]);
                }
            }
            image = Texture {
                width: w,
                height: h,
                rgba,
            };
        }
    }
    Some(image)
}

impl Default for Pages {
    fn default() -> Self {
        Self {
            resident: vec![None; 256],
            next: FIXED_LAYERS,
            system: std::cell::RefCell::new(crate::sysfont::SystemFont::new(
                FIXED_LAYERS + PAGE_LAYERS,
                SYSTEM_LAYERS,
                ATLAS,
            )),
            icons: std::cell::RefCell::new(Icons {
                cells: vec![None; (ICON_LAYERS * ICON_CELLS) as usize],
                ..Icons::default()
            }),
            art: std::cell::Cell::new([false; crate::art::LAYERS as usize]),
            art_resident: std::cell::Cell::new([false; crate::art::LAYERS as usize]),
            posters: std::cell::RefCell::default(),
        }
    }
}

/// A bilinear map from a rectangle onto four corners (top left, top right,
/// bottom right, bottom left): what is drawn inside the rectangle lands on a
/// tilted, perspective-squeezed surface, such as a poster on the shelf.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Warp {
    pub from: [f32; 4],
    pub to: [[f32; 2]; 4],
}

impl Warp {
    pub fn map(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        let [x0, y0, x1, y1] = self.from;
        let u = (x - x0) / (x1 - x0).max(1e-3);
        let v = (y - y0) / (y1 - y0).max(1e-3);
        let [a, b, c, d] = self.to;
        std::array::from_fn(|i| {
            let top = a[i] + (b[i] - a[i]) * u;
            let bottom = d[i] + (c[i] - d[i]) * u;
            top + (bottom - top) * v
        })
    }
}

/// Builds one frame's interface geometry.
pub struct Canvas<'a> {
    pub res: &'a Resources,
    pub layout: Layout,
    /// `FontRenderer.fontRandom` stand-in for obfuscated text, per tick.
    pub tick: u64,
    /// `GlStateManager.scale` for the next draws, such as the death title.
    /// Added after `scale`, in GUI pixels: scaling about a point.
    pub shift: [f32; 2],
    pub scale: f32,
    /// Bends the next draws onto four corners, after `scale` and `shift`.
    pub warp: Option<Warp>,
    pub out: Vec<Vertex>,
    /// Drawn first with the inverting blend of the crosshair.
    pub inverted: Vec<Vertex>,
    /// Glass under the interface (0) and under the overlay (1).
    glass: [Vec<crate::glass::Panel>; 2],
    /// `out` length where the overlay begins.
    split: Option<usize>,
    pages: &'a Pages,
    missing: Vec<u8>,
}

#[derive(Clone, Copy, Default)]
struct Style {
    obfuscated: bool,
    bold: bool,
    strikethrough: bool,
    underline: bool,
    italic: bool,
}

impl<'a> Canvas<'a> {
    pub fn new(res: &'a Resources, layout: Layout, tick: u64, pages: &'a Pages) -> Self {
        pages.system.borrow_mut().start_frame();
        Self {
            res,
            layout,
            tick,
            scale: 1.0,
            shift: [0.0; 2],
            warp: None,
            out: Vec::with_capacity(16 * 1024),
            inverted: Vec::new(),
            glass: Default::default(),
            split: None,
            pages,
            missing: Vec::new(),
        }
    }

    fn quad(
        &mut self,
        inverted: bool,
        corners: [[f32; 2]; 4],
        uv: [[f32; 2]; 4],
        layer: u32,
        color: [f32; 4],
    ) {
        let (scale, shift, warp) = (self.scale, self.shift, self.warp);
        let out = if inverted {
            &mut self.inverted
        } else {
            &mut self.out
        };
        for i in [0, 1, 2, 0, 2, 3] {
            let p = [
                corners[i][0] * scale + shift[0],
                corners[i][1] * scale + shift[1],
            ];
            out.push(Vertex {
                position: warp.map_or(p, |w| w.map(p)),
                uv: uv[i],
                layer,
                color,
            });
        }
    }

    /// Physical pixels per GUI pixel under the current `scale`.
    fn system_factor(&self) -> f32 {
        self.layout.factor as f32 * self.scale
    }

    /// Physical pixels for `size` GUI pixels of system-font text, rasterised
    /// at the current `scale` so scaled text stays sharp.
    fn system_pixels(&self, size: f32) -> u32 {
        (size * self.system_factor()).round().max(4.0) as u32
    }

    /// Width in GUI pixels of system-font text (the Minecraft font's width
    /// when the system font is missing).
    pub fn system_width(&self, text: &str, size: f32, weight: crate::sysfont::Weight) -> f32 {
        let mut font = self.pages.system.borrow_mut();
        if !font.available() {
            return self.res.width(text) as f32;
        }
        let pixels = self.system_pixels(size);
        let advance: f32 = text
            .chars()
            .filter_map(|c| font.glyph(pixels, weight, c))
            .map(|g| g.advance)
            .sum();
        advance / self.system_factor()
    }

    /// San Francisco text whose line box starts at (x, y) and is `size` GUI
    /// pixels tall, snapped to physical pixels. Returns its width.
    pub fn system_text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        weight: crate::sysfont::Weight,
        color: u32,
    ) -> f32 {
        // `quad` applies `scale`; glyphs are placed in unscaled GUI units.
        let factor = self.system_factor();
        let pixels = self.system_pixels(size);
        let mut quads = Vec::new();
        let width = {
            let mut font = self.pages.system.borrow_mut();
            if !font.available() {
                drop(font);
                let top = (y + (size - 8.0) / 2.0).floor();
                return self.text(text, x, top, color, false);
            }
            let (ascent, descent) = font.metrics(pixels, weight);
            // Centre the font's ascent plus descent in the line box.
            let line = size * factor;
            let baseline = (y * factor + (line - ascent - descent) / 2.0 + ascent).round();
            let start = (x * factor).round();
            let mut pen = start;
            for c in text.chars() {
                let Some(glyph) = font.glyph(pixels, weight, c) else {
                    continue;
                };
                if glyph.layer != u32::MAX {
                    let left = (pen + glyph.left).round();
                    let top = baseline + glyph.top.round();
                    quads.push((left, top, glyph));
                }
                pen += glyph.advance;
            }
            (pen - start) / factor
        };
        let color = argb(color);
        let s = 1.0 / ATLAS as f32;
        for (left, top, glyph) in quads {
            let (x0, y0) = (left / factor, top / factor);
            let (w, h) = (glyph.size[0] as f32, glyph.size[1] as f32);
            let (x1, y1) = (x0 + w / factor, y0 + h / factor);
            let (u0, v0) = (glyph.at[0] as f32 * s, glyph.at[1] as f32 * s);
            let (u1, v1) = (u0 + w * s, v0 + h * s);
            self.quad(
                false,
                [[x0, y0], [x1, y0], [x1, y1], [x0, y1]],
                [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
                glyph.layer | SMOOTH,
                color,
            );
        }
        width
    }

    /// A liquid-glass panel under what is drawn next in this layer.
    pub fn glass(&mut self, panel: crate::glass::Panel) {
        let (scale, shift) = (self.scale, self.shift);
        let mut panel = panel;
        for (i, v) in panel.rect.iter_mut().enumerate() {
            *v = *v * scale + shift[i % 2];
        }
        panel.radius *= scale;
        self.glass[usize::from(self.split.is_some())].push(panel);
    }

    /// Start the overlay: later glass frosts everything drawn so far.
    pub fn overlay(&mut self) {
        self.split.get_or_insert(self.out.len());
    }

    /// This frame's glass layers and the overlay's start in `out`.
    pub fn take_glass(&mut self) -> ([Vec<crate::glass::Panel>; 2], Option<usize>) {
        (std::mem::take(&mut self.glass), self.split)
    }

    /// `Gui.drawRect` with a `0xAARRGGBB` colour; corners in any order.
    pub fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, color: u32) {
        self.gradient(x0, y0, x1, y1, color, color);
    }

    /// `Gui.drawGradientRect`: top colour to bottom colour.
    pub fn gradient(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, top: u32, bottom: u32) {
        let (left, right) = (x0.min(x1), x0.max(x1));
        let (upper, lower) = (y0.min(y1), y0.max(y1));
        let (t, b) = (argb(top), argb(bottom));
        let corners = [[left, upper], [right, upper], [right, lower], [left, lower]];
        let colors = [t, t, b, b];
        for i in [0, 1, 2, 0, 2, 3] {
            let p = [
                corners[i][0] * self.scale + self.shift[0],
                corners[i][1] * self.scale + self.shift[1],
            ];
            self.out.push(Vertex {
                position: self.warp.map_or(p, |w| w.map(p)),
                uv: [0.0; 2],
                layer: UNTEXTURED,
                color: colors[i],
            });
        }
    }

    /// `Gui.drawTexturedModalRect` from a 256-pixel sheet.
    #[allow(clippy::too_many_arguments)]
    pub fn sprite(
        &mut self,
        sheet: u32,
        x: f32,
        y: f32,
        u: f32,
        v: f32,
        w: f32,
        h: f32,
        color: [f32; 4],
    ) {
        let s = 1.0 / ATLAS as f32;
        self.quad(
            false,
            [[x, y], [x + w, y], [x + w, y + h], [x, y + h]],
            [
                [u * s, v * s],
                [(u + w) * s, v * s],
                [(u + w) * s, (v + h) * s],
                [u * s, (v + h) * s],
            ],
            sheet,
            color,
        );
    }

    /// `drawModalRectWithCustomSizedTexture`: `w`×`h` on screen from a
    /// `uw`×`vh` region of the sheet.
    pub fn sprite_region(
        &mut self,
        sheet: u32,
        [x, y, w, h]: [f32; 4],
        [u, v, uw, vh]: [f32; 4],
        color: [f32; 4],
    ) {
        let s = 1.0 / ATLAS as f32;
        self.quad(
            false,
            [[x, y], [x + w, y], [x + w, y + h], [x, y + h]],
            [
                [u * s, v * s],
                [(u + uw) * s, v * s],
                [(u + uw) * s, (v + vh) * s],
                [u * s, (v + vh) * s],
            ],
            sheet,
            color,
        );
    }

    /// A PNG (a pack's `pack.png`) drawn into `rect`; `key` names it across
    /// frames. False when it doesn't decode.
    pub fn icon(&mut self, key: u64, png: &[u8], rect: [f32; 4]) -> bool {
        self.icon_faded(key, png, rect, 1.0)
    }

    /// `icon` at `opacity`.
    pub fn icon_faded(&mut self, key: u64, png: &[u8], rect: [f32; 4], opacity: f32) -> bool {
        let found = {
            let mut icons = self.pages.icons.borrow_mut();
            let frame = self.tick;
            icons.frame = frame;
            let resident = icons
                .cells
                .iter()
                .position(|cell| cell.is_some_and(|(k, _, _)| k == key));
            match resident {
                Some(index) => {
                    let cell = icons.cells[index].as_mut().map(|cell| {
                        cell.1 = frame;
                        cell.2
                    });
                    cell.map(|size| (index, size))
                }
                None => icon_image(png).map(|image| {
                    // A free cell, else the one drawn longest ago.
                    let index = icons
                        .cells
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, cell)| cell.map_or(0, |(_, last, _)| last + 1))
                        .map_or(0, |(index, _)| index);
                    let size = [image.width, image.height];
                    icons.cells[index] = Some((key, frame, size));
                    let (layer, corner) = icon_cell(index);
                    icons.pending.push((layer, corner, image));
                    (index, size)
                }),
            }
        };
        let Some((index, [w, h])) = found else {
            return false;
        };
        let (layer, [u, v]) = icon_cell(index);
        self.sprite_region(
            layer,
            rect,
            [u as f32, v as f32, w as f32, h as f32],
            [1.0, 1.0, 1.0, opacity.clamp(0.0, 1.0)],
        );
        true
    }

    /// Supplied artwork drawn into `rect` exactly as given (the caller keeps
    /// its aspect), faded by `opacity`.
    pub fn art(&mut self, image: crate::art::Image, rect: [f32; 4], opacity: f32) {
        let (layer, [x, y, w, h]) = image.place();
        let s = crate::art::SIZE as f32;
        self.art_quad(
            layer,
            rect,
            [
                x as f32 / s,
                y as f32 / s,
                (x + w) as f32 / s,
                (y + h) as f32 / s,
            ],
            opacity,
        );
    }

    /// A finished poster (`key` names it, `art` is its PNG) where it shows
    /// now: art layer and texel rectangle, or `None` while its page builds.
    /// `large` asks for the front poster's bigger cell.
    pub fn poster(&self, key: u64, art: &'static [u8], large: bool) -> Option<(u32, [u32; 4])> {
        let mut book = self.pages.posters.borrow_mut();
        book.want(key, art, large);
        book.find(key, large)
    }

    /// Texels of art layer `layer` drawn into four corners.
    pub fn layer_corners(
        &mut self,
        layer: u32,
        [x, y, w, h]: [u32; 4],
        corners: [[f32; 2]; 4],
        opacity: f32,
    ) {
        let s = crate::art::SIZE as f32;
        let [u0, v0, u1, v1] = [x, y, x + w, y + h].map(|t| t as f32 / s);
        self.quad(
            false,
            corners,
            [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
            crate::art::FLAG | layer,
            [1.0, 1.0, 1.0, opacity.clamp(0.0, 1.0)],
        );
    }

    /// White artwork in `rect` tinted `color` (0xAARRGGBB).
    pub fn art_tinted(&mut self, image: crate::art::Image, rect: [f32; 4], color: u32) {
        let (layer, [x, y, w, h]) = image.place();
        let s = crate::art::SIZE as f32;
        let mut wanted = self.pages.art.get();
        wanted[layer as usize] = true;
        self.pages.art.set(wanted);
        let [x0, y0, x1, y1] = rect;
        let [u0, v0, u1, v1] = [x, y, x + w, y + h].map(|t| t as f32 / s);
        self.quad(
            false,
            [[x0, y0], [x1, y0], [x1, y1], [x0, y1]],
            [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
            crate::art::FLAG | layer,
            argb(color),
        );
    }

    /// Artwork drawn into any four corners (top left, top right, bottom
    /// right, bottom left): tilted and perspective-squeezed posters.
    pub fn art_corners(&mut self, image: crate::art::Image, corners: [[f32; 2]; 4], opacity: f32) {
        let (layer, [x, y, w, h]) = image.place();
        let s = crate::art::SIZE as f32;
        let [u0, v0, u1, v1] = [
            x as f32 / s,
            y as f32 / s,
            (x + w) as f32 / s,
            (y + h) as f32 / s,
        ];
        let mut wanted = self.pages.art.get();
        wanted[layer as usize] = true;
        self.pages.art.set(wanted);
        self.quad(
            false,
            corners,
            [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
            crate::art::FLAG | layer,
            [1.0, 1.0, 1.0, opacity.clamp(0.0, 1.0)],
        );
    }

    /// Artwork scaled to fit `rect` and centred in it, keeping its aspect.
    pub fn art_fit(&mut self, image: crate::art::Image, rect: [f32; 4], opacity: f32) {
        let (_, [_, _, w, h]) = image.place();
        let scale = ((rect[2] - rect[0]) / w as f32).min((rect[3] - rect[1]) / h as f32);
        let (half_w, half_h) = (w as f32 * scale / 2.0, h as f32 * scale / 2.0);
        let (cx, cy) = ((rect[0] + rect[2]) / 2.0, (rect[1] + rect[3]) / 2.0);
        self.art(
            image,
            [cx - half_w, cy - half_h, cx + half_w, cy + half_h],
            opacity,
        );
    }

    /// A poster-kit control nine-sliced over `rect`: its material bounds with
    /// corners `corner` GUI pixels big that keep their shape, and edges and
    /// centre stretched between them.
    pub fn art_frame(
        &mut self,
        control: crate::art::Control,
        rect: [f32; 4],
        corner: f32,
        opacity: f32,
    ) {
        let (layer, _) = crate::art::Image::Control(control).place();
        let [u0, v0, u3, v3] = crate::art::Image::material(control);
        let inset = crate::art::Image::corner();
        let corner = corner
            .min((rect[2] - rect[0]) / 2.0)
            .min((rect[3] - rect[1]) / 2.0);
        let xs = [rect[0], rect[0] + corner, rect[2] - corner, rect[2]];
        let ys = [rect[1], rect[1] + corner, rect[3] - corner, rect[3]];
        let s = crate::art::SIZE as f32;
        let us = [u0, u0 + inset, u3 - inset, u3].map(|u| u / s);
        let vs = [v0, v0 + inset, v3 - inset, v3].map(|v| v / s);
        for row in 0..3 {
            for column in 0..3 {
                if xs[column + 1] <= xs[column] || ys[row + 1] <= ys[row] {
                    continue;
                }
                self.art_quad(
                    layer,
                    [xs[column], ys[row], xs[column + 1], ys[row + 1]],
                    [us[column], vs[row], us[column + 1], vs[row + 1]],
                    opacity,
                );
            }
        }
    }

    /// Whether art `layer` is uploaded; asks for it if not, so a caller can
    /// draw something plain for the few frames it takes to load.
    pub fn art_loaded(&self, layer: u32) -> bool {
        let mut wanted = self.pages.art.get();
        wanted[layer as usize] = true;
        self.pages.art.set(wanted);
        self.pages.art_resident.get()[layer as usize]
    }

    /// A HUD skin nine-sliced over `rect`: its fixed edges `unit` GUI pixels
    /// per source pixel (shrunk together if `rect` is too small for them),
    /// the middle stretched.
    pub fn art_slice(&mut self, slice: crate::art::Slice, rect: [f32; 4], unit: f32, opacity: f32) {
        let [l, t, r, b] = slice.edges.map(|e| e * unit);
        let fit_x = ((rect[2] - rect[0]) / (l + r)).min(1.0);
        let fit_y = ((rect[3] - rect[1]) / (t + b)).min(1.0);
        let xs = [rect[0], rect[0] + l * fit_x, rect[2] - r * fit_x, rect[2]];
        let ys = [rect[1], rect[1] + t * fit_y, rect[3] - b * fit_y, rect[3]];
        let s = crate::art::SIZE as f32;
        let (us, vs) = (slice.us.map(|u| u / s), slice.vs.map(|v| v / s));
        for row in 0..3 {
            for column in 0..3 {
                if xs[column + 1] <= xs[column] || ys[row + 1] <= ys[row] {
                    continue;
                }
                self.art_quad(
                    slice.layer,
                    [xs[column], ys[row], xs[column + 1], ys[row + 1]],
                    [us[column], vs[row], us[column + 1], vs[row + 1]],
                    opacity,
                );
            }
        }
    }

    fn art_quad(
        &mut self,
        layer: u32,
        [x0, y0, x1, y1]: [f32; 4],
        [u0, v0, u1, v1]: [f32; 4],
        a: f32,
    ) {
        let mut wanted = self.pages.art.get();
        wanted[layer as usize] = true;
        self.pages.art.set(wanted);
        self.quad(
            false,
            [[x0, y0], [x1, y0], [x1, y1], [x0, y1]],
            [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
            crate::art::FLAG | layer,
            [1.0, 1.0, 1.0, a.clamp(0.0, 1.0)],
        );
    }

    /// `GuiScreen.drawBackground` / `GuiSlot`: the dirt tile, one texture
    /// per 32 interface pixels from the screen's corner, tinted `shade`.
    pub fn dirt(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, shade: f32) {
        let color = [shade, shade, shade, 1.0];
        let mut y = y0;
        while y < y1 {
            let ty = (y / 32.0).floor() * 32.0;
            let bottom = (ty + 32.0).min(y1);
            let mut x = x0;
            while x < x1 {
                let tx = (x / 32.0).floor() * 32.0;
                let right = (tx + 32.0).min(x1);
                self.sprite_region(
                    OPTIONS_BACKGROUND,
                    [x, y, right - x, bottom - y],
                    [
                        (x - tx) / 2.0,
                        (y - ty) / 2.0,
                        (right - x) / 2.0,
                        (bottom - y) / 2.0,
                    ],
                    color,
                );
                x = right;
            }
            y = bottom;
        }
    }

    /// The crosshair: drawn with `ONE_MINUS_DST_COLOR, ONE_MINUS_SRC_COLOR`.
    pub fn inverted_sprite(&mut self, sheet: u32, x: f32, y: f32, u: f32, v: f32, w: f32, h: f32) {
        let s = 1.0 / ATLAS as f32;
        self.quad(
            true,
            [[x, y], [x + w, y], [x + w, y + h], [x, y + h]],
            [
                [u * s, v * s],
                [(u + w) * s, v * s],
                [(u + w) * s, (v + h) * s],
                [u * s, (v + h) * s],
            ],
            sheet,
            [1.0; 4],
        );
    }

    /// A solid rectangle with the crosshair's inverting blend.
    pub fn inverted_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.quad(
            true,
            [[x0, y0], [x1, y0], [x1, y1], [x0, y1]],
            [[0.0; 2]; 4],
            UNTEXTURED,
            [1.0; 4],
        );
    }

    /// A 16-pixel item icon from the entity/item array.
    pub fn item_icon(&mut self, layer: u32, x: f32, y: f32) {
        self.item_icon_tinted(layer, x, y, [1.0; 4]);
    }

    /// An item layer multiplied by a gamma-space colour.
    pub fn item_icon_tinted(&mut self, layer: u32, x: f32, y: f32, color: [f32; 4]) {
        let s = 16.0 / crate::models::LAYER_SIZE as f32;
        self.quad(
            false,
            [[x, y], [x + 16.0, y], [x + 16.0, y + 16.0], [x, y + 16.0]],
            [[0.0, 0.0], [s, 0.0], [s, s], [0.0, s]],
            ENTITY | layer,
            color,
        );
    }

    /// A textured quad in GUI pixels from the entity/item array, for
    /// projected 3D icons.
    pub fn entity_quad(
        &mut self,
        corners: [[f32; 2]; 4],
        uv: [[f32; 2]; 4],
        layer: u32,
        color: [f32; 4],
    ) {
        self.quad(false, corners, uv, ENTITY | layer, color);
    }

    /// `RenderItem.renderEffect` over a 16-pixel icon: two passes scrolled
    /// by the clock and turned -50 and 10 degrees, as on held items.
    pub fn item_glint(&mut self, layer: u32, glint: u32, x: f32, y: f32, millis: u64) {
        let s = 16.0 / crate::models::LAYER_SIZE as f32;
        let passes = [
            ((millis % 3000) as f32 / 3000.0 / 8.0, -50f32),
            (-((millis % 4873) as f32 / 4873.0 / 8.0), 10f32),
        ];
        for (scroll, degrees) in passes {
            self.quad(
                false,
                [[x, y], [x + 16.0, y], [x + 16.0, y + 16.0], [x, y + 16.0]],
                [[0.0, 0.0], [s, 0.0], [s, s], [0.0, s]],
                ENTITY | GLINT | layer,
                // The glint colour rides in the fourth channel (24 bits
                // are exact in an f32).
                [
                    scroll,
                    degrees.to_radians(),
                    glint as f32,
                    crate::models::glint() as f32,
                ],
            );
        }
    }

    /// A player face (and hat layer) from a 64-pixel skin in the entity
    /// array, as `Gui.drawScaledCustomSizeModalRect`.
    pub fn skin_face(&mut self, layer: u32, x: f32, y: f32) {
        let s = 1.0 / crate::models::LAYER_SIZE as f32;
        for u in [8.0, 40.0] {
            self.quad(
                false,
                [[x, y], [x + 8.0, y], [x + 8.0, y + 8.0], [x, y + 8.0]],
                [
                    [u * s, 8.0 * s],
                    [(u + 8.0) * s, 8.0 * s],
                    [(u + 8.0) * s, 16.0 * s],
                    [u * s, 16.0 * s],
                ],
                ENTITY | layer,
                [1.0; 4],
            );
        }
    }

    /// `FontRenderer.drawString`/`drawStringWithShadow`; returns the end x.
    pub fn text(&mut self, text: &str, x: f32, y: f32, color: u32, shadow: bool) -> f32 {
        let color = if color & 0xFC00_0000 == 0 {
            color | 0xFF00_0000
        } else {
            color
        };
        if shadow {
            let shade = (color & 0x00FC_FCFC) >> 2 | (color & 0xFF00_0000);
            let behind = self.render(text, x + 1.0, y + 1.0, shade, true);
            behind.max(self.render(text, x, y, color, false))
        } else {
            self.render(text, x, y, color, false)
        }
    }

    pub fn centered(&mut self, text: &str, x: f32, y: f32, color: u32, shadow: bool) {
        let width = self.res.width(text) as f32;
        self.text(text, x - (width / 2.0).floor(), y, color, shadow);
    }

    /// Characters as obfuscated text replaces them: same width, from ascii.
    fn random_glyph(&self, width: u8, seed: u64) -> Option<char> {
        let candidates = self.res.by_width.get(usize::from(width))?;
        if candidates.is_empty() {
            return None;
        }
        let mixed = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ self.tick.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let index = candidates[(mixed >> 33) as usize % candidates.len()];
        ASCII_CHARS.chars().nth(usize::from(index))
    }

    /// `FontRenderer.renderStringAtPos`.
    fn render(&mut self, text: &str, x: f32, y: f32, color: u32, shadow: bool) -> f32 {
        let base = argb(color);
        let mut rgba = base;
        let mut style = Style::default();
        let mut pos = x;
        let mut chars = text.chars().enumerate().peekable();
        while let Some((index, c)) = chars.next() {
            if c == '§' && chars.peek().is_some() {
                let (_, code) = chars.next().expect("peeked");
                let i = "0123456789abcdefklmnor".find(code.to_ascii_lowercase());
                match i {
                    None | Some(0..=15) => {
                        style = Style::default();
                        let i = i.unwrap_or(15) + if shadow { 16 } else { 0 };
                        let [r, g, b] = color_code(i);
                        rgba = [r, g, b, base[3]];
                    }
                    Some(16) => style.obfuscated = true,
                    Some(17) => style.bold = true,
                    Some(18) => style.strikethrough = true,
                    Some(19) => style.underline = true,
                    Some(20) => style.italic = true,
                    _ => {
                        style = Style::default();
                        rgba = base;
                    }
                }
                continue;
            }
            let mut glyph = c;
            let ascii = ascii_index(c);
            if style.obfuscated
                && let Some(index_in_font) = ascii
                && let Some(swap) = self.random_glyph(self.res.widths[index_in_font], index as u64)
            {
                glyph = swap;
            }
            let unicode_shadow = shadow && ascii_index(glyph).is_none();
            let mut advance = self.glyph(glyph, pos, y, style.italic, rgba, unicode_shadow);
            if style.bold {
                self.glyph(glyph, pos + 1.0, y, style.italic, rgba, unicode_shadow);
                advance += 1.0;
            }
            if style.strikethrough {
                let line = [pos, y + 4.0, pos + advance, y + 3.0];
                self.line(line, rgba);
            }
            if style.underline {
                let line = [pos - 1.0, y + 9.0, pos + advance, y + 8.0];
                self.line(line, rgba);
            }
            pos += advance.trunc();
        }
        pos
    }

    fn line(&mut self, [x0, y0, x1, y1]: [f32; 4], color: [f32; 4]) {
        let (top, bottom) = (y0.min(y1), y0.max(y1));
        self.quad(
            false,
            [[x0, top], [x1, top], [x1, bottom], [x0, bottom]],
            [[0.0; 2]; 4],
            UNTEXTURED,
            color,
        );
    }

    /// `renderDefaultChar`/`renderUnicodeChar`; returns the advance.
    fn glyph(
        &mut self,
        c: char,
        x: f32,
        y: f32,
        italic: bool,
        color: [f32; 4],
        unicode_shadow: bool,
    ) -> f32 {
        let skew = if italic { 1.0 } else { 0.0 };
        let s = 1.0 / ATLAS as f32;
        if c == ' ' {
            return 4.0;
        }
        if let Some(index) = ascii_index(c) {
            let width = f32::from(self.res.widths[index]);
            let (u, v) = ((index % 16 * 8) as f32, (index / 16 * 8) as f32);
            let w = width - 1.01;
            self.quad(
                false,
                [
                    [x + skew, y],
                    [x + w + skew, y],
                    [x + w - skew, y + 7.99],
                    [x - skew, y + 7.99],
                ],
                [
                    [u * s, v * s],
                    [(u + w) * s, v * s],
                    [(u + w) * s, (v + 7.99) * s],
                    [u * s, (v + 7.99) * s],
                ],
                ASCII,
                color,
            );
            return width;
        }
        let code = c as u32;
        let size = self
            .res
            .glyph_sizes
            .get(code as usize)
            .copied()
            .unwrap_or(0);
        if code > 0xFFFF || size == 0 {
            return 0.0;
        }
        let page = (code >> 8) as usize;
        let Some(layer) = self.pages.resident[page] else {
            if !self.missing.contains(&(page as u8)) {
                self.missing.push(page as u8);
            }
            return (self.res.char_width(c)) as f32;
        };
        let (start, end) = (f32::from(size >> 4), f32::from(size & 15) + 1.0);
        let u = (code % 16 * 16) as f32 + start;
        let v = ((code & 255) / 16 * 16) as f32;
        let w = end - start - 0.02;
        let (x, y) = if unicode_shadow {
            (x - 1.0, y - 1.0)
        } else {
            (x, y)
        };
        self.quad(
            false,
            [
                [x + skew, y],
                [x + w / 2.0 + skew, y],
                [x + w / 2.0 - skew, y + 7.99],
                [x - skew, y + 7.99],
            ],
            [
                [u * s, v * s],
                [(u + w) * s, v * s],
                [(u + w) * s, (v + 15.98) * s],
                [u * s, (v + 15.98) * s],
            ],
            layer,
            color,
        );
        ((end - start) / 2.0 + 1.0).trunc()
    }

    /// `GuiScreen.drawHoveringText`: the purple-bordered tooltip.
    pub fn tooltip(&mut self, lines: &[String], mouse: (f32, f32)) {
        if lines.is_empty() {
            return;
        }
        let width = lines.iter().map(|l| self.res.width(l)).max().unwrap_or(0) as f32;
        let mut x = mouse.0 + 12.0;
        let mut y = mouse.1 - 12.0;
        let height = if lines.len() > 1 {
            8.0 + 2.0 + (lines.len() - 1) as f32 * 10.0
        } else {
            8.0
        };
        if x + width > self.layout.width {
            x -= 28.0 + width;
        }
        if y + height + 6.0 > self.layout.height {
            y = self.layout.height - height - 6.0;
        }
        let background = 0xF010_0010;
        self.gradient(
            x - 3.0,
            y - 4.0,
            x + width + 3.0,
            y - 3.0,
            background,
            background,
        );
        self.gradient(
            x - 3.0,
            y + height + 3.0,
            x + width + 3.0,
            y + height + 4.0,
            background,
            background,
        );
        self.gradient(
            x - 3.0,
            y - 3.0,
            x + width + 3.0,
            y + height + 3.0,
            background,
            background,
        );
        self.gradient(
            x - 4.0,
            y - 3.0,
            x - 3.0,
            y + height + 3.0,
            background,
            background,
        );
        self.gradient(
            x + width + 3.0,
            y - 3.0,
            x + width + 4.0,
            y + height + 3.0,
            background,
            background,
        );
        let (top, bottom) = (0x5050_00FF, 0x5028_007F);
        self.gradient(x - 3.0, y - 2.0, x - 2.0, y + height + 2.0, top, bottom);
        self.gradient(
            x + width + 2.0,
            y - 2.0,
            x + width + 3.0,
            y + height + 2.0,
            top,
            bottom,
        );
        self.gradient(x - 3.0, y - 3.0, x + width + 3.0, y - 2.0, top, top);
        self.gradient(
            x - 3.0,
            y + height + 2.0,
            x + width + 3.0,
            y + height + 3.0,
            bottom,
            bottom,
        );
        let mut line_y = y;
        for (index, line) in lines.iter().enumerate() {
            self.text(line, x, line_y, 0xFFFF_FFFF, true);
            line_y += if index == 0 { 12.0 } else { 10.0 };
        }
    }

    /// Unicode pages this frame needed but the atlas lacks.
    pub fn finish(self) -> (Vec<Vertex>, Vec<Vertex>, Vec<u8>) {
        (self.out, self.inverted, self.missing)
    }
}

type ArtChannel = (
    std::sync::mpsc::Sender<(u32, Result<Vec<Vec<u8>>, String>)>,
    std::sync::mpsc::Receiver<(u32, Result<Vec<Vec<u8>>, String>)>,
);

/// New residency state is heap-owned. The carrier occupies exactly the old
/// channel tuple's space, so Pass/Renderer cannot grow inside App.
// Match the old channel's three-way tag niche as well as its size/alignment.
// This keeps Pages at its former offset within Pass, not just App's total size.
#[repr(u64)]
#[allow(dead_code)]
enum ArtLayoutTag {
    State,
    Reserved1,
    Reserved2,
}
#[repr(C)]
struct ArtLoading {
    tag: ArtLayoutTag,
    state: Box<ArtState>,
    reserved: [u8; std::mem::size_of::<ArtChannel>() - 8 - std::mem::size_of::<Box<ArtState>>()],
}
const _: () = assert!(std::mem::size_of::<ArtLoading>() == std::mem::size_of::<ArtChannel>());
const _: () = assert!(std::mem::align_of::<ArtLoading>() == std::mem::align_of::<ArtChannel>());

struct ArtState {
    decoding: ArtChannel,
    slots: ArtSlots,
}

#[derive(Default)]
struct ArtSlots {
    logical: [Option<u32>; crate::art::LAYERS as usize],
    count: u32,
}
impl ArtSlots {
    fn assign(&mut self, logical: u32) -> u32 {
        *self.logical[logical as usize].get_or_insert_with(|| {
            let slot = self.count;
            self.count += 1;
            slot
        })
    }
    fn uniform(&self) -> [u32; crate::art::LAYERS as usize] {
        self.logical.map(|s| s.unwrap_or(u32::MAX))
    }
    fn bytes(&self) -> u64 {
        (0..=crate::art::SIZE.ilog2())
            .map(|m| u64::from((crate::art::SIZE >> m).pow(2)) * 4)
            .sum::<u64>()
            * u64::from(self.count)
    }
}
impl ArtLoading {
    fn new() -> Self {
        Self {
            tag: ArtLayoutTag::State,
            state: Box::new(ArtState {
                decoding: std::sync::mpsc::channel(),
                slots: ArtSlots::default(),
            }),
            reserved: [0; std::mem::size_of::<ArtChannel>()
                - 8
                - std::mem::size_of::<Box<ArtState>>()],
        }
    }
}

/// The interface's GPU resources.
pub struct Pass {
    pipeline: wgpu::RenderPipeline,
    invert_pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
    layout: wgpu::BindGroupLayout,
    atlas: wgpu::Texture,
    entity: wgpu::Texture,
    /// The kit's art, a 1x1 placeholder until something draws from it.
    art: wgpu::Texture,
    /// Art layers decoding off the main thread, and those uploaded.
    art_loading: ArtLoading,
    art_resident: [bool; crate::art::LAYERS as usize],
    art_requested: [bool; crate::art::LAYERS as usize],
    /// Poster pages building off the main thread: page, its posters, levels.
    poster_loading: (
        std::sync::mpsc::Sender<PageBuild>,
        std::sync::mpsc::Receiver<PageBuild>,
    ),
    uniform: wgpu::Buffer,
    vertices: wgpu::Buffer,
    capacity: u64,
    inverted: u32,
    count: u32,
    /// Vertices before the overlay.
    split: u32,
    pub pages: Pages,
}

impl Pass {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target: wgpu::TextureFormat,
        resources: &Resources,
        entity: &wgpu::Texture,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Legacy interface"),
            source: wgpu::ShaderSource::Wgsl(include_str!("ui.wgsl").into()),
        });
        let texture = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2Array,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Legacy interface layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                texture(1),
                texture(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                texture(4),
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Legacy interface pipeline"),
            bind_group_layouts: &[Some(&layout)],
            ..Default::default()
        });
        let make = |blend: wgpu::BlendState| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Legacy interface"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vertex_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0=>Float32x2, 1=>Float32x2, 2=>Uint32, 3=>Float32x4],
                    })],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fragment_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: target,
                        blend: Some(blend),
                        write_mask: wgpu::ColorWrites::COLOR,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        // Premultiplied, so a glint (alpha 0) adds its colour.
        let pipeline = make(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let invert = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::OneMinusDst,
            dst_factor: wgpu::BlendFactor::OneMinusSrc,
            operation: wgpu::BlendOperation::Add,
        };
        let invert_pipeline = make(wgpu::BlendState {
            color: invert,
            alpha: wgpu::BlendComponent::OVER,
        });
        let atlas = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Legacy interface atlas"),
            size: wgpu::Extent3d {
                width: ATLAS,
                height: ATLAS,
                depth_or_array_layers: LAYERS,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            // Gamma bytes as they are: the interface blends in gamma space.
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (layer, image) in &resources.sheets {
            Self::write(queue, &atlas, *layer, image);
        }
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Legacy interface screen"),
            size: 16 + crate::art::LAYERS as u64 * 4,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let capacity = 256 * 1024;
        let vertices = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Legacy interface vertices"),
            size: capacity,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(
            &uniform,
            16,
            bytemuck::cast_slice(&[u32::MAX; crate::art::LAYERS as usize]),
        );
        let art = Self::art_texture(device, 1, 1);
        let bindings = Self::bind(device, &layout, &uniform, &atlas, entity, &art);
        Self {
            pipeline,
            invert_pipeline,
            bindings,
            layout,
            atlas,
            entity: entity.clone(),
            art,
            art_loading: ArtLoading::new(),
            art_resident: [false; crate::art::LAYERS as usize],
            art_requested: [false; crate::art::LAYERS as usize],
            poster_loading: std::sync::mpsc::channel(),
            uniform,
            vertices,
            capacity,
            inverted: 0,
            count: 0,
            split: 0,
            pages: Pages::default(),
        }
    }

    /// The art array: `side` texels a layer, mipmapped to one texel.
    fn art_texture(device: &wgpu::Device, side: u32, layers: u32) -> wgpu::Texture {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Poster art"),
            size: wgpu::Extent3d {
                width: side,
                height: side,
                depth_or_array_layers: layers,
            },
            mip_level_count: side.ilog2() + 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            // Gamma bytes like the atlas: the interface blends in gamma space.
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    }

    /// Start decoding art layers something asked for, and upload finished
    /// ones. Logical art IDs acquire a physical slot only after decoding.
    /// Growing copies all existing slots and mip levels without re-decoding.
    pub fn upload_art(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        let wanted = self.pages.art.get();
        let new: Vec<u32> = (0..crate::art::LAYERS)
            .filter(|&l| wanted[l as usize] && !self.art_requested[l as usize])
            .collect();
        if !new.is_empty() {
            for &layer in &new {
                self.art_requested[layer as usize] = true;
                let send = self.art_loading.state.decoding.0.clone();
                let _ = std::thread::Builder::new()
                    .name("Art decoder".into())
                    .spawn(move || {
                        crate::scheduling::apply("art-decoder", crate::scheduling::Class::Utility);
                        let _ = send.send((layer, crate::art::mips(layer)));
                    });
            }
        }
        // Poster pages: build the ones whose posters changed, show the built.
        let builds = self.pages.posters.borrow_mut().plan();
        for (page, cells) in builds {
            let send = self.poster_loading.0.clone();
            let _ = std::thread::Builder::new()
                .name("Poster pages".into())
                .spawn(move || {
                    crate::scheduling::apply("poster-pages", crate::scheduling::Class::Utility);
                    let keys: Vec<Option<u64>> = cells.iter().map(|c| c.map(|(k, _)| k)).collect();
                    let art: Vec<Option<&[u8]>> = cells.iter().map(|c| c.map(|(_, a)| a)).collect();
                    let _ = send.send((page, keys, crate::art::poster_page(page, &art)));
                });
        }
        let mut uploads: Vec<ArtUpload> = Vec::new();
        while let Ok((page, keys, result)) = self.poster_loading.1.try_recv() {
            match result {
                Ok(levels) => {
                    uploads.push((crate::art::FIRST_PAGE + page, levels, Some((page, keys))))
                }
                Err(error) => {
                    eprintln!("POSTER_PAGE_FAILED page={page} {error}");
                    self.pages.posters.borrow_mut().built(page, &keys);
                }
            }
        }
        while let Ok((layer, result)) = self.art_loading.state.decoding.1.try_recv() {
            match result {
                Ok(levels) => uploads.push((layer, levels, None)),
                Err(error) => eprintln!("ART_LAYER_FAILED layer={layer} {error}"),
            }
        }
        let old = self.art_loading.state.slots.count;
        for (logical, _, _) in &uploads {
            self.art_loading.state.slots.assign(*logical);
        }
        if self.art_loading.state.slots.count != old {
            self.grow_art(device, queue, old);
        }
        for (logical, levels, poster) in uploads {
            let slot = self.art_loading.state.slots.logical[logical as usize]
                .expect("assigned resident slot");
            Self::write_levels(queue, &self.art, slot, &levels);
            if let Some((page, keys)) = poster {
                self.pages.posters.borrow_mut().built(page, &keys);
            } else {
                self.art_resident[logical as usize] = true;
                let mut resident = self.pages.art_resident.get();
                resident[logical as usize] = true;
                self.pages.art_resident.set(resident);
                eprintln!("ART_LAYER_LOADED layer={logical}");
            }
        }
    }

    /// One growth per completed batch avoids retaining a chain of intermediate
    /// arrays when several decoders finish together. Existing slots never move.
    fn grow_art(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, old: u32) {
        let next = Self::art_texture(device, crate::art::SIZE, self.art_loading.state.slots.count);
        if old > 0 {
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Grow resident poster art"),
            });
            for mip in 0..=crate::art::SIZE.ilog2() {
                let side = crate::art::SIZE >> mip;
                encoder.copy_texture_to_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &self.art,
                        mip_level: mip,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    wgpu::TexelCopyTextureInfo {
                        texture: &next,
                        mip_level: mip,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    wgpu::Extent3d {
                        width: side,
                        height: side,
                        depth_or_array_layers: old,
                    },
                );
            }
            queue.submit([encoder.finish()]);
        }
        self.art = next;
        self.rebind(device);
        queue.write_buffer(
            &self.uniform,
            16,
            bytemuck::cast_slice(&self.art_loading.state.slots.uniform()),
        );
        let slots = &self.art_loading.state.slots;
        eprintln!(
            "ART_RESIDENCY layers={} bytes={} mib={:.3}",
            slots.count,
            slots.bytes(),
            slots.bytes() as f64 / 1048576.0
        );
    }

    fn write_levels(queue: &wgpu::Queue, art: &wgpu::Texture, layer: u32, levels: &[Vec<u8>]) {
        let mut side = crate::art::SIZE;
        for (mip, bytes) in levels.iter().enumerate() {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: art,
                    mip_level: mip as u32,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: layer,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(side * 4),
                    rows_per_image: Some(side),
                },
                wgpu::Extent3d {
                    width: side,
                    height: side,
                    depth_or_array_layers: 1,
                },
            );
            side = (side / 2).max(1);
        }
    }

    /// Whether every art layer drawn from so far is uploaded.
    pub fn art_ready(&self) -> bool {
        let wanted = self.pages.art.get();
        (0..crate::art::LAYERS as usize).all(|l| !wanted[l] || self.art_resident[l])
            && self.pages.posters.borrow().ready()
    }

    fn rebind(&mut self, device: &wgpu::Device) {
        self.bindings = Self::bind(
            device,
            &self.layout,
            &self.uniform,
            &self.atlas,
            &self.entity,
            &self.art,
        );
    }

    fn bind(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        uniform: &wgpu::Buffer,
        atlas: &wgpu::Texture,
        entity: &wgpu::Texture,
        art: &wgpu::Texture,
    ) -> wgpu::BindGroup {
        let array = wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        };
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Legacy interface sampler"),
            ..Default::default()
        });
        // Art is shown smaller than it is stored: trilinear, clamped so a
        // cell never samples its neighbour at the edge.
        let smooth = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Poster art sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Legacy interface resources"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&atlas.create_view(&array)),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&entity.create_view(&array)),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&art.create_view(&array)),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::Sampler(&smooth),
                },
            ],
        })
    }

    fn write(queue: &wgpu::Queue, atlas: &wgpu::Texture, layer: u32, image: &Texture) {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: atlas,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: layer,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &image.rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(image.width * 4),
                rows_per_image: Some(image.height),
            },
            wgpu::Extent3d {
                width: image.width.min(ATLAS),
                height: image.height.min(ATLAS),
                depth_or_array_layers: 1,
            },
        );
    }

    /// Upload pack icons decoded this frame.
    pub fn upload_icons(&mut self, queue: &wgpu::Queue) {
        let uploads = std::mem::take(&mut self.pages.icons.get_mut().pending);
        for (layer, [x, y], image) in uploads {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.atlas,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x, y, z: layer },
                    aspect: wgpu::TextureAspect::All,
                },
                &image.rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(image.width * 4),
                    rows_per_image: Some(image.height),
                },
                wgpu::Extent3d {
                    width: image.width,
                    height: image.height,
                    depth_or_array_layers: 1,
                },
            );
        }
    }

    /// Upload system-font glyphs rasterised this frame.
    pub fn upload_glyphs(&mut self, queue: &wgpu::Queue) {
        let uploads = std::mem::take(&mut self.pages.system.get_mut().pending);
        for glyph in uploads {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.atlas,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: glyph.at[0],
                        y: glyph.at[1],
                        z: glyph.layer,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &glyph.rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(glyph.size[0] * 4),
                    rows_per_image: Some(glyph.size[1]),
                },
                wgpu::Extent3d {
                    width: glyph.size[0],
                    height: glyph.size[1],
                    depth_or_array_layers: 1,
                },
            );
        }
    }

    /// Decode and upload unicode pages a frame asked for.
    pub fn load_pages(&mut self, queue: &wgpu::Queue, resources: &Resources, missing: &[u8]) {
        for &page in missing {
            let index = usize::from(page);
            if self.pages.resident[index].is_some() || self.pages.next >= LAYERS {
                continue;
            }
            let decoded = resources.pages[index]
                .as_deref()
                .map(Assets::decode_png)
                .and_then(Result::ok)
                .map(|image| horizon_assets_189::downscale(image, ATLAS, ATLAS))
                .filter(|image| image.width == ATLAS && image.height == ATLAS);
            match decoded {
                Some(image) => {
                    Self::write(queue, &self.atlas, self.pages.next, &image);
                    self.pages.resident[index] = Some(self.pages.next);
                    self.pages.next += 1;
                }
                None => {
                    // Mark absent pages resident on the empty layer so they
                    // are not decoded again; their glyphs draw nothing.
                    self.pages.resident[index] = Some(EMPTY_LAYER);
                }
            }
        }
    }

    /// Replace this frame's geometry.
    pub fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: Layout,
        entity_layers: u32,
        inverted: &[Vertex],
        vertices: &[Vertex],
        split: Option<usize>,
    ) -> Result<(), Box<dyn Error>> {
        let [x, y] = layout.scale();
        let screen = [x, y, LAYERS as f32, entity_layers.max(1) as f32];
        queue.write_buffer(&self.uniform, 0, bytemuck::cast_slice(&screen));
        let size = (std::mem::size_of_val(inverted) + std::mem::size_of_val(vertices)) as u64;
        if size > self.capacity {
            self.capacity = size
                .next_power_of_two()
                .min(device.limits().max_buffer_size);
            if size > self.capacity {
                return Err("Interface mesh exceeds device buffer limit".into());
            }
            self.vertices = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Legacy interface vertices"),
                size: self.capacity,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !inverted.is_empty() {
            queue.write_buffer(&self.vertices, 0, bytemuck::cast_slice(inverted));
        }
        if !vertices.is_empty() {
            queue.write_buffer(
                &self.vertices,
                std::mem::size_of_val(inverted) as u64,
                bytemuck::cast_slice(vertices),
            );
        }
        self.inverted = u32::try_from(inverted.len())?;
        self.count = u32::try_from(vertices.len())?;
        self.split = u32::try_from(split.unwrap_or(vertices.len()).min(vertices.len()))?;
        Ok(())
    }

    /// Part 0 is the interface (inverted crosshair first), part 1 the
    /// overlay after `Canvas::overlay`.
    fn part_range(&self, part: usize) -> std::ops::Range<u32> {
        if part == 0 {
            self.inverted..self.inverted + self.split
        } else {
            self.inverted + self.split..self.inverted + self.count
        }
    }

    /// Whether `draw_part` draws anything, so an empty part costs no pass.
    pub fn has_part(&self, part: usize) -> bool {
        !self.part_range(part).is_empty() || (part == 0 && self.inverted > 0)
    }

    pub fn draw_part(&self, pass: &mut wgpu::RenderPass<'_>, part: usize) {
        let range = self.part_range(part);
        if !self.has_part(part) {
            return;
        }
        pass.set_bind_group(0, &self.bindings, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        if part == 0 && self.inverted > 0 {
            pass.set_pipeline(&self.invert_pipeline);
            pass.draw(0..self.inverted, 0..1);
        }
        if !range.is_empty() {
            pass.set_pipeline(&self.pipeline);
            pass.draw(range, 0..1);
        }
    }
}

/// Six-pixel glyphs and no translations, for tests.
#[cfg(test)]
pub(crate) fn test_resources() -> Resources {
    Resources {
        language: Arc::default(),
        widths: [6; 256],
        by_width: vec![Vec::new(); 17],
        glyph_sizes: vec![0; 1 << 16],
        sheets: Vec::new(),
        pages: vec![None; 256],
        default_icon: None,
        unknown_icon: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sparse_art_slots_are_stable_dense_and_account_for_every_mip() {
        let mut slots = ArtSlots::default();
        assert_eq!(slots.bytes(), 0);
        assert!(slots.uniform().iter().all(|s| *s == u32::MAX));
        for (logical, physical) in [(1, 0), (3, 1), (10, 2), (17, 3)] {
            assert_eq!(slots.assign(logical), physical);
        }
        assert_eq!(slots.assign(3), 1);
        assert_eq!(slots.count, 4);
        assert_eq!(slots.bytes(), 4 * 5_592_404);
        for logical in (0..crate::art::LAYERS).rev() {
            slots.assign(logical);
        }
        let unique: std::collections::HashSet<_> = slots.uniform().into_iter().collect();
        assert_eq!(unique.len(), crate::art::LAYERS as usize);
        assert_eq!(slots.assign(17), 3, "growing never moves an old slot");
        assert_eq!(slots.bytes(), 24 * 5_592_404);
        assert_eq!(
            std::mem::size_of::<ArtLoading>(),
            std::mem::size_of::<ArtChannel>()
        );
    }

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer
            .write_image_data(&vec![200; (width * height * 4) as usize])
            .unwrap();
        drop(writer);
        out
    }

    #[test]
    fn pack_icons_fit_a_cell_and_cells_tile_the_icon_layers() {
        let size = |w, h| icon_image(&png(w, h)).map(|image| (image.width, image.height));
        assert_eq!(size(16, 16), Some((16, 16)));
        assert_eq!(size(128, 128), Some((128, 128)));
        assert_eq!(size(512, 256), Some((128, 64)));
        assert_eq!(size(100, 100), Some((100, 100)));
        assert_eq!(size(129, 129), Some((128, 128)));
        assert!(icon_image(b"not a png").is_none());
        assert_eq!(icon_cell(0), (ICON_BASE, [0, 0]));
        assert_eq!(icon_cell(5), (ICON_BASE + 1, [128, 0]));
        let last = (ICON_LAYERS * ICON_CELLS) as usize - 1;
        assert_eq!(icon_cell(last), (ICON_BASE + ICON_LAYERS - 1, [128, 128]));
        const { assert!(ICON_BASE + ICON_LAYERS <= LAYERS) };
    }

    #[test]
    fn ascii_table_has_vanilla_cells_and_colours() {
        assert_eq!(ASCII_CHARS.chars().count(), 256);
        assert_eq!(ascii_index('A'), Some(65));
        assert_eq!(ascii_index('À'), Some(0));
        assert_eq!(ascii_index('■'), Some(254));
        assert_eq!(ascii_index('✫'), None);
        assert_eq!(color_code(6), [1.0, 170.0 / 255.0, 0.0]);
        assert_eq!(color_code(16 + 15), [63.0 / 255.0; 3]);
        assert_eq!(color_code(12), [1.0, 85.0 / 255.0, 85.0 / 255.0]);
    }

    #[test]
    fn scaled_resolution_matches_lwjgl_on_retina() {
        // 960x600 points on a 2x display: scale 2 at 480x300, four device
        // pixels per GUI pixel.
        let retina = Layout::new((1920, 1200), 2.0, 0);
        assert_eq!(
            (retina.width, retina.height, retina.factor),
            (480.0, 300.0, 4.0)
        );
        let full_hd = Layout::new((1920, 1080), 1.0, 0);
        assert_eq!((full_hd.width, full_hd.height), (480.0, 270.0));
        assert_eq!(Layout::new((1920, 1080), 1.0, 2).width, 960.0);
        assert_eq!(retina.gui((1919.0, 3.0)), (479.0, 0.0));
    }

    fn fixed_width() -> Resources {
        super::test_resources()
    }

    #[test]
    fn wrapping_breaks_at_spaces_and_carries_formatting() {
        let res = fixed_width();
        // Six-pixel glyphs and four-pixel spaces: "aaaa bbbb" is 52 wide.
        assert_eq!(res.width("§laa"), 14);
        let text = "§aaaaa bbbb §lcccc";
        let tags: Vec<u16> = (0..text.chars().count() as u16).collect();
        let lines = res.wrap(text, &tags, 40);
        let texts: Vec<&str> = lines.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(texts, ["§aaaaa", "§abbbb", "§a§lcccc"]);
        // Carried codes are untagged; text keeps its original tags.
        assert_eq!(lines[1].1, [0, 0, 7, 8, 9, 10]);
        assert_eq!(res.wrap("a\nb", &[1, 2, 3], 300).len(), 2);
        assert_eq!(res.trim("abcdef", 13), "ab");
    }

    #[test]
    fn format_codes_carry_the_last_colour_and_later_styles() {
        assert_eq!(format_codes("§a§lHi §cthere§n"), "§c§n");
        assert_eq!(format_codes("plain"), "");
        assert_eq!(format_codes("§l§obold"), "§l§o");
    }
}
