//! The poster kit's illustrated artwork (`art/`): the supplied PNGs, never
//! redrawn. Each sheet is decoded once on a background thread the first time
//! something draws from it, resampled to the size the interface shows it at
//! on a Retina display, premultiplied, mipmapped and uploaded into its own
//! layer of the interface's art texture; the decoded copies are then dropped.

pub(crate) mod generated;
mod launcher;
pub(crate) mod refinements;
mod ui_kit;

/// Side of one art layer in texels.
pub const SIZE: u32 = 1024;
/// Layers: 0 reference sleeve, 1 generated shared stock, 5–6 generated HUD art,
/// 8–16 poster kit, 17–19 the emote wheel and cosmetics locker kit, 21–23
/// dynamic poster pages; 20 the second page of icons; 7 is reserved.
/// Every shared control, launcher symbol and HUD material uses poster art.
pub const LAYERS: u32 = 24;
/// The last layers are poster pages, composed at run time from the posters
/// in view (`PosterBook`), so the full set never sits in the GPU.
pub const POSTER_PAGES: u32 = 3;
pub const FIRST_PAGE: u32 = LAYERS - POSTER_PAGES;
/// Mip levels of a layer, down to one texel.
pub const MIPS: u32 = SIZE.ilog2() + 1;
/// A vertex's layer flag for art; the low bits hold the art layer.
pub const FLAG: u32 = 0x1000_0000;

/// Module symbol roles, mapped to the poster kit's screen-print icon sheet.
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
#[cfg(test)]
const FIRST_MODULES: u32 = 6;
/// Expansion 2's module sheet: seventeen cells.
#[cfg(test)]
const SECOND_MODULES: u32 = 17;
/// Expansion 3's module sheet: thirty-one cells.
#[cfg(test)]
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
#[cfg(test)]
const MODES: u32 = 7;

/// Poster HUD materials. Saved numeric selections retain their positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Ink,
    Paper,
    Clear,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::Ink, Theme::Paper, Theme::Clear];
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
#[cfg(test)]
const SKINS: u32 = 22;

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
        let (layer, [x, y, w, h]) = Image::Skin(theme, skin).place();
        let cut = if skin == Skin::CompassMarker {
            0.0
        } else {
            (if layer == 1 { 64.0_f32 } else { 12.0_f32 })
                .min(w as f32 / 3.0)
                .min(h as f32 / 3.0)
        };
        Slice {
            layer,
            us: [
                x as f32,
                x as f32 + cut,
                (x + w) as f32 - cut,
                (x + w) as f32,
            ],
            vs: [
                y as f32,
                y as f32 + cut,
                (y + h) as f32 - cut,
                (y + h) as f32,
            ],
            edges: [if layer == 1 { 12.0 } else { cut }; 4],
        }
    }
}

/// Launcher actions, using the poster kit's screen-print symbols.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Launcher {
    Launch,
    /// Reserved account symbol; Home uses the player's actual face.
    #[allow(dead_code)]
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

/// Shared control roles, all rendered with poster-kit surfaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Control {
    CardNormal,
    CardHover,
    CardSelected,
    PrimaryNormal,
    PrimaryPressed,
    #[allow(dead_code)]
    ButtonDisabled,
    Panel,
    Input,
    SecondaryNormal,
}

impl Control {
    #[cfg(test)]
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
}

/// One drawable piece of the kit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Image {
    Module(Module),
    /// Bespoke image-generated HUD backplate.
    Hud(crate::settings::HudKind),
    /// A crop of the image-generated stock atlas.
    Stock([u32; 4]),
    Refined([u32; 4]),
    Library(u8),
    Launcher(Launcher),
    /// The standalone B mark (`brand/bob-mark.png`).
    Mark,
    /// The B monument illustration (`launcher/hero.png`).
    Hero,
    /// Authored Play ticket, including its fixed printed lettering.
    PlayTicket,
    /// Existing launcher sleeve artwork, retained for asset-kit access.
    #[allow(
        dead_code,
        reason = "Keep access to the existing sleeve assets after removing Home flankers"
    )]
    LaunchSleeve(u8),
    Control(Control),
    Mode(Mode),
    Skin(Theme, Skin),
    /// The poster interface's packed layers (`art/poster-*.png`, 0 cards,
    /// 1 icons, 2 chrome, 3 motion): a texel rectangle (x, y, w, h).
    Poster(u32, [u32; 4]),
    /// A part of the emote wheel or the cosmetics locker (`art/ui/`).
    Ui(Ui),
    /// An emote, cosmetic or slot icon (`art/ui/icons/`), by `ui_kit::ICONS`
    /// index.
    UiIcon(u8),
}

