//! The cosmetics locker: the supplied screen-print panel (`art/ui/locker/`)
//! with the player on a cobalt stage, the slot tabs and a grid of cards for
//! the open slot. Clicking a card wears it, the stage turns with a drag, and
//! the emote cards play on the stage. Opened from the Cosmetics poster.
use crate::art::{Image, Ui};
use crate::cosmetics::{self, Slot};
use crate::radial::{Fit, ON_CREAM, argb, centred, fitted};
use crate::settings::Settings;
use crate::sysfont::Weight;
use crate::ui::{Canvas, Layout};

const CREAM: u32 = 0xF4E9D6;
const CHARCOAL: u32 = 0x14131A;
/// Cards on a page: four across, three down.
const CARDS: usize = 12;
/// Where the player stands on the stage, and mockup pixels to a block.
const FEET: [f32; 2] = [508.0, 928.0];
const BLOCK: f32 = 175.0;

/// The tabs: label, icon, and the `cosmetics::OPTIONS` card each sets
/// (`None` for emotes, which play rather than wear).
const TABS: [(&str, &str, Option<usize>); 7] = [
    ("HATS", "slot_hat", Some(0)),
    ("BACK", "slot_back", Some(1)),
    ("CAPES", "slot_cape", Some(2)),
    ("PETS", "slot_pet", Some(3)),
    ("EMOTES", "slot_emote", None),
    ("FRAME", "slot_frame", Some(4)),
    ("HOLO", "slot_hologram", Some(5)),
];
const HIDE_OTHERS: usize = 6;

/// Each nametag frame's ink on its card (`cosmetics::FRAMES` after None).
const FRAME_INK: [u32; 6] = [
    0xFFF4E9D6, 0xFFE2B23A, 0xFFF4E9D6, 0xFF3CF2FF, 0xFFFF7A2F, 0xFFE2B23A,
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Locker {
    pub tab: usize,
    page: usize,
    /// The stage's turn in degrees, and the drag turning it: where the
    /// mouse went down and the turn then.
    pub spin: f32,
    drag: Option<(f32, f32)>,
}

/// The stage's player: feet in GUI pixels, GUI pixels to a block, turn in
/// degrees, and the window (x0, y0, x1, y1) it is cut to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stage {
    pub feet: (f32, f32),
    pub block: f32,
    pub spin: f32,
    pub window: [f32; 4],
}

/// What a click in the locker did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    /// A choice changed (save).
    Changed,
    /// Navigation only.
    Moved,
    /// Clicked outside: back to the posters.
    Closed,
    Nothing,
}

/// A card: what it shows and what clicking it does.
struct Card {
    label: String,
    icon: Option<Image>,
    /// Ink a cream pictogram prints in (`None`: the icon's own colours).
    ink: Option<u32>,
    pick: Pick,
}

#[derive(Clone, Copy)]
enum Pick {
    Choice(usize, u8),
    Emote(&'static str),
}

impl Pick {
    fn worn(self, settings: &Settings) -> bool {
        match self {
            Pick::Choice(option, value) => settings.cosmetics.values[option] == value,
            Pick::Emote(id) => cosmetics::playing() == Some(id),
        }
    }
}

fn slot_of(option: usize) -> Option<Slot> {
    [Slot::Hat, Slot::Back, Slot::Cape, Slot::Pet]
        .get(option)
        .copied()
}

/// The open tab's cards, every page.
fn cards(tab: usize) -> Vec<Card> {
    let Some(&(_, slot_icon, option)) = TABS.get(tab) else {
        return Vec::new();
    };
    let Some(option) = option else {
        return cosmetics::in_slot(Slot::Emote)
            .map(|m| Card {
                label: m.name.to_uppercase(),
                icon: crate::art::ui_icon(&m.id),
                ink: Some(0xFFFF_FFFF),
                pick: Pick::Emote(m.id.as_str()),
            })
            .collect();
    };
    let founder = (option == 4)
        .then(crate::cosmetics_sync::founder_number)
        .flatten();
    cosmetics::choices(option)
        .iter()
        .enumerate()
        .filter(|(v, _)| {
            option != 4 || *v != usize::from(cosmetics::FOUNDER_FRAME) || founder.is_some()
        })
        .map(|(v, name)| {
            let (icon, ink) = if v == 0 {
                (None, None)
            } else if let Some(slot) = slot_of(option) {
                let id = cosmetics::in_slot(slot).nth(v - 1).map(|m| m.id.as_str());
                (id.and_then(crate::art::ui_icon), None)
            } else {
                let ink = FRAME_INK.get(v - 1).copied().filter(|_| option == 4);
                (
                    crate::art::ui_icon(slot_icon),
                    Some(ink.unwrap_or(0xFFFF_FFFF)),
                )
            };
            let label = match (option, v) {
                (5, 1) => "NOW PLAYING".to_owned(),
                (4, v) if v == usize::from(cosmetics::FOUNDER_FRAME) => {
                    format!("FOUNDER #{:03}", founder.expect("only shown to owners"))
                }

                _ => name.to_uppercase(),
            };
            Card {
                label,
                icon,
                ink,
                pick: Pick::Choice(option, v as u8),
            }
        })
        .collect()
}

fn tab_rect(i: usize) -> [f32; 4] {
    [772.0 + i as f32 * 128.0, 224.0, 116.0, 104.0]
}

fn card_rect(i: usize) -> [f32; 4] {
    let (col, row) = (i % 4, i / 4);
    [
        772.0 + col as f32 * 184.0,
        356.0 + row as f32 * 222.0,
        160.0,
        200.0,
    ]
}

const VIEWPORT: [f32; 4] = [294.0, 356.0, 428.0, 600.0];
const PANEL: [f32; 4] = [230.0, 140.0, 1460.0, 920.0];
const OTHERS: [f32; 4] = [1517.0, 896.0, 116.0, 104.0];
const PAGER: [f32; 4] = [1508.0, 356.0, 134.0, 200.0];

fn within([x, y, w, h]: [f32; 4], [px, py]: [f32; 2]) -> bool {
    px >= x && px < x + w && py >= y && py < y + h
}

impl Locker {
    pub fn new(tab: usize) -> Self {
        Self {
            tab: tab.min(TABS.len() - 1),
            spin: -22.0,
            ..Self::default()
        }
    }

