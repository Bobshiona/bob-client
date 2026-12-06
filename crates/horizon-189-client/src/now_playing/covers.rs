//! Cover decoding, pixel treatment, palette extraction and masks are run on
//! the metadata worker. Rendering only chooses an already encoded variant.
use super::Art;
use image::{
    ImageFormat, RgbaImage,
    imageops::{self, FilterType},
};
use std::hash::{Hash, Hasher};

#[derive(Debug, Default)]
pub struct Variants {
    /// Original, then 16/24/32/48 grids in each of the `TREATMENTS`; each
    /// has Pixel/Soft/Square masks.
    pub pngs: Vec<Vec<u8>>,
    pub ambient: Vec<u8>,
    pub secondary: u32,
    /// The 32 px grid in each of the `TREATMENTS`, as raw RGB (32 x 32 x 3),
    /// for the sky billboard, which draws one quad per cover pixel.
    pub raw32: Vec<Vec<u8>>,
}

/// Colour treatments of the pixel grids, in `Cover palette` order: full colour,
/// 6-level quantized, Bayer-dithered, then Minecraft's map colours and the
/// sixteen wool (dye) colours, each plain or Floyd-Steinberg dithered.
pub const TREATMENTS: usize = 7;

/// `MapColor` (1.8.9 `arn`) base colours 1..=35, read from the jar's static
/// initializer; 0 is air (transparent) and is never used for a cover.
const MAP_COLORS: [u32; 35] = [
    8368696, 16247203, 13092807, 16711680, 10526975, 10987431, 31744, 16777215, 10791096, 9923917,
    7368816, 4210943, 9402184, 16776437, 14188339, 11685080, 6724056, 15066419, 8375321, 15892389,
    5000268, 10066329, 5013401, 8339378, 3361970, 6704179, 6717235, 10040115, 1644825, 16445005,
    6085589, 4882687, 55610, 8476209, 7340544,
];

/// `MapColor.getMapColor(shade)`: each channel times 180, 220, 255 (or 135,
/// which survival maps never draw), integer-divided by 255.
fn map_shade(color: u32, shade: u32) -> [u8; 3] {
    let m = [180, 220, 255, 135][shade as usize];
    [16, 8, 0].map(|s| (((color >> s) & 255) * m / 255) as u8)
}

/// Survival map art: the 35 colours at the three drawable shades.
fn map_palette() -> Vec<[u8; 3]> {
    MAP_COLORS
        .iter()
        .flat_map(|&c| (0..3).map(move |shade| map_shade(c, shade)))
        .collect()
}

/// Wool: `EnumDyeColor`'s map colours (white is snow, index 8; orange to
/// black are 15..=29), at full shade.
fn wool_palette() -> Vec<[u8; 3]> {
    std::iter::once(8)
        .chain(15..=29)
        .map(|i: usize| map_shade(MAP_COLORS[i - 1], 2))
        .collect()
}

/// The palette colour nearest `c` ("redmean" weighted RGB distance).
fn nearest(palette: &[[u8; 3]], c: [f32; 3]) -> [u8; 3] {
    *palette
        .iter()
        .min_by(|a, b| {
            let d = |p: &[u8; 3]| {
                let r = (c[0] + f32::from(p[0])) / 2.0;
                let [dr, dg, db] = [0, 1, 2].map(|i| c[i] - f32::from(p[i]));
                (2.0 + r / 256.0) * dr * dr + 4.0 * dg * dg + (2.0 + (255.0 - r) / 256.0) * db * db
            };
            d(a).total_cmp(&d(b))
        })
        .unwrap_or(&[0, 0, 0])
}

