//! The macOS system font (San Francisco) for the mod interface, read from
//! the installed system font file at run time (nothing is bundled) and
//! rasterised at the drawable's pixel size, so text is as crisp as native
//! UI. Glyphs are packed into dedicated interface atlas layers on demand and
//! drawn with coverage alpha (no GUI alpha test). Without the font file the
//! interface falls back to the Minecraft font.
//!
//! The poster menu's faces are bundled (`fonts/`, SIL Open Font License):
//! Barlow Condensed and Barlow Semi Condensed for the poster titles and the
//! settings sheet, IBM Plex Mono for its labels.
use ab_glyph::{Font, FontVec, PxScale, ScaleFont, VariableFont, point};
use std::collections::HashMap;

/// The system UI font, a variable font with weight and optical-size axes.
const SYSTEM_FONT: &str = "/System/Library/Fonts/SFNS.ttf";

/// A packed glyph, in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glyph {
    /// Atlas layer, or `u32::MAX` for glyphs with no ink (spaces).
    pub layer: u32,
    /// Texel origin in the layer.
    pub at: [u32; 2],
    pub size: [u32; 2],
    /// Bitmap left edge from the pen, and top edge from the baseline (down
    /// is positive, so ink above the baseline is negative).
    pub left: f32,
    pub top: f32,
    pub advance: f32,
}

/// An RGBA glyph bitmap waiting for upload.
pub struct Upload {
    pub layer: u32,
    pub at: [u32; 2],
    pub size: [u32; 2],
    pub rgba: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weight {
    Regular,
    Semibold,
    /// Heavy, condensed italic: the poster titles (Barlow Condensed Black
    /// Italic).
    Display,
    /// The settings sheet's title (Barlow Semi Condensed Black Italic).
    Heading,
    /// The sheet's row labels (Barlow Semi Condensed ExtraBold).
    Label,
    /// The sheet's buttons and values (Barlow Semi Condensed SemiBold).
    Body,
    /// Tabs, the version and the page counter (IBM Plex Mono SemiBold).
    Mono,
}

const POSTER_FACE: &[u8] = include_bytes!("../fonts/BarlowCondensed-BlackItalic.ttf");
const HEADING_FACE: &[u8] = include_bytes!("../fonts/BarlowSemiCondensed-BlackItalic.ttf");
const LABEL_FACE: &[u8] = include_bytes!("../fonts/BarlowSemiCondensed-ExtraBold.ttf");
const BODY_FACE: &[u8] = include_bytes!("../fonts/BarlowSemiCondensed-SemiBold.ttf");
const MONO_FACE: &[u8] = include_bytes!("../fonts/IBMPlexMono-SemiBold.ttf");

fn bundled(face: &'static [u8]) -> Option<FontVec> {
    FontVec::try_from_vec(face.to_vec()).ok()
}

pub struct SystemFont {
    first_layer: u32,
    layers: u32,
    size: u32,
    regular: Option<FontVec>,
    semibold: Option<FontVec>,
    display: Option<FontVec>,
    /// Heading, label, body and mono.
    faces: [Option<FontVec>; 4],
    glyphs: HashMap<(u32, Weight, char), Option<Glyph>>,
    /// Advances measured without rasterising (layout and fitting only).
    advances: HashMap<(u32, Weight, char), Option<f32>>,
    /// Shelf packer: layer, x, y and the current row height.
    shelf: (u32, u32, u32, u32),
    /// A glyph found no room: the atlas starts over next frame.
    full: bool,
    pub pending: Vec<Upload>,
}

/// SF's italic, heavy and as narrow as its width axis goes.
fn load_display() -> Option<FontVec> {
    let data = std::fs::read("/System/Library/Fonts/SFNSItalic.ttf").ok()?;
    let mut font = FontVec::try_from_vec(data).ok()?;
    font.set_variation(b"wght", 860.0);
    font.set_variation(b"wdth", 30.0);
    Some(font)
}

fn load(weight: f32) -> Option<FontVec> {
    let data = std::fs::read(SYSTEM_FONT).ok()?;
    let mut font = FontVec::try_from_vec(data).ok()?;
    font.set_variation(b"wght", weight);
    Some(font)
}

impl SystemFont {
    pub fn new(first_layer: u32, layers: u32, size: u32) -> Self {
        let mut font = Self::with_fonts(first_layer, layers, size, load(400.0), load(590.0));
        font.display = bundled(POSTER_FACE).or_else(load_display);
        font.faces = [HEADING_FACE, LABEL_FACE, BODY_FACE, MONO_FACE].map(bundled);
        font
    }

