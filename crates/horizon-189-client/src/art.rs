//! The Cutstone kit's illustrated artwork (`art/`): the supplied PNGs, never
//! redrawn. Each sheet is decoded once on a background thread the first time
//! something draws from it, resampled to the size the interface shows it at
//! on a Retina display, premultiplied, mipmapped and uploaded into its own
//! layer of the interface's art texture; the decoded copies are then dropped.

/// Side of one art layer in texels.
pub const SIZE: u32 = 1024;
/// Layers: 0 icons (4x4 cells), 1 the launcher's hero, 2 Cutstone controls,
/// 3 expansion 2's module icons (5x5 cells), 4 expansion 3's module icons and
/// game-mode badges (7x7 cells), 5-7 the Stone, Obsidian and Glass HUD skins
/// (4x6 cells). Only the selected HUD theme's layer is ever decoded.
pub const LAYERS: u32 = 20;
/// The last layers are poster pages, composed at run time from the posters
/// in view (`PosterBook`), so the full set never sits in the GPU.
pub const POSTER_PAGES: u32 = 3;
pub const FIRST_PAGE: u32 = LAYERS - POSTER_PAGES;
/// Mip levels of a layer, down to one texel.
pub const MIPS: u32 = SIZE.ilog2() + 1;
/// A vertex's layer flag for art; the low bits hold the art layer.
pub const FLAG: u32 = 0x1000_0000;

/// Icon cells in layer 0.
const CELL: u32 = SIZE / 4;
/// Expansion icon cells in layer 3: a 5x5 grid, at least twice the size they
/// are shown at on Retina.
const SMALL_CELL: u32 = SIZE / 5;
/// Expansion 3's icon and badge cells in layer 4: a 7x7 grid.
const TINY_CELL: u32 = SIZE / 7;
/// HUD skin cells in layers 5-7: 4 columns by 6 rows.
const SKIN_CELL: u32 = SIZE / 6;
/// A HUD skin cell's side in source pixels.
const SKIN_SOURCE: u32 = 256;
/// Control cells in layer 2: the controls sheet's 3x3 grid.
const CONTROL_CELL: u32 = SIZE / 3;
/// The controls sheet's cell side in source pixels.
const CONTROL_SOURCE: u32 = 418;

/// The module illustrations: the kit's six (`assets/cutstone/icons`), then
/// expansion 2's seventeen (`icons-2`) and expansion 3's thirty-one
/// (`icons-3`), each in its atlas's order. Some of expansion 3's are for
/// modules still to come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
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
    Clock,
    DirectionHud,
    ComboCounter,
    ItemCounter,
    Saturation,
    ServerAddress,
    PackDisplay,
    Memory,
    DayCounter,
    HitColor,
    BlockOverlay,
    OldAnimations,
    TimeChanger,
    WeatherChanger,
    LowFire,
    NoHurtCam,
    GlintColor,
    ParticleMultiplier,
    NickHider,
    ChatTimestamps,
    CompactChat,
    OwnNametag,
    ArmorDurability,
    HeldItemInfo,
    PotionCounter,
    ArrowCounter,
    PearlCounter,
    GoldenAppleCounter,
    BedwarsResources,
    BridgeHud,
    TntTimer,
}

/// The kit's module sheet holds the first six; the rest are the expansions'.
const FIRST_MODULES: u32 = 6;
/// Expansion 2's module sheet: seventeen cells.
const SECOND_MODULES: u32 = 17;
/// Expansion 3's module sheet: thirty-one cells.
const THIRD_MODULES: u32 = 31;

/// Expansion 3's game-mode badges (`modes`), in atlas order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    All,
    BedWars,
    SkyWars,
    Duels,
    Bridge,
    Uhc,
    Practice,
}

/// Game-mode badges: seven cells.
const MODES: u32 = 7;

/// Expansion 3's HUD skin themes (`hud-themes`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Stone,
    Obsidian,
    Glass,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::Stone, Theme::Obsidian, Theme::Glass];
}

