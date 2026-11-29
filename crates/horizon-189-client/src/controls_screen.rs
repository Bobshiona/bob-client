//! `GuiControls` with its `GuiKeyBindingList`: Invert Mouse and
//! Sensitivity on top, the bindings by category in a scrolling list (each
//! with its key button and Reset), Reset Keys and Done below. Clicking a key
//! button waits for the next key ("> W <"); Escape cancels.
use crate::{
    bindings::{self, Bind},
    hud::button_widget,
    settings::Settings,
    ui::{Canvas, Layout, WIDGETS},
};
use winit::keyboard::KeyCode;

const TOP: f32 = 63.0;
const SLOT: f32 = 20.0;
/// `GuiKeyBindingList.getListWidth`: 220 + 32.
const LIST_W: f32 = 252.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    Category(&'static str),
    Key(Bind),
}

fn rows() -> Vec<Row> {
    let mut rows = Vec::new();
    let mut last = "";
    for &bind in bindings::listed() {
        if bind.category() != last {
            last = bind.category();
            rows.push(Row::Category(last));
        }
        rows.push(Row::Key(bind));
    }
    rows
}

#[derive(Clone, Debug, Default)]
pub struct Screen {
    /// The binding waiting for a key.
    pub editing: Option<Bind>,
    /// Pixels scrolled.
    scroll: f32,
    /// Dragging the sensitivity slider.
    pub dragging: bool,
}

/// What a press did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Nothing,
    /// A setting changed: save.
    Changed,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    Invert,
    Sensitivity,
    Change(Bind),
    Reset(Bind),
    ResetAll,
    Done,
}

fn within([x, y, w, h]: [f32; 4], (mx, my): (f32, f32)) -> bool {
    mx >= x && mx < x + w && my >= y && my < y + h
}

impl Screen {
    fn bottom(layout: Layout) -> f32 {
        layout.height.floor() - 32.0
    }

    /// Top buttons: Invert Mouse, Sensitivity.
    fn options(layout: Layout) -> [[f32; 4]; 2] {
        let w = layout.width.floor();
        let x = (w / 2.0 - 155.0).floor();
        [[x, 18.0, 150.0, 20.0], [x + 160.0, 18.0, 150.0, 20.0]]
    }

    /// Reset Keys and Done.
    fn buttons(layout: Layout) -> [[f32; 4]; 2] {
        let (w, h) = (layout.width.floor(), layout.height.floor());
        let x = (w / 2.0 - 155.0).floor();
        [
            [x, h - 29.0, 150.0, 20.0],
            [x + 160.0, h - 29.0, 150.0, 20.0],
        ]
    }

    /// The list's left edge for entries (`GuiSlot` passes it plus 2).
    fn left(layout: Layout) -> f32 {
        (layout.width.floor() / 2.0 - LIST_W / 2.0).floor() + 2.0
    }

    fn content(&self) -> f32 {
        rows().len() as f32 * SLOT + 4.0
    }

    fn max_scroll(&self, layout: Layout) -> f32 {
        (self.content() - (Self::bottom(layout) - TOP - 4.0)).max(0.0)
    }

    /// Each row's top, as drawn now.
    fn row_top(&self, index: usize) -> f32 {
        TOP + 4.0 + index as f32 * SLOT - self.scroll
    }

    fn hit(&self, layout: Layout, mouse: (f32, f32)) -> Option<Hit> {
        let [invert, sensitivity] = Self::options(layout);
        if within(invert, mouse) {
            return Some(Hit::Invert);
        }
        if within(sensitivity, mouse) {
            return Some(Hit::Sensitivity);
        }
        let [reset_all, done] = Self::buttons(layout);
        if within(reset_all, mouse) {
            return Some(Hit::ResetAll);
        }
        if within(done, mouse) {
            return Some(Hit::Done);
        }
        if mouse.1 < TOP || mouse.1 >= Self::bottom(layout) {
            return None;
        }
        let x = Self::left(layout);
        for (index, row) in rows().into_iter().enumerate() {
            let Row::Key(bind) = row else { continue };
            let y = self.row_top(index);
            if within([x + 105.0, y, 75.0, 20.0], mouse) {
                return Some(Hit::Change(bind));
            }
            if within([x + 190.0, y, 50.0, 20.0], mouse) {
                return Some(Hit::Reset(bind));
            }
        }
        None
    }