    fn with_fonts(
        first_layer: u32,
        layers: u32,
        size: u32,
        regular: Option<FontVec>,
        semibold: Option<FontVec>,
    ) -> Self {
        Self {
            first_layer,
            layers,
            size,
            regular,
            semibold,
            display: None,
            faces: [None, None, None, None],
            glyphs: HashMap::new(),
            advances: HashMap::new(),
            shelf: (0, 0, 0, 0),
            full: false,
            pending: Vec::new(),
        }
    }

    pub fn available(&self) -> bool {
        self.regular.is_some()
    }

    fn font(&self, weight: Weight) -> Option<&FontVec> {
        match weight {
            Weight::Regular => self.regular.as_ref(),
            Weight::Semibold => self.semibold.as_ref().or(self.regular.as_ref()),
            Weight::Display => self
                .display
                .as_ref()
                .or(self.semibold.as_ref())
                .or(self.regular.as_ref()),
            Weight::Heading | Weight::Label | Weight::Body | Weight::Mono => {
                let i = match weight {
                    Weight::Heading => 0,
                    Weight::Label => 1,
                    Weight::Body => 2,
                    _ => 3,
                };
                self.faces[i]
                    .as_ref()
                    .or(self.semibold.as_ref())
                    .or(self.regular.as_ref())
            }
        }
    }

    /// Ascent and descent (positive) in physical pixels for a pixel size.
    pub fn metrics(&self, pixels: u32, weight: Weight) -> (f32, f32) {
        self.font(weight)
            .map_or((pixels as f32 * 0.8, pixels as f32 * 0.2), |f| {
                let scaled = f.as_scaled(PxScale::from(pixels as f32));
                (scaled.ascent(), -scaled.descent())
            })
    }

    /// A glyph for `c`, rasterising and packing it on first use. `None`
    /// for characters the font lacks, and for the rest of a frame in which
    /// the atlas filled (not remembered: `start_frame` makes room).
    pub fn glyph(&mut self, pixels: u32, weight: Weight, c: char) -> Option<Glyph> {
        let key = (pixels, weight, c);
        if let Some(glyph) = self.glyphs.get(&key) {
            return *glyph;
        }
        let glyph = self.rasterise(pixels, weight, c);
        if glyph.is_some() || !self.full {
            self.glyphs.insert(key, glyph);
        }
        glyph
    }

    /// How far `c` advances the pen at `pixels`, without rasterising or
    /// packing it: measuring text (fitting a title, ellipsising a label)
    /// must not fill the atlas with sizes that are never drawn.
    pub fn advance(&mut self, pixels: u32, weight: Weight, c: char) -> Option<f32> {
        let key = (pixels, weight, c);
        if let Some(advance) = self.advances.get(&key) {
            return *advance;
        }
        let advance = self.font(weight).and_then(|font| {
            let id = font.glyph_id(c);
            (id.0 != 0).then(|| font.as_scaled(PxScale::from(pixels as f32)).h_advance(id))
        });
        if self.advances.len() > 50_000 {
            self.advances.clear();
        }
        self.advances.insert(key, advance);
        advance
    }

    /// Before a frame's text: once the atlas filled, or is into its last
    /// few layers, every glyph is dropped and packed again from the first
    /// layer. Text at many sizes (animated scales, the wheel's fitted
    /// titles) otherwise fills it for good and later letters go missing.
    pub fn start_frame(&mut self) {
        if self.full || self.shelf.0 + 4 >= self.layers {
            self.glyphs.clear();
            self.shelf = (0, 0, 0, 0);
            self.full = false;
            self.pending.clear();
        }
    }