/// One theme's HUD surfaces, in atlas order. Every skin is empty: values,
/// items and directions are drawn over it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Skin {
    Plate,
    PlateGreen,
    PlateRed,
    PlateGold,
    Badge,
    Keycap,
    KeycapPressed,
    KeycapWide,
    MouseLeft,
    MouseLeftPressed,
    MouseRight,
    MouseRightPressed,
    Slot,
    SlotHighlight,
    BarTrack,
    BarGreen,
    BarYellow,
    BarRed,
    CompassStrip,
    CompassMarker,
    ComboBurst,
    Divider,
}

/// HUD skins per theme.
const SKINS: u32 = 22;

/// From each theme's manifest, in source pixels of its 256-pixel cell: the
/// material bounds (x0, y0, x1, y1), then the nine-slice cuts (x1, y1, x2,
/// y2) from `nine_slice_insets_full_cell_ltrb`.
const SKIN_BOUNDS: [[[u16; 8]; SKINS as usize]; 3] = [
    [
        [17, 87, 240, 185, 41, 111, 216, 161],
        [17, 88, 240, 185, 41, 112, 216, 161],
        [17, 88, 240, 185, 41, 112, 216, 161],
        [16, 88, 240, 185, 40, 112, 216, 161],
        [16, 61, 244, 206, 116, 85, 220, 182],
        [46, 45, 214, 217, 70, 69, 190, 193],
        [44, 45, 213, 217, 68, 69, 189, 193],
        [15, 92, 242, 174, 39, 116, 218, 150],
        [62, 41, 198, 225, 86, 65, 174, 201],
        [62, 41, 198, 225, 86, 65, 174, 201],
        [60, 41, 196, 225, 84, 65, 172, 201],
        [60, 41, 196, 225, 84, 65, 172, 201],
        [32, 32, 229, 226, 56, 56, 205, 202],
        [32, 32, 228, 226, 56, 56, 204, 202],
        [18, 94, 238, 164, 40, 116, 216, 142],
        [18, 94, 238, 164, 40, 116, 216, 142],
        [20, 94, 239, 164, 42, 116, 217, 142],
        [20, 94, 239, 164, 42, 116, 217, 142],
        [10, 88, 247, 170, 34, 112, 223, 146],
        [92, 102, 166, 157, 109, 119, 149, 140],
        [16, 73, 244, 184, 40, 97, 220, 160],
        [18, 104, 242, 151, 33, 119, 227, 136],
    ],
    [
        [21, 101, 237, 200, 45, 125, 213, 176],
        [20, 101, 237, 200, 44, 125, 213, 176],
        [20, 101, 237, 200, 44, 125, 213, 176],
        [20, 101, 237, 200, 44, 125, 213, 176],
        [19, 71, 237, 202, 119, 95, 213, 178],
        [51, 58, 207, 215, 75, 82, 183, 191],
        [51, 58, 206, 215, 75, 82, 182, 191],
        [12, 87, 245, 185, 36, 111, 221, 161],
        [61, 41, 196, 227, 85, 65, 172, 203],
        [60, 41, 196, 227, 84, 65, 172, 203],
        [60, 41, 196, 227, 84, 65, 172, 203],
        [60, 41, 196, 227, 84, 65, 172, 203],
        [36, 40, 221, 221, 60, 64, 197, 197],
        [36, 40, 220, 221, 60, 64, 196, 197],
        [16, 102, 240, 162, 35, 121, 221, 143],
        [17, 102, 240, 162, 36, 121, 221, 143],
        [17, 102, 240, 162, 36, 121, 221, 143],
        [17, 101, 240, 162, 36, 120, 221, 143],
        [10, 96, 247, 167, 33, 119, 224, 144],
        [91, 111, 166, 152, 104, 124, 153, 139],
        [18, 67, 238, 188, 42, 91, 214, 164],
        [23, 107, 234, 145, 35, 119, 222, 133],
    ],
    [
        [19, 79, 239, 182, 43, 103, 215, 158],
        [19, 79, 239, 182, 43, 103, 215, 158],
        [17, 79, 238, 182, 41, 103, 214, 158],
        [18, 79, 238, 182, 42, 103, 214, 158],
        [18, 69, 240, 196, 118, 93, 216, 172],
        [38, 41, 220, 222, 62, 65, 196, 198],
        [37, 41, 218, 222, 61, 65, 194, 198],
        [15, 88, 242, 174, 39, 112, 218, 150],
        [57, 32, 199, 226, 81, 56, 175, 202],
        [57, 33, 199, 226, 81, 57, 175, 202],
        [57, 32, 199, 226, 81, 56, 175, 202],
        [57, 33, 199, 226, 81, 57, 175, 202],
        [32, 35, 225, 226, 56, 59, 201, 202],
        [32, 35, 226, 226, 56, 59, 202, 202],
        [19, 102, 238, 159, 37, 120, 220, 141],
        [20, 102, 238, 159, 38, 120, 220, 141],
        [19, 102, 237, 158, 37, 120, 219, 140],
        [18, 102, 238, 158, 36, 120, 220, 140],
        [12, 93, 244, 163, 34, 115, 222, 141],
        [89, 105, 167, 156, 105, 121, 151, 140],
        [21, 60, 237, 197, 45, 84, 213, 173],
        [24, 111, 233, 145, 34, 121, 223, 135],
    ],
];

