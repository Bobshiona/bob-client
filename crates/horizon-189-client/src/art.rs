//! The Cutstone kit's illustrated artwork (`art/`): the supplied PNGs, never
//! redrawn. Each sheet is decoded once on a background thread the first time
//! something draws from it, resampled to the size the interface shows it at
//! on a Retina display, premultiplied, mipmapped and uploaded into its own
//! layer of the interface's art texture; the decoded copies are then dropped.

/// Side of one art layer in texels.
pub const SIZE: u32 = 1024;
/// Layers: 0 icons (4x4 cells), 1 the launcher's hero, 2 Cutstone controls,
/// 3 the expansion's module icons (5x5 cells).
pub const LAYERS: u32 = 4;
/// Mip levels of a layer, down to one texel.
pub const MIPS: u32 = SIZE.ilog2() + 1;
/// A vertex's layer flag for art; the low bits hold the art layer.
pub const FLAG: u32 = 0x1000_0000;

/// Icon cells in layer 0.
const CELL: u32 = SIZE / 4;
/// Expansion icon cells in layer 3: a 5x5 grid, at least twice the size they
/// are shown at on Retina.
const SMALL_CELL: u32 = SIZE / 5;
/// Control cells in layer 2: the controls sheet's 3x3 grid.
const CONTROL_CELL: u32 = SIZE / 3;
/// The controls sheet's cell side in source pixels.
const CONTROL_SOURCE: u32 = 418;

/// The module illustrations: the kit's six (`assets/cutstone/icons`), then
/// expansion 2's seventeen (`icons-2`), each in its atlas's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Module {
    Keystrokes,
    Fps,
    Cps,
    Sprint,
    Armor,
    Effects,
    Ping,
    Zoom,
    SmoothZoom,
    Coordinates,
    Fullbright,
    Brightness,
    Particles,
    Mipmaps,
    Clouds,
    ScoreboardNumbers,
    Crosshair,
    BlockOutline,
    KeepChunks,
    MetalHud,
    RawInput,
    DynamicFov,
    FrameLimit,
}

/// The kit's module sheet holds the first six; the rest are expansion 2's.
const FIRST_MODULES: u32 = 6;
/// Expansion 2's module sheet: seventeen cells.
const SECOND_MODULES: u32 = 17;

/// The launcher's illustrated icons (`assets/cutstone/launcher`), in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Launcher {
    Launch,
    Account,
    Settings,
    /// Supplied for an Open folder action the launcher doesn't have yet.
    #[allow(dead_code)]
    Folder,
    Updates,
    ResourcePacks,
    /// Expansion 2 (`launcher-2`).
    Mods,
    Servers,
}

/// Blank Cutstone surfaces (`assets/cutstone/controls`), in sheet order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    CardNormal,
    CardHover,
    CardSelected,
    PrimaryNormal,
    PrimaryPressed,
    ButtonDisabled,
    Panel,
    Input,
    SecondaryNormal,
}

impl Control {
    const ALL: [Control; 9] = [
        Control::CardNormal,
        Control::CardHover,
        Control::CardSelected,
        Control::PrimaryNormal,
        Control::PrimaryPressed,
        Control::ButtonDisabled,
        Control::Panel,
        Control::Input,
        Control::SecondaryNormal,
    ];

    /// `material_bounds_alpha_128` from the controls manifest: the opaque
    /// surface inside the cell, in source pixels (x0, y0, x1, y1).
    fn material(self) -> [u32; 4] {
        match self {
            Control::CardNormal => [35, 103, 386, 369],
            Control::CardHover => [33, 103, 385, 369],
            Control::CardSelected => [32, 103, 383, 369],
            Control::PrimaryNormal => [29, 136, 392, 246],
            Control::PrimaryPressed => [27, 135, 391, 246],
            Control::ButtonDisabled => [26, 135, 390, 246],
            Control::Panel => [34, 13, 387, 337],
            Control::Input => [29, 124, 389, 223],
            Control::SecondaryNormal => [26, 121, 389, 226],
        }
    }
}

/// One drawable piece of the kit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Image {
    Module(Module),
    Launcher(Launcher),
    /// The standalone B mark (`brand/bob-mark.png`).
    Mark,
    /// The B monument illustration (`launcher/hero.png`).
    Hero,
    Control(Control),
}