    fn rasterise(&mut self, pixels: u32, weight: Weight, c: char) -> Option<Glyph> {
        let font = self.font(weight)?;
        let id = font.glyph_id(c);
        if id.0 == 0 {
            return None;
        }
        let scale = PxScale::from(pixels as f32);
        let advance = font.as_scaled(scale).h_advance(id);
        let Some(outline) = font.outline_glyph(id.with_scale_and_position(scale, point(0.0, 0.0)))
        else {
            return Some(Glyph {
                layer: u32::MAX,
                at: [0, 0],
                size: [0, 0],
                left: 0.0,
                top: 0.0,
                advance,
            });
        };
        let bounds = outline.px_bounds();
        let (w, h) = (bounds.width() as u32, bounds.height() as u32);
        if w == 0 || h == 0 || w > self.size || h > self.size {
            return None;
        }
        let mut rgba = vec![255u8; (w * h * 4) as usize];
        for pixel in rgba.chunks_mut(4) {
            pixel[3] = 0;
        }
        outline.draw(|x, y, coverage| {
            if x < w && y < h {
                rgba[((y * w + x) * 4 + 3) as usize] =
                    (coverage.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        });
        let (layer, x, y) = self.place(w, h)?;
        self.pending.push(Upload {
            layer,
            at: [x, y],
            size: [w, h],
            rgba,
        });
        Some(Glyph {
            layer,
            at: [x, y],
            size: [w, h],
            left: bounds.min.x,
            top: bounds.min.y,
            advance,
        })
    }

    /// Shelf-pack a w by h cell with a one-texel gutter; None once every
    /// layer is full.
    fn place(&mut self, w: u32, h: u32) -> Option<(u32, u32, u32)> {
        let (mut layer, mut x, mut y, mut row) = self.shelf;
        if x + w > self.size {
            (x, y, row) = (0, y + row + 1, 0);
        }
        if y + h > self.size {
            (layer, x, y, row) = (layer + 1, 0, 0, 0);
        }
        if layer >= self.layers {
            self.full = true;
            return None;
        }
        self.shelf = (layer, x + w + 1, y, row.max(h));
        Some((self.first_layer + layer, x, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_glyphs_rasterise_pack_and_cache() {
        let mut font = SystemFont::new(10, 2, 256);
        if !font.available() {
            return;
        }
        let a = font
            .glyph(32, Weight::Regular, 'A')
            .expect("the system font draws A");
        assert_eq!(a.layer, 10);
        assert!(a.size[0] > 10 && a.size[1] > 18 && a.advance > 10.0);
        assert!(a.top < -18.0, "ink sits above the baseline");
        assert!(font.pending[0].rgba.chunks(4).any(|p| p[3] == 255));
        assert_eq!(font.glyph(32, Weight::Regular, 'A'), Some(a));
        assert_eq!(font.pending.len(), 1);
        let space = font.glyph(32, Weight::Regular, ' ').unwrap();
        assert_eq!(space.layer, u32::MAX);
        assert!(space.advance > 0.0);
        let b = font.glyph(32, Weight::Semibold, 'B').unwrap();
        assert_ne!(a.at, b.at);
        let (ascent, descent) = font.metrics(32, Weight::Regular);
        assert!(ascent > 20.0 && descent > 3.0);
    }

    #[test]
    fn the_packer_wraps_rows_then_layers_and_then_stops() {
        let mut font = SystemFont::with_fonts(4, 2, 10, None, None);
        assert_eq!(font.place(6, 4), Some((4, 0, 0)));
        assert_eq!(font.place(6, 4), Some((4, 0, 5)));
        assert_eq!(font.place(6, 4), Some((5, 0, 0)));
        assert_eq!(font.place(6, 4), Some((5, 0, 5)));
        assert_eq!(font.place(6, 4), None);
    }

    #[test]
    fn a_full_atlas_starts_over_next_frame_and_forgets_nothing_missing() {
        let mut font = SystemFont::new(10, 6, 64);
        if !font.available() {
            return;
        }
        // Big glyphs fill the six small layers.
        let mut missing = None;
        for c in 'A'..='Z' {
            if font.glyph(60, Weight::Regular, c).is_none() {
                missing = Some(c);
                break;
            }
        }
        let c = missing.expect("the atlas fills");
        assert!(font.full);
        // Not remembered as missing: after the frame it draws again.
        font.start_frame();
        assert!(!font.full && font.glyphs.is_empty());
        let again = font.glyph(60, Weight::Regular, c).expect("room again");
        assert_eq!(again.layer, 10);
        // Early layers alone never trigger a reset.
        font.start_frame();
        assert_eq!(font.glyph(60, Weight::Regular, c), Some(again));
    }

    #[test]
    fn measuring_text_packs_nothing() {
        let mut font = SystemFont::new(10, 2, 64);
        if !font.available() {
            return;
        }
        // Fitting a title tries many sizes; none of them may take atlas room.
        for pixels in 20..200 {
            for c in "LYRICS Cover placement".chars() {
                font.advance(pixels, Weight::Regular, c);
            }
        }
        assert!(font.pending.is_empty() && !font.full);
        let a = font.advance(32, Weight::Regular, 'A').unwrap();
        assert_eq!(
            Some(a),
            font.glyph(32, Weight::Regular, 'A').map(|g| g.advance)
        );
    }
}