/// A HUD skin's nine-slice in its art layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slice {
    pub layer: u32,
    /// Texel columns: material left, the cuts, material right.
    pub us: [f32; 4],
    /// Texel rows, likewise.
    pub vs: [f32; 4],
    /// The fixed edges (left, top, right, bottom) in source pixels.
    pub edges: [f32; 4],
}

impl Slice {
    pub fn of(theme: Theme, skin: Skin) -> Slice {
        let (layer, [x, y, ..]) = Image::Skin(theme, skin).place();
        let b = SKIN_BOUNDS[theme as usize][skin as usize].map(f32::from);
        let k = SKIN_CELL as f32 / SKIN_SOURCE as f32;
        let (x, y) = (x as f32, y as f32);
        Slice {
            layer,
            us: [b[0], b[4], b[6], b[2]].map(|u| x + u * k),
            vs: [b[1], b[5], b[7], b[3]].map(|v| y + v * k),
            edges: [b[4] - b[0], b[5] - b[1], b[2] - b[6], b[3] - b[7]],
        }
    }

    /// The material's size in source pixels.
    pub fn size(self) -> (f32, f32) {
        let k = SKIN_SOURCE as f32 / SKIN_CELL as f32;
        ((self.us[3] - self.us[0]) * k, (self.vs[3] - self.vs[0]) * k)
    }
}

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
    Mode(Mode),
    Skin(Theme, Skin),
    /// The poster interface's packed layers (`art/poster-*.png`, 0 cards,
    /// 1 icons, 2 chrome, 3 motion): a texel rectangle (x, y, w, h).
    Poster(u32, [u32; 4]),
}