/// Snap `im` to `palette`, optionally diffusing the error (Floyd-Steinberg).
fn paletted(im: &mut RgbaImage, palette: &[[u8; 3]], dither: bool) {
    let (w, h) = im.dimensions();
    let mut buf: Vec<[f32; 3]> = im
        .pixels()
        .map(|p| [f32::from(p[0]), f32::from(p[1]), f32::from(p[2])])
        .collect();
    for y in 0..h as usize {
        for x in 0..w as usize {
            let i = y * w as usize + x;
            let old = buf[i].map(|v| v.clamp(0.0, 255.0));
            let new = nearest(palette, old);
            let p = im.get_pixel_mut(x as u32, y as u32);
            p[0] = new[0];
            p[1] = new[1];
            p[2] = new[2];
            if !dither {
                continue;
            }
            let err = [0, 1, 2].map(|c| old[c] - f32::from(new[c]));
            let mut spread = |dx: isize, dy: usize, k: f32| {
                let (nx, ny) = (x as isize + dx, y + dy);
                if nx >= 0 && (nx as usize) < w as usize && ny < h as usize {
                    let j = ny * w as usize + nx as usize;
                    for c in 0..3 {
                        buf[j][c] += err[c] * k;
                    }
                }
            };
            spread(1, 0, 7.0 / 16.0);
            spread(-1, 1, 3.0 / 16.0);
            spread(0, 1, 5.0 / 16.0);
            spread(1, 1, 1.0 / 16.0);
        }
    }
}