impl Image {
    /// The art layer and the image's texel rectangle in it (x, y, w, h).
    pub fn place(self) -> (u32, [u32; 4]) {
        let cell = |index: u32| (0, [index % 4 * CELL, index / 4 * CELL, CELL, CELL]);
        match self {
            Image::Module(module) if (module as u32) < FIRST_MODULES => cell(module as u32),
            Image::Module(module) => {
                let i = module as u32 - FIRST_MODULES;
                let side = SMALL_CELL;
                (3, [i % 5 * side, i / 5 * side, side, side])
            }
            // The kit's six take cells 6-11; expansion 2's two follow the mark.
            Image::Launcher(icon) if (icon as u32) < 6 => cell(6 + icon as u32),
            Image::Launcher(icon) => cell(13 + icon as u32 - 6),
            Image::Mark => cell(12),
            Image::Hero => (1, [0, 0, SIZE, SIZE]),
            Image::Control(control) => {
                let i = control as u32;
                let side = CONTROL_CELL;
                (2, [i % 3 * side, i / 3 * side, side, side])
            }
        }
    }

    /// A control's material bounds in layer texels: the frame's opaque part.
    pub fn material(control: Control) -> [f32; 4] {
        let (_, [x, y, ..]) = Image::Control(control).place();
        let scale = CONTROL_CELL as f32 / CONTROL_SOURCE as f32;
        let [x0, y0, x1, y1] = control.material().map(|v| v as f32 * scale);
        [x as f32 + x0, y as f32 + y0, x as f32 + x1, y as f32 + y1]
    }

    /// The manifest's 36-source-pixel corner inset, in layer texels.
    pub fn corner() -> f32 {
        36.0 * CONTROL_CELL as f32 / CONTROL_SOURCE as f32
    }
}

const MODULE_ICONS: &[u8] = include_bytes!("../art/module-icons.png");
const LAUNCHER_ICONS: &[u8] = include_bytes!("../art/launcher-icons.png");
const MODULE_ICONS_2: &[u8] = include_bytes!("../art/module-icons-2.png");
const LAUNCHER_ICONS_2: &[u8] = include_bytes!("../art/launcher-icons-2.png");
const MARK: &[u8] = include_bytes!("../art/bob-mark.png");
const HERO: &[u8] = include_bytes!("../art/hero.png");
const CONTROLS: &[u8] = include_bytes!("../art/controls.png");

/// Premultiplied RGBA, `width` x `height`.
struct Image8 {
    width: u32,
    height: u32,
    rgba: Vec<f32>,
}

fn decode(png: &[u8]) -> Result<Image8, String> {
    let texture = horizon_assets_189::Assets::decode_png(png).map_err(|e| e.to_string())?;
    // Straight alpha in the PNG; filtering needs it premultiplied.
    let rgba = texture
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| {
            let a = f32::from(p[3]) / 255.0;
            [
                f32::from(p[0]) / 255.0 * a,
                f32::from(p[1]) / 255.0 * a,
                f32::from(p[2]) / 255.0 * a,
                a,
            ]
        })
        .collect();
    Ok(Image8 {
        width: texture.width,
        height: texture.height,
        rgba,
    })
}

/// Area-average `source`'s `crop` (x, y, w, h) down to `width` x `height`.
fn resample(source: &Image8, crop: [u32; 4], width: u32, height: u32) -> Image8 {
    let [cx, cy, cw, ch] = crop;
    // Per output column (and row): the source span it covers, with weights.
    let spans = |from: u32, length: u32, to: u32| -> Vec<Vec<(u32, f32)>> {
        let ratio = length as f32 / to as f32;
        (0..to)
            .map(|i| {
                let (a, b) = (i as f32 * ratio, (i + 1) as f32 * ratio);
                let mut weights = Vec::new();
                let mut s = a.floor() as u32;
                while (s as f32) < b && s < length {
                    let w = (b.min(s as f32 + 1.0) - a.max(s as f32)).max(0.0);
                    if w > 0.0 {
                        weights.push((from + s, w / ratio));
                    }
                    s += 1;
                }
                weights
            })
            .collect()
    };
    let (xs, ys) = (spans(cx, cw, width), spans(cy, ch, height));
    // Horizontal pass over the cropped rows, then vertical.
    let mut rows = vec![0.0f32; (width * ch * 4) as usize];
    for y in 0..ch {
        let line = ((cy + y) * source.width) as usize * 4;
        for (x, weights) in xs.iter().enumerate() {
            let mut sum = [0.0f32; 4];
            for &(s, w) in weights {
                let at = line + s as usize * 4;
                for (c, total) in sum.iter_mut().enumerate() {
                    *total += source.rgba[at + c] * w;
                }
            }
            let at = ((y * width) as usize + x) * 4;
            rows[at..at + 4].copy_from_slice(&sum);
        }
    }
    let mut rgba = vec![0.0f32; (width * height * 4) as usize];
    for (y, weights) in ys.iter().enumerate() {
        for x in 0..width as usize {
            let mut sum = [0.0f32; 4];
            for &(s, w) in weights {
                let at = (((s - cy) * width) as usize + x) * 4;
                for (c, total) in sum.iter_mut().enumerate() {
                    *total += rows[at + c] * w;
                }
            }
            let at = (y * width as usize + x) * 4;
            rgba[at..at + 4].copy_from_slice(&sum);
        }
    }
    Image8 {
        width,
        height,
        rgba,
    }
}