impl Image {
    /// The art layer and the image's texel rectangle in it (x, y, w, h).
    pub fn place(self) -> (u32, [u32; 4]) {
        let cell = |index: u32| (0, [index % 4 * CELL, index / 4 * CELL, CELL, CELL]);
        let tiny = |i: u32| {
            let side = TINY_CELL;
            (4, [i % 7 * side, i / 7 * side, side, side])
        };
        match self {
            Image::Module(module) if (module as u32) < FIRST_MODULES => cell(module as u32),
            Image::Module(module) if (module as u32) < FIRST_MODULES + SECOND_MODULES => {
                let i = module as u32 - FIRST_MODULES;
                let side = SMALL_CELL;
                (3, [i % 5 * side, i / 5 * side, side, side])
            }
            Image::Module(module) => tiny(module as u32 - FIRST_MODULES - SECOND_MODULES),
            Image::Mode(mode) => tiny(THIRD_MODULES + mode as u32),
            Image::Skin(theme, skin) => {
                let (i, side) = (skin as u32, SKIN_CELL);
                (5 + theme as u32, [i % 4 * side, i / 4 * side, side, side])
            }
            // The kit's six take cells 6-11; expansion 2's two follow the mark.
            Image::Launcher(icon) if (icon as u32) < 6 => cell(6 + icon as u32),
            Image::Launcher(icon) => cell(13 + icon as u32 - 6),
            Image::Mark => cell(12),
            Image::Hero => (1, [0, 0, SIZE, SIZE]),
            Image::Poster(sheet, rect) => (8 + sheet.min(8), rect),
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
const MODULE_ICONS_3: &[u8] = include_bytes!("../art/module-icons-3.png");
const MODES_SHEET: &[u8] = include_bytes!("../art/modes.png");
/// The poster interface, packed by `pack_poster_ui.py` into ready layers.
const POSTER_SHEETS: [&[u8]; 9] = [
    include_bytes!("../art/poster-cards.png"),
    include_bytes!("../art/poster-icons.png"),
    include_bytes!("../art/poster-chrome.png"),
    include_bytes!("../art/poster-motion.png"),
    include_bytes!("../art/poster-tray.png"),
    include_bytes!("../art/poster-front.png"),
    include_bytes!("../art/poster-wear.png"),
    include_bytes!("../art/poster-sheet.png"),
    include_bytes!("../art/poster-controls.png"),
];
const HUD_SHEETS: [&[u8]; 3] = [
    include_bytes!("../art/hud-stone.png"),
    include_bytes!("../art/hud-obsidian.png"),
    include_bytes!("../art/hud-glass.png"),
];

/// A decoded sheet: straight-alpha RGBA bytes, as supplied.
struct Sheet {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Sheet {
    /// The texel at byte offset `at`, premultiplied for filtering.
    fn texel(&self, at: usize) -> [f32; 4] {
        let p = &self.rgba[at..at + 4];
        let a = f32::from(p[3]) / 255.0;
        [
            f32::from(p[0]) / 255.0 * a,
            f32::from(p[1]) / 255.0 * a,
            f32::from(p[2]) / 255.0 * a,
            a,
        ]
    }
}

/// Premultiplied RGBA, `width` x `height`.
struct Image8 {
    width: u32,
    height: u32,
    rgba: Vec<f32>,
}

fn decode(png: &[u8]) -> Result<Sheet, String> {
    let texture = horizon_assets_189::Assets::decode_png(png).map_err(|e| e.to_string())?;
    Ok(Sheet {
        width: texture.width,
        height: texture.height,
        rgba: texture.rgba,
    })
}

/// Area-average `source`'s `crop` (x, y, w, h) down to `width` x `height`,
/// premultiplying as it reads.
fn resample(source: &Sheet, crop: [u32; 4], width: u32, height: u32) -> Image8 {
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
                let texel = source.texel(line + s as usize * 4);
                for (total, v) in sum.iter_mut().zip(texel) {
                    *total += v * w;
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
        4 => {
            // 3 columns of 512-pixel cells: 31 icons, then 7 badges.
            let icons = decode(MODULE_ICONS_3)?;
            for i in 0..THIRD_MODULES {
                let cell = resample(
                    &icons,
                    [i % 3 * 512, i / 3 * 512, 512, 512],
                    TINY_CELL,
                    TINY_CELL,
                );
                blit(&mut layer, &cell, i % 7 * TINY_CELL, i / 7 * TINY_CELL);
            }
            drop(icons);
            let modes = decode(MODES_SHEET)?;
            for m in 0..MODES {
                let i = THIRD_MODULES + m;
                let cell = resample(
                    &modes,
                    [m % 3 * 512, m / 3 * 512, 512, 512],
                    TINY_CELL,
                    TINY_CELL,
                );
                blit(&mut layer, &cell, i % 7 * TINY_CELL, i / 7 * TINY_CELL);
            }
        }
        5..=7 => {
            // 4 columns of 256-pixel cells, 22 used.
            let sheet = decode(HUD_SHEETS[(index - 5) as usize])?;
            for i in 0..SKINS {
                let s = SKIN_SOURCE;
                let crop = [i % 4 * s, i / 4 * s, s, s];
                let cell = resample(&sheet, crop, SKIN_CELL, SKIN_CELL);
                blit(&mut layer, &cell, i % 4 * SKIN_CELL, i / 4 * SKIN_CELL);
            }
        }
        8..=16 => {
            let sheet = decode(POSTER_SHEETS[(index - 8) as usize])?;
            let (w, h) = (sheet.width.min(SIZE), sheet.height.min(SIZE));
            let image = resample(&sheet, [0, 0, w, h], w, h);
            blit(&mut layer, &image, 0, 0);
        }
        _ => return Err(format!("no art layer {index}")),
    }
    Ok(layer)
}

/// Layer `index` as bytes for each mip level, full size first: a box filter
/// in premultiplied alpha, so edges never darken or fringe.
pub fn mips(index: u32) -> Result<Vec<Vec<u8>>, String> {
    Ok(mip_chain(layer(index)?))
}

/// A poster page's cells: the first page's two large ones (the poster in
/// front), then two pages of six, all in the posters' 720 x 1040 shape and
/// a few texels apart so mips don't bleed.
pub fn page_cells(page: u32) -> &'static [[u32; 4]] {
    const LARGE: [[u32; 4]; 2] = [[0, 0, 504, 728], [512, 0, 504, 728]];
    const SMALL: [[u32; 4]; 6] = [
        [0, 0, 336, 486],
        [344, 0, 336, 486],
        [688, 0, 336, 486],
        [0, 496, 336, 486],
        [344, 496, 336, 486],
        [688, 496, 336, 486],
    ];
    if page == 0 { &LARGE } else { &SMALL }
}

/// Poster page `page` with these posters (PNG) in its cells, as mip levels.
pub fn poster_page(page: u32, cells: &[Option<&[u8]>]) -> Result<Vec<Vec<u8>>, String> {
    let mut layer = vec![0.0f32; (SIZE * SIZE * 4) as usize];
    for (cell, art) in page_cells(page).iter().zip(cells) {
        let Some(art) = art else { continue };
        let sheet = decode(art)?;
        let [x, y, w, h] = *cell;
        let image = resample(&sheet, [0, 0, sheet.width, sheet.height], w, h);
        blit(&mut layer, &image, x, y);
    }
    Ok(mip_chain(layer))
}

/// Which posters sit in which poster-page cells. Each frame the menu asks
/// for the posters it draws (`want`); `plan` keeps the cells that still
/// hold one, fills cells holding posters no longer in view, and names the
/// pages to rebuild; a page shows its new posters once built (`built`).
#[derive(Default)]
pub struct PosterBook {
    /// This frame's posters: key, PNG bytes, and whether large.
    wanted: Vec<(u64, &'static [u8], bool)>,
    pages: [Page; POSTER_PAGES as usize],
}

#[derive(Clone, Default)]
struct Page {
    want: Vec<Option<(u64, &'static [u8])>>,
    shown: Vec<Option<u64>>,
    building: bool,
}

impl PosterBook {
    /// Captures must include every requested poster, including pages whose
    /// PNG decoding has not finished yet.
    pub fn ready(&self) -> bool {
        self.wanted
            .iter()
            .all(|(key, _, large)| self.find(*key, *large).is_some())
            && self.pages.iter().all(|p| {
                !p.building
                    && p.want
                        .iter()
                        .map(|c| c.map(|(k, _)| k))
                        .eq(p.shown.iter().copied())
            })
    }

    pub fn want(&mut self, key: u64, art: &'static [u8], large: bool) {
        match self.wanted.iter_mut().find(|w| w.0 == key) {
            Some(w) => w.2 |= large,
            None => self.wanted.push((key, art, large)),
        }
    }

    /// Where `key` shows now (art layer, texel rectangle): a large cell
    /// first when `large`.
    pub fn find(&self, key: u64, large: bool) -> Option<(u32, [u32; 4])> {
        let order: [usize; 3] = if large { [0, 1, 2] } else { [1, 2, 0] };
        order.into_iter().find_map(|p| {
            let i = self.pages[p].shown.iter().position(|c| *c == Some(key))?;
            Some((FIRST_PAGE + p as u32, page_cells(p as u32)[i]))
        })
    }

    /// Place this frame's posters; the pages to build now, with their cells.
    pub fn plan(&mut self) -> Vec<(u32, Vec<Option<(u64, &'static [u8])>>)> {
        let wanted = std::mem::take(&mut self.wanted);
        for (p, page) in self.pages.iter_mut().enumerate() {
            let n = page_cells(p as u32).len();
            if page.want.len() != n {
                page.want = vec![None; n];
                page.shown = vec![None; n];
            }
        }
        if !wanted.is_empty() {
            let large: Vec<_> = wanted.iter().filter(|w| w.2).map(|w| (w.0, w.1)).collect();
            let all: Vec<_> = wanted.iter().map(|w| (w.0, w.1)).collect();
            Self::place(&mut [&mut self.pages[0]], &large);
            let [_, one, two] = &mut self.pages;
            Self::place(&mut [one, two], &all);
        }
        let mut builds = Vec::new();
        for (p, page) in self.pages.iter_mut().enumerate() {
            let keys: Vec<Option<u64>> = page.want.iter().map(|c| c.map(|(k, _)| k)).collect();
            if !page.building && keys != page.shown {
                page.building = true;
                builds.push((p as u32, page.want.clone()));
            }
        }
        builds
    }

    /// Keep posters already placed; put new ones in cells whose poster is
    /// out of view.
    fn place(pages: &mut [&mut Page], keys: &[(u64, &'static [u8])]) {
        let placed = |pages: &[&mut Page], key: u64| {
            pages
                .iter()
                .any(|p| p.want.iter().any(|c| c.is_some_and(|(k, _)| k == key)))
        };
        for &(key, art) in keys {
            if placed(pages, key) {
                continue;
            }
            let free = pages.iter_mut().find_map(|p| {
                p.want
                    .iter_mut()
                    .find(|c| c.is_none_or(|(k, _)| !keys.iter().any(|(x, _)| *x == k)))
            });
            if let Some(cell) = free {
                *cell = Some((key, art));
            }
        }
    }

    /// Page `page` was built with `cells`: they show from now on.
    pub fn built(&mut self, page: u32, cells: &[Option<u64>]) {
        let page = &mut self.pages[page as usize];
        page.shown = cells.to_vec();
        page.building = false;
    }
}

/// Mip levels of a full layer, full size first.
fn mip_chain(layer: Vec<f32>) -> Vec<Vec<u8>> {
    let mut level = layer;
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
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_poster_book_places_posters_in_view_and_shows_them_once_built() {
        static A: [u8; 1] = [1];
        let mut book = PosterBook::default();
        // Nothing shows before its page is built.
        book.want(1, &A, true);
        book.want(2, &A, false);
        assert_eq!(book.find(1, true), None);
        let builds = book.plan();
        let pages: Vec<u32> = builds.iter().map(|b| b.0).collect();
        assert_eq!(pages, [0, 1], "the large page and the first small one");
        // A page still building isn't asked for again.
        book.want(1, &A, true);
        book.want(2, &A, false);
        assert!(book.plan().is_empty());
        for (page, cells) in &builds {
            let keys: Vec<Option<u64>> = cells.iter().map(|c| c.map(|(k, _)| k)).collect();
            book.built(*page, &keys);
        }
        assert_eq!(book.find(1, true), Some((FIRST_PAGE, page_cells(0)[0])));
        assert_eq!(
            book.find(2, false),
            Some((FIRST_PAGE + 1, page_cells(1)[1]))
        );
        // Posters already placed stay put; a new one takes a free cell.
        book.want(2, &A, false);
        book.want(3, &A, false);
        let builds = book.plan();
        assert_eq!(builds.len(), 1);
        let cells = &builds[0].1;
        assert_eq!(cells[1].map(|c| c.0), Some(2));
        assert!(cells.iter().any(|c| c.is_some_and(|(k, _)| k == 3)));
        // Cells line up inside their layer without touching.
        for page in 0..POSTER_PAGES {
            let cells = page_cells(page);
            for (i, a) in cells.iter().enumerate() {
                assert!(a[0] + a[2] <= SIZE && a[1] + a[3] <= SIZE);
                for b in &cells[i + 1..] {
                    let apart = a[0] + a[2] < b[0]
                        || b[0] + b[2] < a[0]
                        || a[1] + a[3] < b[1]
                        || b[1] + b[3] < a[1];
                    assert!(apart, "{a:?} {b:?}");
                }
            }
        }
    }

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
        assert_eq!(
            Module::TntTimer as u32 + 1,
            FIRST_MODULES + SECOND_MODULES + THIRD_MODULES
        );
        for m in [
            Module::Clock,
            Module::DirectionHud,
            Module::BedwarsResources,
            Module::BridgeHud,
            Module::TntTimer,
        ] {
            images.push(Image::Module(m));
        }
        for mode in [
            Mode::All,
            Mode::BedWars,
            Mode::SkyWars,
            Mode::Duels,
            Mode::Bridge,
            Mode::Uhc,
            Mode::Practice,
        ] {
            images.push(Image::Mode(mode));
        }
        assert_eq!(Mode::Practice as u32 + 1, MODES);
        const { assert!(THIRD_MODULES + MODES <= 49) };
        for theme in Theme::ALL {
            for skin in [Skin::Plate, Skin::Keycap, Skin::Slot, Skin::Divider] {
                images.push(Image::Skin(theme, skin));
            }
        }
        assert_eq!(Skin::Divider as u32 + 1, SKINS);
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
    fn hud_skins_slice_inside_their_own_cells() {
        for theme in Theme::ALL {
            for i in 0..SKINS as usize {
                let b = SKIN_BOUNDS[theme as usize][i];
                // Material left < cut < cut < material right, and likewise down.
                assert!(b[0] <= b[4] && b[4] < b[6] && b[6] <= b[2], "{theme:?} {i}");
                assert!(b[1] <= b[5] && b[5] < b[7] && b[7] <= b[3], "{theme:?} {i}");
                assert!(b[2] <= 256 && b[3] <= 256);
            }
            let plate = Slice::of(theme, Skin::Plate);
            let (_, [x, y, w, h]) = Image::Skin(theme, Skin::Plate).place();
            assert!(plate.us[0] >= x as f32 && plate.us[3] <= (x + w) as f32);
            assert!(plate.vs[0] >= y as f32 && plate.vs[3] <= (y + h) as f32);
            // Stone's plate: 24-pixel corners on a 223 x 98 surface.
            if theme == Theme::Stone {
                assert_eq!(plate.edges, [24.0, 24.0, 24.0, 24.0]);
                let (pw, ph) = plate.size();
                assert!((pw - 223.0).abs() < 0.01 && (ph - 98.0).abs() < 0.01);
            }
        }
    }

    #[test]
    fn area_resampling_keeps_coverage_and_colour() {
        // A 4x4 half-transparent white square averages to the same at 3x3.
        let source = Sheet {
            width: 4,
            height: 4,
            rgba: [255, 255, 255, 128].repeat(16),
        };
        let out = resample(&source, [0, 0, 4, 4], 3, 3);
        for v in out.rgba {
            assert!((v - 128.0 / 255.0).abs() < 1e-5);
        }
        // An opaque left half and clear right half meet at a mixed column.
        let mut rgba = Vec::new();
        for _ in 0..2 {
            rgba.extend([255, 0, 0, 255, 255, 0, 0, 255]);
            rgba.extend([0; 8]);
        }
        let half = Sheet {
            width: 4,
            height: 2,
            rgba,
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
            (MODULE_ICONS_3, (1536, 5632)),
            (MODES_SHEET, (1536, 1536)),
            (HUD_SHEETS[0], (1024, 1536)),
            (HUD_SHEETS[1], (1024, 1536)),
            (HUD_SHEETS[2], (1024, 1536)),
        ] {
            let image = decode(png).unwrap();
            assert_eq!((image.width, image.height), size);
        }
    }
}