fn encode(im: &RgbaImage) -> Option<Vec<u8>> {
    let mut out = std::io::Cursor::new(Vec::new());
    im.write_to(&mut out, ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

fn masked(mut im: RgbaImage, corner: usize) -> RgbaImage {
    let (w, h) = im.dimensions();
    let radius = if corner == 0 { 6.0 } else { 12.0 };
    if corner == 2 {
        return im;
    }
    for y in 0..h {
        for x in 0..w {
            let dx = (radius - (x.min(w - 1 - x) as f32 + 0.5)).max(0.0);
            let dy = (radius - (y.min(h - 1 - y) as f32 + 0.5)).max(0.0);
            let coverage = if corner == 0 {
                if dx > 2.0 && dy > 2.0 { 0.0 } else { 1.0 }
            } else {
                (radius + 0.5 - dx.hypot(dy)).clamp(0.0, 1.0)
            };
            let p = im.get_pixel_mut(x, y);
            p[3] = (p[3] as f32 * coverage) as u8;
        }
    }
    im
}

pub fn prepare(bytes: &[u8], identity: &str) -> Option<Art> {
    crate::fight_mode::wait();
    if bytes.len() > 8 << 20 {
        return None;
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(64 << 20);
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    reader.limits(limits);
    crate::fight_mode::wait();
    let source = reader.decode().ok()?.into_rgba8();
    let square = imageops::resize(&source, 128, 128, FilterType::Lanczos3);
    let png = encode(&square)?;
    let mut bins = [(0u32, [0u64; 3]); 64];
    for p in square.pixels() {
        let bin = ((p[0] as usize >> 6) << 4) | ((p[1] as usize >> 6) << 2) | (p[2] as usize >> 6);
        bins[bin].0 += 1;
        for c in 0..3 {
            bins[bin].1[c] += u64::from(p[c]);
        }
    }
    let mut palette: Vec<_> = bins
        .iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, s)| {
            let c = s.map(|v| (v / u64::from(*n)) as u32);
            (*n, c[0] << 16 | c[1] << 8 | c[2])
        })
        .collect();
    palette.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
    let accent = super::accent(&png).unwrap_or(0xF4E9D6);
    let secondary = palette
        .iter()
        .find(|(_, c)| {
            let r = (c >> 16) & 255;
            let g = (c >> 8) & 255;
            let b = c & 255;
            r.max(g).max(b) - r.min(g).min(b) > 40 && *c != accent
        })
        .map_or(0xB8C5E8, |(_, c)| *c);
    let mut pngs = Vec::new();
    for corner in 0..3 {
        crate::fight_mode::wait();
        pngs.push(encode(&masked(square.clone(), corner))?);
    }
    let (map, wool) = (map_palette(), wool_palette());
    let mut raw32 = Vec::new();
    for grid in [16, 24, 32, 48] {
        // Each block is its area's average, not one arbitrary source pixel.
        let averaged = imageops::resize(&square, grid, grid, FilterType::Triangle);
        for treatment in 0..TREATMENTS {
            crate::fight_mode::wait();
            let mut small = averaged.clone();
            if treatment >= 3 {
                let palette = if treatment <= 4 { &map } else { &wool };
                paletted(&mut small, palette, treatment % 2 == 0);
            } else if treatment != 0 {
                // Ordered Bayer dither is deterministic across frames and track seeks.
                const BAYER: [[f32; 4]; 4] = [
                    [0., 8., 2., 10.],
                    [12., 4., 14., 6.],
                    [3., 11., 1., 9.],
                    [15., 7., 13., 5.],
                ];
                for (x, y, p) in small.enumerate_pixels_mut() {
                    let noise = if treatment == 2 {
                        (BAYER[y as usize % 4][x as usize % 4] - 7.5) * 3.0
                    } else {
                        0.0
                    };
                    for c in 0..3 {
                        p[c] =
                            (((p[c] as f32 + noise).clamp(0.0, 255.0) / 51.0).round() * 51.0) as u8;
                    }
                }
            }
            if grid == 32 {
                raw32.push(small.pixels().flat_map(|p| [p[0], p[1], p[2]]).collect());
            }
            let large = imageops::resize(&small, 128, 128, FilterType::Nearest);
            for corner in 0..3 {
                crate::fight_mode::wait();
                pngs.push(encode(&masked(large.clone(), corner))?);
            }
        }
    }
    let tiny = imageops::resize(&square, 16, 16, FilterType::Nearest);
    let ambient = encode(&imageops::blur(
        &imageops::resize(&tiny, 128, 128, FilterType::Nearest),
        5.0,
    ))?;
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    identity.hash(&mut hash);
    bytes.hash(&mut hash);
    Some(Art {
        key: hash.finish(),
        png,
        accent,
        variants: Variants {
            pngs,
            ambient,
            secondary,
            raw32,
        },
    })
}

pub fn select(art: &Art, grid: u8, treatment: u8, corner: u8) -> (u64, &[u8]) {
    let treatment = usize::from(treatment).min(TREATMENTS - 1);
    // A Minecraft palette is a pixel look: at "Original" it uses the 32 px grid.
    let grid = if grid == 0 && treatment >= 3 { 3 } else { grid };
    let index = if grid == 0 {
        corner.min(2) as usize
    } else {
        3 + ((grid.clamp(1, 4) - 1) as usize * TREATMENTS + treatment) * 3 + corner.min(2) as usize
    };
    (
        art.key.wrapping_add((index as u64 + 1) << 48),
        art.variants.pngs.get(index).map_or(&art.png, Vec::as_slice),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn covers_have_all_grids_masks_and_stable_distinct_keys() {
        let art = prepare(include_bytes!("../../art/sample-cover.png"), "sample");
        // Path below is relative to src/now_playing, not the module parent.
        assert!(art.is_some());
        let art = art.unwrap();
        assert_eq!(art.variants.pngs.len(), 3 + 4 * TREATMENTS * 3);
        let (a, png) = select(&art, 1, 2, 0);
        assert_ne!(a, select(&art, 4, 0, 2).0);
        let im = image::load_from_memory(png).unwrap().into_rgba8();
        assert_eq!(im.get_pixel(0, 0)[3], 0);
        assert_eq!(im.get_pixel(64, 64)[3], 255);
        assert!(prepare(b"bad", "bad").is_none());
    }

    #[test]
    fn minecraft_palettes_match_the_jar_and_only_use_their_colours() {
        // Grass, shade 1 (220): 0x7F*220/255 = 109, 0xB2*220/255 = 153, 0x38*220/255 = 48.
        assert_eq!(map_shade(MAP_COLORS[0], 1), [109, 153, 48]);
        assert_eq!(map_palette().len(), 105);
        let wool = wool_palette();
        assert_eq!(wool.len(), 16);
        assert_eq!(wool[0], [255, 255, 255]);
        assert_eq!(wool[15], [25, 25, 25]);
        let art = prepare(include_bytes!("../../art/sample-cover.png"), "sample").unwrap();
        for (treatment, palette) in [(3, map_palette()), (6, wool)] {
            // "Original" grid with a Minecraft palette still draws the 32 px map look.
            let (_, png) = select(&art, 0, treatment, 2);
            let im = image::load_from_memory(png).unwrap().into_rgba8();
            assert!(im.pixels().all(|p| palette.contains(&[p[0], p[1], p[2]])));
        }
    }
}