/// Copy `image` into the layer at (x, y).
fn blit(layer: &mut [f32], image: &Image8, x: u32, y: u32) {
    for row in 0..image.height {
        let from = (row * image.width * 4) as usize;
        let to = (((y + row) * SIZE + x) * 4) as usize;
        let n = (image.width * 4) as usize;
        layer[to..to + n].copy_from_slice(&image.rgba[from..from + n]);
    }
}

/// Fit `width` x `height` inside `side` keeping its aspect.
fn fit(width: u32, height: u32, side: u32) -> (u32, u32) {
    if width >= height {
        (side, (side * height / width).max(1))
    } else {
        ((side * width / height).max(1), side)
    }
}

/// Build layer `index` at full size: premultiplied linear-in-bytes floats.
fn layer(index: u32) -> Result<Vec<f32>, String> {
    let mut layer = vec![0.0f32; (SIZE * SIZE * 4) as usize];
    match index {
        0 => {
            for (sheet, first) in [(decode(MODULE_ICONS)?, 0), (decode(LAUNCHER_ICONS)?, 6)] {
                // 3x2 cells of 512 source pixels each.
                for i in 0..6 {
                    let crop = [i % 3 * 512, i / 3 * 512, 512, 512];
                    let cell = resample(&sheet, crop, CELL, CELL);
                    let at = first + i;
                    blit(&mut layer, &cell, at % 4 * CELL, at / 4 * CELL);
                }
            }
            // Expansion 2's Mods and Servers: cells 13 and 14.
            let second = decode(LAUNCHER_ICONS_2)?;
            for i in 0..2 {
                let cell = resample(&second, [i * 512, 0, 512, 512], CELL, CELL);
                let at = 13 + i;
                blit(&mut layer, &cell, at % 4 * CELL, at / 4 * CELL);
            }
            let mark = decode(MARK)?;
            let (w, h) = fit(mark.width, mark.height, CELL);
            let cell = resample(&mark, [0, 0, mark.width, mark.height], w, h);
            // Cell 12: the first of the fourth row.
            blit(&mut layer, &cell, (CELL - w) / 2, 3 * CELL + (CELL - h) / 2);
        }
        1 => {
            let hero = decode(HERO)?;
            let (w, h) = fit(hero.width, hero.height, SIZE);
            let image = resample(&hero, [0, 0, hero.width, hero.height], w, h);
            blit(&mut layer, &image, (SIZE - w) / 2, (SIZE - h) / 2);
        }
        2 => {
            let sheet = decode(CONTROLS)?;
            for (i, _) in Control::ALL.iter().enumerate() {
                let i = i as u32;
                let s = CONTROL_SOURCE;
                let crop = [i % 3 * s, i / 3 * s, s, s];
                let cell = resample(&sheet, crop, CONTROL_CELL, CONTROL_CELL);
                blit(
                    &mut layer,
                    &cell,
                    i % 3 * CONTROL_CELL,
                    i / 3 * CONTROL_CELL,
                );
            }
        }
        3 => {
            // 3 columns of 512-pixel cells, 17 used.
            let sheet = decode(MODULE_ICONS_2)?;
            for i in 0..SECOND_MODULES {
                let crop = [i % 3 * 512, i / 3 * 512, 512, 512];
                let cell = resample(&sheet, crop, SMALL_CELL, SMALL_CELL);
                blit(&mut layer, &cell, i % 5 * SMALL_CELL, i / 5 * SMALL_CELL);
            }
        }
        _ => return Err(format!("no art layer {index}")),
    }
    Ok(layer)
}