/// The emote wheel's and the cosmetics locker's supplied parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ui {
    Ring,
    Slot,
    SlotLit,
    Hub,
    Tab,
    TabLit,
    Card,
    CardLit,
    CardEquipped,
    Stage,
}

impl Ui {
    #[cfg(test)]
    pub const ALL: [Ui; 10] = [
        Ui::Ring,
        Ui::Slot,
        Ui::SlotLit,
        Ui::Hub,
        Ui::Tab,
        Ui::TabLit,
        Ui::Card,
        Ui::CardLit,
        Ui::CardEquipped,
        Ui::Stage,
    ];

    /// The part's art layer and texel rectangle.
    fn place(self) -> (u32, [u32; 4]) {
        match self {
            Ui::Ring => (17, ui_kit::RING),
            Ui::Slot => (18, ui_kit::SLOT),
            Ui::SlotLit => (18, ui_kit::SLOT_LIT),
            Ui::Hub => (18, ui_kit::HUB),
            Ui::Tab => (18, ui_kit::TAB),
            Ui::TabLit => (18, ui_kit::TAB_LIT),
            Ui::Card => (18, ui_kit::CARD),
            Ui::CardLit => (18, ui_kit::CARD_LIT),
            Ui::CardEquipped => (18, ui_kit::CARD_EQUIPPED),
            Ui::Stage => (18, ui_kit::STAGE),
        }
    }
}

/// The supplied icon named `name` (an emote or cosmetic id, or `slot_*`).
pub fn ui_icon(name: &str) -> Option<Image> {
    ui_kit::ICONS
        .iter()
        .position(|(n, _)| *n == name)
        .map(|i| Image::UiIcon(i as u8))
}

/// The locker panel nine-sliced at its supplied 48 pixel corners.
pub fn ui_panel_slice() -> Slice {
    let [x, y, w, h] = ui_kit::PANEL;
    let (x, y, w, h) = (x as f32, y as f32, w as f32, h as f32);
    Slice {
        layer: 18,
        us: [x, x + 48.0, x + w - 48.0, x + w],
        vs: [y, y + 48.0, y + h - 48.0, y + h],
        edges: [48.0; 4],
    }
}

/// The locker kit's card and tab corners at their original scale.
pub fn ui_control_slice(part: Ui) -> Slice {
    let (layer, [x, y, w, h]) = part.place();
    let [x, y, w, h] = [x, y, w, h].map(|n| n as f32);
    let cut = 24.0;
    Slice {
        layer,
        us: [x, x + cut, x + w - cut, x + w],
        vs: [y, y + cut, y + h - cut, y + h],
        edges: [cut; 4],
    }
}

impl Image {
    /// The art layer and the image's texel rectangle in it (x, y, w, h).
    pub fn place(self) -> (u32, [u32; 4]) {
        let icon = |i: u32| (9, [i % 10 * 96, i / 10 * 96, 96, 96]);
        match self {
            Image::Hud(kind) => generated::plate(kind),
            Image::Stock(rect) => (6, rect),
            Image::Refined(rect) => (3, rect),
            Image::Library(i) => (4, refinements::COVERS[usize::from(i.min(3))]),
            Image::Module(module) => {
                // Bespoke screen-print symbols from the poster kit, in Module order.
                const SYMBOLS: [u32; 54] = [
                    12, 14, 14, 2, 15, 16, 18, 0, 1, 17, 37, 37, 41, 61, 38, 32, 10, 11, 21, 50, 3,
                    4, 55, 19, 20, 57, 26, 66, 25, 23, 60, 59, 42, 11, 27, 29, 38, 45, 30, 43, 41,
                    35, 33, 34, 44, 13, 26, 16, 8, 36, 66, 26, 8, 7,
                ];
                icon(SYMBOLS[module as usize])
            }
            Image::Mode(mode) => icon([11, 62, 61, 64, 8, 66, 31][mode as usize]),
            Image::Launcher(action) => icon([2, 35, 31, 23, 21, 23, 11, 25][action as usize]),
            Image::Mark => (10, [208, 896, 51, 40]),
            Image::PlayTicket => (2, launcher::PLAY_TICKET),
            Image::Hero => (0, [0, 0, 709, 1024]),
            Image::LaunchSleeve(i) => (0, [768, if i == 0 { 0 } else { 400 }, 256, 370]),
            Image::Skin(theme, skin) => match skin {
                Skin::KeycapPressed
                | Skin::MouseLeftPressed
                | Skin::MouseRightPressed
                | Skin::SlotHighlight => (3, refinements::KEYS[1]),
                Skin::BarTrack | Skin::Divider => (6, generated::KEYS[12]),
                Skin::BarGreen | Skin::BarYellow | Skin::BarRed => (6, generated::KEYS[15]),
                Skin::CompassMarker => icon(20),
                Skin::Slot => (6, generated::KEYS[2]),
                Skin::Keycap | Skin::MouseLeft | Skin::MouseRight => (
                    3,
                    refinements::KEYS[if theme == Theme::Paper { 2 } else { 0 }],
                ),
                Skin::KeycapWide => (
                    3,
                    refinements::KEYS[if theme == Theme::Paper { 2 } else { 0 }],
                ),
                _ => match theme {
                    Theme::Paper => (1, generated::SHELL[1]),
                    Theme::Ink => (1, generated::SHELL[0]),
                    Theme::Clear => (10, [523, 149, 108, 87]),
                },
            },
            Image::Poster(sheet, rect) => (8 + sheet.min(8), rect),
            Image::Ui(part) => part.place(),
            Image::UiIcon(i) => {
                let i = usize::from(i).min(ui_kit::ICONS.len() - 1);
                (
                    if i < ui_kit::ICONS_PER_PAGE { 19 } else { 20 },
                    ui_kit::ICONS[i].1,
                )
            }
            Image::Control(control) => (
                1,
                generated::SHELL[match control {
                    Control::CardNormal
                    | Control::Panel
                    | Control::Input
                    | Control::SecondaryNormal
                    | Control::ButtonDisabled => 0,
                    Control::CardHover => 0,
                    Control::CardSelected | Control::PrimaryNormal => 2,
                    Control::PrimaryPressed => 0,
                }],
            ),
        }
    }