    pub fn press(&mut self, layout: Layout, mouse: (f32, f32), settings: &mut Settings) -> Action {
        // A click while waiting for a key cancels the wait (vanilla binds
        // the mouse button; this client keeps mouse buttons fixed).
        if self.editing.take().is_some() {
            return Action::Nothing;
        }
        match self.hit(layout, mouse) {
            Some(Hit::Invert) => {
                settings.toggles.invert_mouse = !settings.toggles.invert_mouse;
                Action::Changed
            }
            Some(Hit::Sensitivity) => {
                self.dragging = true;
                self.drag(layout, mouse, settings)
            }
            Some(Hit::Change(bind)) => {
                self.editing = Some(bind);
                Action::Nothing
            }
            Some(Hit::Reset(bind)) => {
                settings.bindings.set(bind, bind.default_key());
                Action::Changed
            }
            Some(Hit::ResetAll) => {
                settings.bindings = bindings::Bindings::default();
                Action::Changed
            }
            Some(Hit::Done) => Action::Done,
            None => Action::Nothing,
        }
    }

    /// Dragging the sensitivity slider.
    pub fn drag(&mut self, layout: Layout, mouse: (f32, f32), settings: &mut Settings) -> Action {
        if !self.dragging {
            return Action::Nothing;
        }
        let [_, rect] = Self::options(layout);
        let t = ((mouse.0 - (rect[0] + 4.0)) / (rect[2] - 8.0)).clamp(0.0, 1.0);
        let before = settings.video.sensitivity;
        settings.video.sensitivity = (t * 200.0).round() / 200.0;
        if settings.video.sensitivity == before {
            Action::Nothing
        } else {
            Action::Changed
        }
    }

    /// A key while the screen is up: binds it when waiting. True when used.
    pub fn key(&mut self, key: KeyCode, settings: &mut Settings) -> bool {
        let Some(bind) = self.editing.take() else {
            return false;
        };
        if key != KeyCode::Escape && bindings::name(key).is_some() {
            settings.bindings.set(bind, key);
        }
        true
    }

    pub fn scroll(&mut self, layout: Layout, notches: i32) {
        self.scroll = (self.scroll - notches as f32 * SLOT).clamp(0.0, self.max_scroll(layout));
    }