/// Layer `index` as bytes for each mip level, full size first: a box filter
/// in premultiplied alpha, so edges never darken or fringe.
pub fn mips(index: u32) -> Result<Vec<Vec<u8>>, String> {
    let mut level = layer(index)?;
    let mut side = SIZE;
    let mut out = Vec::with_capacity(MIPS as usize);
    loop {
        out.push(
            level
                .iter()
                .map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
                .collect(),
        );
        if side == 1 {
            break;
        }
        let half = side / 2;
        let mut next = vec![0.0f32; (half * half * 4) as usize];
        for y in 0..half {
            for x in 0..half {
                for c in 0..4 {
                    let at = |sx: u32, sy: u32| level[((sy * side + sx) * 4 + c) as usize];
                    next[((y * half + x) * 4 + c) as usize] = (at(2 * x, 2 * y)
                        + at(2 * x + 1, 2 * y)
                        + at(2 * x, 2 * y + 1)
                        + at(2 * x + 1, 2 * y + 1))
                        / 4.0;
                }
            }
        }
        level = next;
        side = half;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placements_stay_inside_their_layers_and_never_overlap() {
        let mut images = vec![Image::Mark, Image::Hero];
        for m in [
            Module::Keystrokes,
            Module::Fps,
            Module::Cps,
            Module::Sprint,
            Module::Armor,
            Module::Effects,
            Module::Ping,
            Module::Zoom,
            Module::SmoothZoom,
            Module::Coordinates,
            Module::Fullbright,
            Module::Brightness,
            Module::Particles,
            Module::Mipmaps,
            Module::Clouds,
            Module::ScoreboardNumbers,
            Module::Crosshair,
            Module::BlockOutline,
            Module::KeepChunks,
            Module::MetalHud,
            Module::RawInput,
            Module::DynamicFov,
            Module::FrameLimit,
        ] {
            images.push(Image::Module(m));
        }
        assert_eq!(
            Module::FrameLimit as u32 + 1,
            FIRST_MODULES + SECOND_MODULES
        );
        for l in [
            Launcher::Launch,
            Launcher::Account,
            Launcher::Settings,
            Launcher::Folder,
            Launcher::Updates,
            Launcher::ResourcePacks,
            Launcher::Mods,
            Launcher::Servers,
        ] {
            images.push(Image::Launcher(l));
        }
        images.extend(Control::ALL.map(Image::Control));
        for (i, a) in images.iter().enumerate() {
            let (la, [x, y, w, h]) = a.place();
            assert!(la < LAYERS && x + w <= SIZE && y + h <= SIZE, "{a:?}");
            for b in &images[i + 1..] {
                let (lb, [bx, by, bw, bh]) = b.place();
                let apart = la != lb || x + w <= bx || bx + bw <= x || y + h <= by || by + bh <= y;
                assert!(apart, "{a:?} overlaps {b:?}");
            }
        }
        // Material bounds sit inside their own cell.
        for control in Control::ALL {
            let (_, [x, y, w, h]) = Image::Control(control).place();
            let [x0, y0, x1, y1] = Image::material(control);
            assert!(x0 >= x as f32 && y0 >= y as f32);
            assert!(x1 <= (x + w) as f32 && y1 <= (y + h) as f32);
        }
    }

    #[test]
    fn area_resampling_keeps_coverage_and_colour() {
        // A 4x4 half-transparent white square averages to the same at 3x3.
        let source = Image8 {
            width: 4,
            height: 4,
            rgba: [0.5, 0.5, 0.5, 0.5].repeat(16),
        };
        let out = resample(&source, [0, 0, 4, 4], 3, 3);
        for v in out.rgba {
            assert!((v - 0.5).abs() < 1e-5);
        }
        // An opaque left half and clear right half meet at a mixed column.
        let mut rgba = Vec::new();
        for _ in 0..2 {
            rgba.extend([1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0]);
            rgba.extend([0.0; 8]);
        }
        let half = Image8 {
            width: 4,
            height: 2,
            rgba: rgba
                .chunks(16)
                .flat_map(|r| r.to_vec())
                .collect::<Vec<f32>>(),
        };
        let out = resample(&half, [0, 0, 4, 1], 3, 1);
        assert!((out.rgba[3] - 1.0).abs() < 1e-5);
        assert!((out.rgba[7] - 0.5).abs() < 1e-5);
        assert!(out.rgba[11].abs() < 1e-5);
    }

    #[test]
    fn supplied_art_is_the_kits_exact_files() {
        // Sizes from the kit's manifests; the bytes are used unchanged.
        for (png, size) in [
            (MODULE_ICONS, (1536, 1024)),
            (LAUNCHER_ICONS, (1536, 1024)),
            (MARK, (1254, 1254)),
            (HERO, (1254, 1254)),
            (CONTROLS, (1254, 1254)),
            (MODULE_ICONS_2, (1536, 3072)),
            (LAUNCHER_ICONS_2, (1536, 512)),
        ] {
            let image = decode(png).unwrap();
            assert_eq!((image.width, image.height), size);
        }
    }
}