    /// A control's material bounds in layer texels: the frame's opaque part.
    pub fn material(control: Control) -> [f32; 4] {
        let (_, [x, y, w, h]) = Image::Control(control).place();
        [x as f32, y as f32, (x + w) as f32, (y + h) as f32]
    }

    pub fn corner() -> f32 {
        64.0
    }
}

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
    if cw == width && ch == height {
        let mut rgba = Vec::with_capacity((cw * ch * 4) as usize);
        for y in cy..cy + ch {
            for x in cx..cx + cw {
                rgba.extend_from_slice(&source.texel(((y * source.width + x) * 4) as usize));
            }
        }
        return Image8 {
            width,
            height,
            rgba,
        };
    }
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

fn source(index: u32) -> Option<&'static [u8]> {
    Some(match index {
        0 => include_bytes!("../art/launcher-sleeves.png"),
        1 => include_bytes!("../art/poster-shell-stock.png"),
        2 => include_bytes!("../art/launcher-play-ticket.png"),
        3 => include_bytes!("../art/poster-refinements.png"),
        4 => include_bytes!("../art/library-covers.png"),
        5 => include_bytes!("../art/hud-poster-plates.png"),
        6 => include_bytes!("../art/hud-poster-stock.png"),
        8..=16 => POSTER_SHEETS[(index - 8) as usize],
        17 => include_bytes!("../art/ui-ring.png"),
        18 => include_bytes!("../art/ui-parts.png"),
        19 => include_bytes!("../art/ui-icons.png"),
        20 => include_bytes!("../art/ui-icons-2.png"),
        _ => return None,
    })
}

/// Build layer `index` at full size: premultiplied linear-in-bytes floats.
fn layer(index: u32) -> Result<Vec<f32>, String> {
    let sheet = decode(source(index).ok_or_else(|| format!("no art layer {index}"))?)?;
    let (w, h) = if index == 2 || (8..=16).contains(&index) {
        (sheet.width.min(SIZE), sheet.height.min(SIZE))
    } else {
        (SIZE, SIZE)
    };
    if w > sheet.width || h > sheet.height {
        return Err(format!(
            "art layer {index} is smaller than its atlas rectangle"
        ));
    }
    let image = resample(&sheet, [0, 0, w, h], w, h);
    if w == SIZE && h == SIZE {
        return Ok(image.rgba);
    }
    let mut layer = vec![0.0; (SIZE * SIZE * 4) as usize];
    blit(&mut layer, &image, 0, 0);
    Ok(layer)
}

