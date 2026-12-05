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
    /// Original, then 16/24/32/48 grids with full/quantized/dithered colour;
    /// each has Pixel/Soft/Square masks.
    pub pngs: Vec<Vec<u8>>,
    pub ambient: Vec<u8>,
    pub secondary: u32,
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
        pngs.push(encode(&masked(square.clone(), corner))?);
    }
    for grid in [16, 24, 32, 48] {
        for treatment in 0..3 {
            let mut small = imageops::resize(&source, grid, grid, FilterType::Nearest);
            if treatment != 0 {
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
            let large = imageops::resize(&small, 128, 128, FilterType::Nearest);
            for corner in 0..3 {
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
        },
    })
}

pub fn select(art: &Art, grid: u8, treatment: u8, corner: u8) -> (u64, &[u8]) {
    let index = if grid == 0 {
        corner.min(2) as usize
    } else {
        3 + ((grid.clamp(1, 4) - 1) as usize * 3 + treatment.min(2) as usize) * 3
            + corner.min(2) as usize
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
        assert_eq!(art.variants.pngs.len(), 39);
        let (a, png) = select(&art, 1, 2, 0);
        assert_ne!(a, select(&art, 4, 0, 2).0);
        let im = image::load_from_memory(png).unwrap().into_rgba8();
        assert_eq!(im.get_pixel(0, 0)[3], 0);
        assert_eq!(im.get_pixel(64, 64)[3], 255);
        assert!(prepare(b"bad", "bad").is_none());
    }
}
