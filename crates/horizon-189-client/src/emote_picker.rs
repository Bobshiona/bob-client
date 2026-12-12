//! Searchable emote library using the locker and record menu artwork.
use std::time::Instant;

use serde::{Deserialize, Serialize};
use winit::keyboard::KeyCode;

use crate::art::{self, Image, Ui};
use crate::cosmetics::{self, Model, Slot};
use crate::locker::Stage;
use crate::radial::{Fit, ON_CREAM, centred, fitted};
use crate::sysfont::Weight;
use crate::ui::{Canvas, Layout};

const CREAM: u32 = 0xFFF4E9D6;
const MUTED: u32 = 0xCFF4E9D6;
const GOLD: u32 = 0xFFE2B23A;
const PANEL: [f32; 4] = [218.0, 124.0, 1484.0, 952.0];
const STAGE: [f32; 4] = [258.0, 286.0, 408.0, 616.0];
const SEARCH: [f32; 4] = [702.0, 286.0, 960.0, 66.0];
const PLAY: [f32; 4] = [258.0, 932.0, 408.0, 76.0];
const CLOSE: [f32; 4] = [1584.0, 163.0, 78.0, 62.0];
const ROWS: usize = 8;

#[derive(Default, Deserialize, Serialize)]
struct Preferences {
    favorites: Vec<String>,
    recent: Vec<String>,
}

impl Preferences {
    fn path() -> Option<std::path::PathBuf> {
        Some(crate::settings::default_path()?.with_file_name("emote-picker.json"))
    }

    fn load() -> Self {
        let mut prefs: Self = Self::path()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        for ids in [&mut prefs.favorites, &mut prefs.recent] {
            ids.retain(|id| cosmetics::by_id(id).is_some_and(|model| model.slot == Slot::Emote));
        }
        prefs.recent.truncate(12);
        prefs
    }