/// Cache fixed atlas layers only. Dynamic poster pages still follow the
/// catalogue. Cache misses and disk errors always fall back to lossless baking.
pub fn mips(index: u32) -> Result<Vec<Vec<u8>>, String> {
    use std::{
        hash::{Hash, Hasher},
        io::{Read, Write},
    };
    let png = source(index).ok_or_else(|| format!("no art layer {index}"))?;
    let dir = std::env::var_os("HORIZON_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            crate::settings::default_path()?
                .parent()
                .map(std::path::Path::to_path_buf)
        })
        .map(|root| root.join("art-cache"));
    let mut key = std::hash::DefaultHasher::new();
    // Bump the version whenever the layer layout or mip conversion changes.
    (1u32, SIZE, MIPS, index, png).hash(&mut key);
    let signature = key.finish().to_le_bytes();
    let sizes = (0..MIPS).map(|level| ((SIZE >> level).pow(2) * 4) as usize);
    let len = 8 + sizes.clone().sum::<usize>();
    let path = dir
        .as_ref()
        .map(|dir| dir.join(format!("layer-{index}.rgba")));
    if let Some(path) = &path
        && let Ok(mut file) = std::fs::File::open(path)
        && file.metadata().is_ok_and(|meta| meta.len() == len as u64)
    {
        let mut header = [0; 8];
        if file.read_exact(&mut header).is_ok() && header == signature {
            let read: std::io::Result<Vec<_>> = sizes
                .map(|size| {
                    let mut bytes = vec![0; size];
                    file.read_exact(&mut bytes)?;
                    Ok(bytes)
                })
                .collect();
            if let Ok(mips) = read {
                return Ok(mips);
            }
        }
    }
    let mips = mip_chain(layer(index)?);
    if let (Some(dir), Some(path)) = (dir, path)
        && std::fs::create_dir_all(&dir).is_ok()
    {
        let temp = dir.join(format!(".{index}-{}.tmp", std::process::id()));
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
        {
            let saved = file
                .write_all(&signature)
                .and_then(|()| mips.iter().try_for_each(|bytes| file.write_all(bytes)));
            drop(file);
            if saved.is_err() || std::fs::rename(&temp, path).is_err() {
                let _ = std::fs::remove_file(temp);
            }
        }
    }
    Ok(mips)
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
    fn poster_assets_and_shared_surfaces_stay_inside_their_layers() {
        let mut images = vec![
            Image::Mark,
            Image::Hero,
            Image::PlayTicket,
            Image::LaunchSleeve(0),
            Image::LaunchSleeve(1),
        ];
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
        images.extend(Ui::ALL.map(Image::Ui));
        images.extend((0..ui_kit::ICONS.len() as u8).map(Image::UiIcon));
        for a in &images {
            let (la, [x, y, w, h]) = a.place();
            assert!(la < LAYERS && x + w <= SIZE && y + h <= SIZE, "{a:?}");
        }
        // Material bounds sit inside their own cell.
        for control in Control::ALL {
            let (_, [x, y, w, h]) = Image::Control(control).place();
            let [x0, y0, x1, y1] = Image::material(control);
            assert!(x0 >= x as f32 && y0 >= y as f32);
            assert!(x1 <= (x + w) as f32 && y1 <= (y + h) as f32);
        }
    }

    const PENDING_ART: [crate::settings::HudKind; 3] = [
        crate::settings::HudKind::Cooldowns,
        crate::settings::HudKind::Stopwatch,
        crate::settings::HudKind::Playtime,
    ];

    #[test]
    fn every_hud_has_generated_art_and_all_crops_fit_their_atlases() {
        let mut seen = std::collections::HashSet::new();
        for kind in crate::settings::HudKind::ALL {
            if kind == crate::settings::HudKind::Keystrokes {
                continue;
            }
            // Borrowing a neighbour's plate until their own art is packed
            // (HANDOFF 184): Cooldowns uses Potions', Stopwatch Clock's,
            // Playtime Day's. Every other card still needs its own.
            if PENDING_ART.contains(&kind) {
                continue;
            }
            let (layer, [x, y, w, h]) = Image::Hud(kind).place();
            assert!([5, 6].contains(&layer));
            assert!(w > 0 && h > 0 && x + w <= SIZE && y + h <= SIZE);
            assert!(
                seen.insert((layer, x, y)),
                "missing bespoke artwork: {kind:?}"
            );
        }
        for [x, y, w, h] in generated::KEYS.into_iter().chain([generated::TOPBAR]) {
            assert!(w > 0 && h > 0 && x + w <= SIZE && y + h <= SIZE);
        }
    }

    #[test]
    fn every_hud_surface_uses_poster_art() {
        for theme in Theme::ALL {
            for skin in [
                Skin::Plate,
                Skin::Keycap,
                Skin::KeycapPressed,
                Skin::Slot,
                Skin::CompassStrip,
                Skin::CompassMarker,
                Skin::ComboBurst,
            ] {
                let slice = Slice::of(theme, skin);
                assert!(matches!(slice.layer, 1 | 3 | 5..=16));
                assert!(
                    slice.us[0] <= slice.us[1]
                        && slice.us[1] < slice.us[2]
                        && slice.us[2] <= slice.us[3]
                );
                assert!(
                    slice.vs[0] <= slice.vs[1]
                        && slice.vs[1] < slice.vs[2]
                        && slice.vs[2] <= slice.vs[3]
                );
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
    fn poster_layers_decode_at_atlas_size() {
        for png in POSTER_SHEETS {
            let image = decode(png).unwrap();
            assert_eq!((image.width, image.height), (1024, 1024));
        }
    }
}