    fn pages(&self) -> usize {
        cards(self.tab).len().div_ceil(CARDS).max(1)
    }

    /// Where the stage's player stands in GUI pixels, its size (GUI pixels
    /// to a block), its turn, and the stage window it is cut to.
    pub fn stage(&self, layout: Layout) -> Stage {
        let fit = Fit::new(layout.width, layout.height);
        let [x, y] = fit.p(FEET[0], FEET[1]);
        let [vx, vy, vw, vh] = VIEWPORT;
        Stage {
            feet: (x, y),
            block: BLOCK * fit.u,
            spin: self.spin,
            window: fit.r(vx, vy, vw, vh),
        }
    }

    /// The scroll wheel turns the page (up is positive).
    pub fn wheel(&mut self, notches: i32) {
        let pages = self.pages() as i64;
        let next = self.page as i64 - i64::from(notches.signum());
        self.page = next.clamp(0, pages - 1) as usize;
    }

    pub fn click(&mut self, layout: Layout, mouse: (f32, f32), settings: &mut Settings) -> Click {
        let fit = Fit::new(layout.width, layout.height);
        let at = fit.back(mouse);
        if !within(PANEL, at) {
            return Click::Closed;
        }
        if within(VIEWPORT, at) {
            self.drag = Some((mouse.0, self.spin));
            return Click::Moved;
        }
        if let Some(i) = (0..TABS.len()).find(|&i| within(tab_rect(i), at)) {
            if self.tab != i {
                self.tab = i;
                self.page = 0;
            }
            return Click::Moved;
        }
        if within(OTHERS, at) {
            let hide = &mut settings.cosmetics.values[HIDE_OTHERS];
            *hide = u8::from(*hide == 0);
            return Click::Changed;
        }
        if self.pages() > 1 && within(PAGER, at) {
            self.page = (self.page + 1) % self.pages();
            return Click::Moved;
        }
        let all = cards(self.tab);
        let shown = all.iter().skip(self.page * CARDS).take(CARDS);
        for (i, card) in shown.enumerate() {
            if !within(card_rect(i), at) {
                continue;
            }
            return match card.pick {
                Pick::Choice(option, value) => {
                    if settings.cosmetics.values[option] == value {
                        return Click::Nothing;
                    }
                    settings.cosmetics.values[option] = value;
                    Click::Changed
                }
                Pick::Emote(id) => {
                    let playing = cosmetics::playing() == Some(id);
                    cosmetics::play((!playing).then_some(id));
                    Click::Moved
                }
            };
        }
        Click::Nothing
    }

    /// A drag on the stage turns the player.
    pub fn moved(&mut self, layout: Layout, mouse: (f32, f32)) {
        if let Some((from, spin)) = self.drag {
            let fit = Fit::new(layout.width, layout.height);
            let across = VIEWPORT[2] * fit.u;
            self.spin = spin + (mouse.0 - from) / across.max(1.0) * 360.0;
        }
    }

    pub fn release(&mut self) {
        self.drag = None;
    }