    fn save(&self) -> std::io::Result<()> {
        if let Some(path) = Self::path() {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let temp = path.with_extension(format!("{}.tmp", std::process::id()));
            std::fs::write(&temp, serde_json::to_vec(self)?)?;
            std::fs::rename(temp, path)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Category {
    #[default]
    All,
    Dance,
    Gesture,
    Favorites,
}

const TABS: [(Category, &str); 4] = [
    (Category::All, "ALL"),
    (Category::Dance, "DANCES"),
    (Category::Gesture, "GESTURES"),
    (Category::Favorites, "FAVORITES"),
];

pub enum Action {
    None,
    Close,
    Play(&'static str),
}

pub struct Picker {
    pub open: bool,
    dirty: bool,
    category: Category,
    prefs: Preferences,
    query: String,
    results: Vec<&'static Model>,
    offset: usize,
    selected: usize,
    preview_at: Instant,
}

impl Picker {
    pub fn new() -> Box<Self> {
        Box::new(Self::with_preferences(Preferences::load()))
    }

    fn with_preferences(prefs: Preferences) -> Self {
        Self {
            open: false,
            dirty: false,
            category: Category::All,
            prefs,
            query: String::new(),
            results: Vec::new(),
            offset: 0,
            selected: 0,
            preview_at: Instant::now(),
        }
    }

    pub fn show(&mut self, query: &str) {
        self.open = true;
        self.category = Category::All;
        self.query = query.chars().take(48).collect();
        self.refresh(true);
    }

    fn refresh(&mut self, reset: bool) {
        let selected = self.results.get(self.selected).copied();
        let query = self.query.to_lowercase();
        self.results.clear();
        self.results
            .extend(cosmetics::in_slot(Slot::Emote).filter(|model| {
                let dance = model
                    .clips
                    .get("emote")
                    .is_some_and(|clip| clip.bpm.is_some());
                let category = match self.category {
                    Category::All => true,
                    Category::Dance => dance,
                    Category::Gesture => !dance,
                    Category::Favorites => self.prefs.favorites.contains(&model.id),
                };
                category
                    && query.split_whitespace().all(|word| {
                        model.name.to_lowercase().contains(word)
                            || model.id.trim_start_matches("emote_").contains(word)
                    })
            }));
        self.results.sort_by_key(|model| {
            if self.prefs.favorites.contains(&model.id) {
                (0, 0)
            } else if let Some(index) = self.prefs.recent.iter().position(|id| *id == model.id) {
                (1, index)
            } else {
                (2, 0)
            }
        });
        let next = if reset {
            self.offset = 0;
            0
        } else {
            selected
                .and_then(|previous| {
                    self.results
                        .iter()
                        .position(|model| model.id == previous.id)
                })
                .unwrap_or(self.selected)
        };
        self.select(next);
        if reset {
            self.preview_at = Instant::now();
        }
    }

    fn select(&mut self, index: usize) {
        let index = index.min(self.results.len().saturating_sub(1));
        if self.selected != index {
            self.preview_at = Instant::now();
        }
        self.selected = index;
        self.offset = self
            .offset
            .min(self.results.len().div_ceil(2).saturating_sub(ROWS / 2) * 2);
        if index < self.offset {
            self.offset = index / 2 * 2;
        } else if index >= self.offset + ROWS {
            self.offset = (index + 2 - ROWS) / 2 * 2;
        }
    }

    pub fn quick_pick(&self) -> Option<&'static str> {
        self.prefs
            .favorites
            .first()
            .or_else(|| self.prefs.recent.first())
            .and_then(|id| cosmetics::by_id(id))
            .map(|model| model.id.as_str())
    }

    pub fn record(&mut self, id: &str) {
        self.prefs.recent.retain(|old| old != id);
        self.prefs.recent.insert(0, id.to_owned());
        self.prefs.recent.truncate(12);
        self.dirty = true;
        self.flush();
    }

    pub fn flush(&mut self) {
        if !self.dirty || crate::fight_mode::blocked() {
            return;
        }
        self.dirty = false;
        if let Err(error) = self.prefs.save() {
            eprintln!("EMOTE_PREFS_SAVE_FAILED {error}");
        }
    }

    pub fn key(&mut self, key: KeyCode, text: Option<&str>) -> Action {
        match key {
            KeyCode::Escape => return Action::Close,
            KeyCode::Enter | KeyCode::NumpadEnter => return self.play(),
            KeyCode::ArrowLeft => self.select(self.selected.saturating_sub(1)),
            KeyCode::ArrowRight => self.select(self.selected + 1),
            KeyCode::ArrowUp => self.select(self.selected.saturating_sub(2)),
            KeyCode::ArrowDown => self.select(self.selected + 2),
            KeyCode::PageUp => self.scroll(4),
            KeyCode::PageDown => self.scroll(-4),
            KeyCode::Backspace => {
                self.query.pop();
                self.refresh(true);
            }
            _ => {
                if let Some(text) = text {
                    let left = 48usize.saturating_sub(self.query.chars().count());
                    self.query
                        .extend(text.chars().filter(|ch| !ch.is_control()).take(left));
                    self.refresh(true);
                }
            }
        }
        Action::None
    }

    pub fn scroll(&mut self, notches: i32) {
        let row = self.offset / 2;
        let last = self.results.len().div_ceil(2).saturating_sub(ROWS / 2);
        self.offset = row
            .saturating_add_signed(-(notches.clamp(-12, 12) as isize))
            .min(last)
            * 2;
        self.select(self.selected.clamp(self.offset, self.offset + ROWS - 1));
    }

    fn play(&self) -> Action {
        self.results
            .get(self.selected)
            .map_or(Action::None, |model| Action::Play(&model.id))
    }

    pub fn click(&mut self, layout: Layout, mouse: (f32, f32)) -> Action {
        let at = Fit::new(layout.width, layout.height).back(mouse);
        if within(CLOSE, at) || !within(PANEL, at) {
            return Action::Close;
        }
        if within(PLAY, at) {
            return self.play();
        }
        for (i, (tab, _)) in TABS.into_iter().enumerate() {
            if within(tab_rect(i), at) {
                self.category = tab;
                self.refresh(true);
                return Action::None;
            }
        }
        for i in 0..ROWS {
            let [x, y, w, h] = row_rect(i);
            if within([x, y, w, h], at)
                && let Some(model) = self.results.get(self.offset + i).copied()
            {
                if at[0] >= x + w - 100.0 {
                    if self.prefs.favorites.contains(&model.id) {
                        self.prefs.favorites.retain(|id| id != &model.id);
                    } else {
                        self.prefs.favorites.push(model.id.clone());
                    }
                    self.dirty = true;
                    self.flush();
                    self.refresh(false);
                } else {
                    self.select(self.offset + i);
                }
                return Action::None;
            }
        }
        Action::None
    }

    pub fn stage(&self, layout: Layout) -> Stage {
        let fit = Fit::new(layout.width, layout.height);
        let [x, y] = fit.p(462.0, 804.0);
        Stage {
            feet: (x, y),
            block: 155.0 * fit.u,
            spin: 12.0,
            window: fit.r(STAGE[0], 335.0, STAGE[2], 500.0),
        }
    }

    pub fn preview(&self, reduced_motion: bool) -> Option<(&'static Model, f32)> {
        let model = *self.results.get(self.selected)?;
        let clip = model.clips.get("emote")?;
        let elapsed = if reduced_motion {
            0.4
        } else {
            self.preview_at.elapsed().as_secs_f32()
        };
        let at = if clip.looping || clip.loop_from.is_some() {
            elapsed
        } else {
            elapsed % (clip.length + 0.55).max(0.55)
        };
        Some((model, at))
    }

    pub fn draw(&self, canvas: &mut Canvas<'_>, mouse: (f32, f32), quick_key: &str) {
        let fit = Fit::new(canvas.layout.width, canvas.layout.height);
        let at = fit.back(mouse);
        canvas.rect(
            0.0,
            0.0,
            canvas.layout.width,
            canvas.layout.height,
            0xA810_0F14,
        );
        let [x, y, w, h] = PANEL;
        canvas.art_slice(art::ui_panel_slice(), fit.r(x, y, w, h), fit.u, 1.0);
        label(
            canvas,
            fit,
            "BOB CLIENT  /  COSMETICS",
            [258.0, 164.0],
            20.0,
            Weight::Mono,
            MUTED,
        );
        label(
            canvas,
            fit,
            "EMOTE LIBRARY",
            [258.0, 195.0],
            72.0,
            Weight::Display,
            CREAM,
        );
        button(canvas, fit, CLOSE, "×", within(CLOSE, at));
        print(canvas, fit, STAGE, Ui::Stage);
        centred(
            canvas,
            fit,
            "LOCAL PREVIEW",
            [462.0, 313.0],
            19.0,
            Weight::Mono,
            CREAM,
        );
        if let Some(model) = self.results.get(self.selected) {
            let size = fitted(canvas, fit, &model.name, 32.0, 350.0, Weight::Label);
            centred(
                canvas,
                fit,
                &model.name,
                [462.0, 864.0],
                size,
                Weight::Label,
                CREAM,
            );
            button(canvas, fit, PLAY, "PLAY  /  ENTER", within(PLAY, at));
        }
        print(canvas, fit, SEARCH, Ui::Card);
        let hint = if self.query.is_empty() {
            "Type to search".to_owned()
        } else {
            format!("{}  |", self.query)
        };
        let size = fitted(canvas, fit, &hint, 29.0, 900.0, Weight::Mono);
        label(
            canvas,
            fit,
            &hint,
            [730.0, 304.0],
            size,
            Weight::Mono,
            CREAM,
        );
        for (i, (tab, title)) in TABS.into_iter().enumerate() {
            button(canvas, fit, tab_rect(i), title, tab == self.category);
        }
        if self.results.is_empty() {
            let message = if self.query.is_empty() && self.category == Category::Favorites {
                "Pin an emote to show it here."
            } else {
                "No matching emotes."
            };
            centred(
                canvas,
                fit,
                message,
                [1182.0, 655.0],
                29.0,
                Weight::Label,
                CREAM,
            );
        }
        for (i, model) in self.results.iter().skip(self.offset).take(ROWS).enumerate() {
            let [x, y, w, h] = row_rect(i);
            let lit = self.offset + i == self.selected;
            let hover = within([x, y, w, h], at);
            let part = if lit || hover { Ui::CardLit } else { Ui::Card };
            print(canvas, fit, [x, y, w, h], part);
            let ink = if lit || hover { ON_CREAM } else { CREAM };
            if let Some(icon) = art::ui_icon(&model.id) {
                canvas.art_tinted(icon, fit.r(x + 17.0, y + 18.0, 64.0, 64.0), ink);
            }
            let size = fitted(canvas, fit, &model.name, 30.0, w - 212.0, Weight::Label);
            label(
                canvas,
                fit,
                &model.name,
                [x + 96.0, y + 36.0],
                size,
                Weight::Label,
                ink,
            );
            let favorite = self.prefs.favorites.contains(&model.id);
            centred(
                canvas,
                fit,
                if favorite { "PINNED" } else { "PIN" },
                [x + w - 54.0, y + 51.0],
                19.0,
                Weight::Mono,
                if favorite && !lit && !hover {
                    GOLD
                } else {
                    ink
                },
            );
        }
        let first = if self.results.is_empty() {
            0
        } else {
            self.offset + 1
        };
        let end = (self.offset + ROWS).min(self.results.len());
        let footer = format!(
            "{first}–{end} / {}    SCROLL TO BROWSE    {quick_key}  QUICK PLAY",
            self.results.len()
        );
        label(
            canvas,
            fit,
            &footer,
            [702.0, 969.0],
            20.0,
            Weight::Mono,
            MUTED,
        );
    }
}

fn within([x, y, w, h]: [f32; 4], [px, py]: [f32; 2]) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

fn row_rect(i: usize) -> [f32; 4] {
    [
        702.0 + (i % 2) as f32 * 486.0,
        466.0 + (i / 2) as f32 * 114.0,
        474.0,
        102.0,
    ]
}

fn tab_rect(i: usize) -> [f32; 4] {
    [702.0 + i as f32 * 243.0, 373.0, 231.0, 68.0]
}

fn print(canvas: &mut Canvas<'_>, fit: Fit, [x, y, w, h]: [f32; 4], part: Ui) {
    let rect = fit.r(x, y, w, h);
    if part == Ui::Stage {
        canvas.art(Image::Ui(part), rect, 1.0);
    } else {
        canvas.art_slice(art::ui_control_slice(part), rect, fit.u, 1.0);
    }
}

fn button(canvas: &mut Canvas<'_>, fit: Fit, [x, y, w, h]: [f32; 4], text: &str, lit: bool) {
    print(
        canvas,
        fit,
        [x, y, w, h],
        if lit { Ui::TabLit } else { Ui::Tab },
    );
    centred(
        canvas,
        fit,
        text,
        [x + w / 2.0, y + h / 2.0],
        24.0,
        Weight::Mono,
        if lit { ON_CREAM } else { CREAM },
    );
}

fn label(
    canvas: &mut Canvas<'_>,
    fit: Fit,
    text: &str,
    [x, y]: [f32; 2],
    size: f32,
    weight: Weight,
    color: u32,
) {
    let [x, y] = fit.p(x, y);
    canvas.system_text(text, x, y, size * fit.u, weight, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_prioritizes_favorites_and_recent_then_filters_by_search_and_category() {
        let mut picker = Picker::with_preferences(Preferences {
            favorites: vec!["emote_wave".to_owned()],
            recent: vec!["emote_floss".to_owned(), "emote_wave".to_owned()],
        });
        picker.show("");
        assert_eq!(picker.results[0].id, "emote_wave");
        assert_eq!(picker.results[1].id, "emote_floss");
        assert_eq!(picker.quick_pick(), Some("emote_wave"));
        assert!(picker.results.len() > 70);
        picker.scroll(-12);
        assert!(picker.offset > 0);
        picker.show("FLOss");
        assert_eq!(picker.offset, 0);
        assert_eq!(picker.results.len(), 1);
        assert!(matches!(
            picker.key(KeyCode::Enter, None),
            Action::Play("emote_floss")
        ));
        picker.category = Category::Favorites;
        picker.refresh(true);
        assert!(picker.results.is_empty());
    }
}