    pub fn draw(&self, canvas: &mut Canvas<'_>, settings: &Settings, mouse: (f32, f32)) {
        let layout = canvas.layout;
        let (w, h) = (layout.width, layout.height);
        let bottom = Self::bottom(layout);
        canvas.dirt(0.0, 0.0, w, h, 64.0 / 255.0);
        canvas.dirt(0.0, TOP, w, bottom, 32.0 / 255.0);
        canvas.gradient(0.0, TOP, w, TOP + 4.0, 0xFF00_0000, 0x0000_0000);
        canvas.gradient(0.0, bottom - 4.0, w, bottom, 0x0000_0000, 0xFF00_0000);
        let res = canvas.res;
        let translate = |key: &str| res.translate(key).to_owned();
        let hover = self.hit(layout, mouse);
        let x = Self::left(layout);
        let label_width = bindings::listed()
            .iter()
            .map(|bind| res.width(&translate(&bind.description())))
            .max()
            .unwrap_or(0) as f32;
        for (index, row) in rows().into_iter().enumerate() {
            let y = self.row_top(index);
            if y + SLOT <= TOP || y >= bottom {
                continue;
            }
            match row {
                Row::Category(name) => {
                    let text = translate(name);
                    let centre = (w / 2.0).floor();
                    canvas.centered(&text, centre, y + SLOT - 9.0 - 1.0, 0xFFFF_FFFF, false);
                }
                Row::Key(bind) => {
                    let text = translate(&bind.description());
                    canvas.text(&text, x + 90.0 - label_width, y + 6.0, 0xFFFF_FFFF, false);
                    let key = bindings::name(settings.bindings.key(bind)).unwrap_or("NONE");
                    let label = if self.editing == Some(bind) {
                        format!("§f> §e{key}§f <")
                    } else if settings.bindings.conflicts(bind) {
                        format!("§c{key}")
                    } else {
                        key.to_owned()
                    };
                    let change = [x + 105.0, y, 75.0, 20.0];
                    button_widget(
                        canvas,
                        &label,
                        change,
                        true,
                        hover == Some(Hit::Change(bind)),
                    );
                    let reset = [x + 190.0, y, 50.0, 20.0];
                    let changed = settings.bindings.key(bind) != bind.default_key();
                    button_widget(
                        canvas,
                        &translate("controls.reset"),
                        reset,
                        changed,
                        changed && hover == Some(Hit::Reset(bind)),
                    );
                }
            }
        }
        // The overlays above and below the list, then the screen's own parts.
        canvas.dirt(0.0, 0.0, w, TOP, 64.0 / 255.0);
        canvas.dirt(0.0, bottom, w, h, 64.0 / 255.0);
        canvas.gradient(0.0, TOP, w, TOP + 4.0, 0xFF00_0000, 0x0000_0000);
        canvas.gradient(0.0, bottom - 4.0, w, bottom, 0x0000_0000, 0xFF00_0000);
        canvas.centered(
            &translate("controls.title"),
            (w / 2.0).floor(),
            8.0,
            0xFFFF_FFFF,
            true,
        );
        let on_off = |on: bool| translate(if on { "options.on" } else { "options.off" });
        let [invert, sensitivity] = Self::options(layout);
        let invert_label = format!(
            "{}: {}",
            translate("options.invertMouse"),
            on_off(settings.toggles.invert_mouse)
        );
        button_widget(
            canvas,
            &invert_label,
            invert,
            true,
            hover == Some(Hit::Invert),
        );
        // GuiOptionSlider.
        let [sx, sy, sw, sh] = sensitivity;
        let half = (sw / 2.0).floor();
        let white = [1.0; 4];
        canvas.sprite(WIDGETS, sx, sy, 0.0, 46.0, half, sh, white);
        canvas.sprite(WIDGETS, sx + half, sy, 200.0 - half, 46.0, half, sh, white);
        let value = settings.video.sensitivity.clamp(0.0, 1.0);
        let knob = sx + (value * (sw - 8.0)).floor();
        canvas.sprite(WIDGETS, knob, sy, 0.0, 66.0, 4.0, 20.0, white);
        canvas.sprite(WIDGETS, knob + 4.0, sy, 196.0, 66.0, 4.0, 20.0, white);
        let amount = match value {
            v if v <= 0.0 => translate("options.sensitivity.min"),
            v if v >= 1.0 => translate("options.sensitivity.max"),
            v => format!("{}%", (v * 200.0).round() as i32),
        };
        let colour = if hover == Some(Hit::Sensitivity) {
            0xFFFF_FFA0
        } else {
            0xFFE0_E0E0
        };
        let text = format!("{}: {amount}", translate("options.sensitivity"));
        canvas.centered(&text, sx + half, sy + 6.0, colour, true);
        let [reset_all, done] = Self::buttons(layout);
        let custom = !settings.bindings.is_default();
        button_widget(
            canvas,
            &translate("controls.resetAll"),
            reset_all,
            custom,
            custom && hover == Some(Hit::ResetAll),
        );
        button_widget(
            canvas,
            &translate("gui.done"),
            done,
            true,
            hover == Some(Hit::Done),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebinding_resetting_and_scrolling() {
        let layout = Layout::new((854, 480), 1.0, 2);
        let mut settings = Settings::default();
        let mut screen = Screen::default();
        // Row 0 is Movement, row 1 Walk Forwards.
        let x = Screen::left(layout);
        let forward = (x + 110.0, screen.row_top(1) + 5.0);
        assert_eq!(
            screen.press(layout, forward, &mut settings),
            Action::Nothing
        );
        assert_eq!(screen.editing, Some(Bind::Forward));
        assert!(screen.key(KeyCode::ArrowUp, &mut settings));
        assert_eq!(settings.bindings.key(Bind::Forward), KeyCode::ArrowUp);
        assert!(!screen.key(KeyCode::KeyW, &mut settings), "not waiting now");
        // Escape cancels a wait.
        screen.press(layout, forward, &mut settings);
        assert!(screen.key(KeyCode::Escape, &mut settings));
        assert_eq!(settings.bindings.key(Bind::Forward), KeyCode::ArrowUp);
        let reset = (x + 200.0, screen.row_top(1) + 5.0);
        assert_eq!(screen.press(layout, reset, &mut settings), Action::Changed);
        assert!(settings.bindings.is_default());
        // Invert Mouse, then Done.
        let [invert, _] = Screen::options(layout);
        screen.press(layout, (invert[0] + 5.0, invert[1] + 5.0), &mut settings);
        assert!(settings.toggles.invert_mouse);
        let [_, done] = Screen::buttons(layout);
        assert_eq!(
            screen.press(layout, (done[0] + 5.0, done[1] + 5.0), &mut settings),
            Action::Done
        );
        // The list scrolls to its end and no further.
        screen.scroll(layout, -100);
        assert_eq!(screen.scroll, screen.max_scroll(layout));
        assert!(screen.scroll > 0.0);
        screen.scroll(layout, 100);
        assert_eq!(screen.scroll, 0.0);
    }
}