    pub fn draw(&self, canvas: &mut Canvas<'_>, settings: &Settings, mouse: (f32, f32)) {
        let (w, h) = (canvas.layout.width, canvas.layout.height);
        let fit = Fit::new(w, h);
        let at = fit.back(mouse);
        canvas.rect(0.0, 0.0, w, h, 0xB010_0F14);
        let [x, y, pw, ph] = PANEL;
        canvas.art_slice(
            crate::art::ui_panel_slice(),
            fit.r(x, y, pw, ph),
            fit.u,
            1.0,
        );
        // The header.
        let mono = |size: f32| size * fit.u;
        let [lx, ly] = fit.p(278.0, 178.0);
        canvas.system_text(
            "BOB CLIENT",
            lx,
            ly,
            mono(22.0),
            Weight::Mono,
            argb(0.8, CREAM),
        );
        let [r0, r1] = [fit.p(450.0, 190.0), fit.p(1642.0, 193.0)];
        canvas.rect(r0[0], r0[1], r1[0], r1[1], argb(0.9, CREAM));
        let [tx, ty] = fit.p(278.0, 218.0);
        canvas.system_text(
            "COSMETICS",
            tx,
            ty,
            mono(108.0),
            Weight::Display,
            argb(1.0, CREAM),
        );
        if let Some(number) = crate::cosmetics_sync::founder_number() {
            centred(
                canvas,
                fit,
                &format!("FOUNDER #{number:03}"),
                [1516.0, 167.0],
                18.0,
                Weight::Mono,
                argb(1.0, 0xE2B23A),
            );
        }
        // The stage; the player is drawn over it.
        canvas.art(Image::Ui(Ui::Stage), fit.r(278.0, 336.0, 460.0, 680.0), 1.0);
        centred(
            canvas,
            fit,
            "DRAG TO ROTATE",
            [508.0, 968.0],
            17.0,
            Weight::Mono,
            argb(0.85, CREAM),
        );
        // The tabs.
        for (i, (label, icon, _)) in TABS.iter().enumerate() {
            let [x, y, tw, th] = tab_rect(i);
            let lit = i == self.tab;
            let part = if lit { Ui::TabLit } else { Ui::Tab };
            canvas.art(Image::Ui(part), fit.r(x, y, tw, th), 1.0);
            if let Some(image) = crate::art::ui_icon(icon) {
                let rect = fit.r(x + 32.0, y + 14.0, 52.0, 52.0);
                if lit {
                    canvas.art_tinted(image, rect, ON_CREAM);
                } else {
                    canvas.art(image, rect, 1.0);
                }
            }
            let ink = if lit {
                argb(1.0, CHARCOAL)
            } else {
                argb(0.9, CREAM)
            };
            centred(
                canvas,
                fit,
                label,
                [x + 58.0, y + 81.0],
                14.0,
                Weight::Mono,
                ink,
            );
        }
        // The cards.
        let all = cards(self.tab);
        for (i, card) in all.iter().skip(self.page * CARDS).take(CARDS).enumerate() {
            let [x, y, cw, ch] = card_rect(i);
            let worn = card.pick.worn(settings);
            let hover = within([x, y, cw, ch], at);
            let part = match (worn, hover) {
                (true, _) => Ui::CardEquipped,
                (false, true) => Ui::CardLit,
                _ => Ui::Card,
            };
            canvas.art(Image::Ui(part), fit.r(x, y, cw, ch), 1.0);
            let paper = worn || hover;
            let rect = fit.r(x + 24.0, y + 26.0, 112.0, 112.0);
            match (card.icon, card.ink) {
                (Some(icon), Some(ink)) => {
                    let ink = if paper && ink == 0xFFFF_FFFF {
                        ON_CREAM
                    } else {
                        ink
                    };
                    canvas.art_tinted(icon, rect, ink);
                }
                (Some(icon), None) => canvas.art(icon, rect, 1.0),
                (None, _) => {
                    let ink = if paper {
                        argb(0.55, CHARCOAL)
                    } else {
                        argb(0.5, CREAM)
                    };
                    centred(
                        canvas,
                        fit,
                        "\u{d7}",
                        [x + 80.0, y + 82.0],
                        96.0,
                        Weight::Mono,
                        ink,
                    );
                }
            }
            let ink = if paper {
                argb(1.0, CHARCOAL)
            } else {
                argb(0.9, CREAM)
            };
            let size = fitted(canvas, fit, &card.label, 14.0, 140.0, Weight::Mono);
            centred(
                canvas,
                fit,
                &card.label,
                [x + 80.0, y + 169.0],
                size,
                Weight::Mono,
                ink,
            );
        }
        // The page, when the slot has more than one.
        let pages = all.len().div_ceil(CARDS).max(1);
        if pages > 1 {
            let [px, py, pw, _] = PAGER;
            let mid = px + pw / 2.0;
            centred(
                canvas,
                fit,
                "PAGE",
                [mid, py + 14.0],
                14.0,
                Weight::Mono,
                argb(0.6, CREAM),
            );
            let page = format!("{}/{}", self.page + 1, pages);
            centred(
                canvas,
                fit,
                &page,
                [mid, py + 58.0],
                56.0,
                Weight::Display,
                argb(1.0, CREAM),
            );
            centred(
                canvas,
                fit,
                "SCROLL",
                [mid, py + 102.0],
                14.0,
                Weight::Mono,
                argb(0.6, CREAM),
            );
        }
        // Other Bob players' cosmetics, shown or hidden.
        let hidden = settings.cosmetics.hide_others();
        let [ox, oy, ow, oh] = OTHERS;
        let part = if hidden { Ui::TabLit } else { Ui::Tab };
        canvas.art(Image::Ui(part), fit.r(ox, oy, ow, oh), 1.0);
        let ink = if hidden {
            argb(1.0, CHARCOAL)
        } else {
            argb(0.9, CREAM)
        };
        let state = if hidden { "HIDDEN" } else { "SHOWN" };
        centred(
            canvas,
            fit,
            state,
            [ox + 58.0, oy + 42.0],
            28.0,
            Weight::Label,
            ink,
        );
        centred(
            canvas,
            fit,
            "OTHERS",
            [ox + 58.0, oy + 81.0],
            14.0,
            Weight::Mono,
            ink,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tab_has_cards_with_icons_but_none() {
        for tab in 0..TABS.len() {
            let all = cards(tab);
            assert!(!all.is_empty(), "tab {tab}");
            for (i, card) in all.iter().enumerate() {
                let none = TABS[tab].2.is_some() && i == 0;
                assert_eq!(card.icon.is_none(), none, "tab {tab} card {i}");
            }
        }
        // Hats fill one page with None; the emotes need two.
        assert_eq!(cards(0).len(), CARDS);
        assert!(cards(4).len() > CARDS);
    }

    #[test]
    fn the_grid_and_tabs_stay_inside_the_panel() {
        let [x, y, w, h] = PANEL;
        let inside = |[rx, ry, rw, rh]: [f32; 4]| {
            rx >= x + 24.0 && ry >= y + 24.0 && rx + rw <= x + w - 24.0 && ry + rh <= y + h - 24.0
        };
        assert!((0..TABS.len()).all(|i| inside(tab_rect(i))));
        assert!((0..CARDS).all(|i| inside(card_rect(i))));
        assert!(inside(OTHERS) && inside(PAGER) && inside(VIEWPORT));
        // The pager and the toggle sit right of the grid.
        assert!(card_rect(3)[0] + card_rect(3)[2] < PAGER[0]);
    }

    #[test]
    fn clicks_wear_turn_tabs_and_close() {
        let layout = Layout::new((1920, 1200), 1.0, 2);
        let fit = Fit::new(layout.width, layout.height);
        let gui = |[x, y]: [f32; 2]| {
            let [gx, gy] = fit.p(x, y);
            (gx, gy)
        };
        let mut settings = Settings::default();
        let mut locker = Locker::new(0);
        // The third hat card (Halo) wears it.
        let [cx, cy, ..] = card_rect(2);
        assert_eq!(
            locker.click(layout, gui([cx + 80.0, cy + 100.0]), &mut settings),
            Click::Changed
        );
        assert_eq!(settings.cosmetics.values[0], 2);
        // The capes tab.
        let [tx, ty, ..] = tab_rect(2);
        locker.click(layout, gui([tx + 50.0, ty + 50.0]), &mut settings);
        assert_eq!(locker.tab, 2);
        // A drag on the stage turns the player.
        let spin = locker.spin;
        let start = gui([500.0, 600.0]);
        assert_eq!(locker.click(layout, start, &mut settings), Click::Moved);
        locker.moved(layout, (start.0 + 107.0 * fit.u, start.1));
        locker.release();
        assert!((locker.spin - spin - 90.0).abs() < 0.5, "{}", locker.spin);
        // Hide others.
        let [ox, oy, ..] = OTHERS;
        locker.click(layout, gui([ox + 50.0, oy + 50.0]), &mut settings);
        assert!(settings.cosmetics.hide_others());
        // Outside the panel goes back.
        assert_eq!(
            locker.click(layout, gui([100.0, 100.0]), &mut settings),
            Click::Closed
        );
    }
}
