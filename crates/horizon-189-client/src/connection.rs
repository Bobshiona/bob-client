//! Connection status and deliberate retry actions. No automatic reconnects.
use crate::{
    hud::button_widget,
    ui::{Canvas, Layout},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Reconnect,
    Quit,
}
#[derive(Default)]
enum Phase {
    #[default]
    Inactive,
    Connecting,
    Disconnected(String),
}
#[derive(Default)]
pub struct Screen {
    phase: Phase,
    /// Opened from the launcher: the second button goes back to it
    /// (vanilla's "Back to title screen") instead of quitting.
    pub back: bool,
    /// When the current phase began, for the connecting sweep.
    since: Option<std::time::Instant>,
}

/// poster UI's charcoal ground (the launcher's), the cobalt accent, secondary
/// text and the progress track.
const GROUND_TOP: u32 = 0xFF22_2322;
const GROUND_BOTTOM: u32 = 0xFF17_1817;
const GREEN: u32 = 0xFF6C_86FF;
const MUTED: u32 = 0xFFB4_B6B2;
const TRACK: u32 = 0xFF10_1110;

/// Where the connecting bar's cobalt segment sits, 0 to 1 along its track:
/// there and back every 2.5 seconds, eased at the ends.
pub fn sweep(seconds: f32) -> f32 {
    let t = (seconds / 2.5).fract();
    let there = 1.0 - (t * 2.0 - 1.0).abs();
    there * there * (3.0 - 2.0 * there)
}

impl Screen {
    pub fn new(connecting: bool) -> Self {
        Self {
            phase: if connecting {
                Phase::Connecting
            } else {
                Phase::Inactive
            },
            back: false,
            since: Some(std::time::Instant::now()),
        }
    }
    pub fn active(&self) -> bool {
        !matches!(self.phase, Phase::Inactive)
    }
    pub fn disconnected(&self) -> bool {
        matches!(self.phase, Phase::Disconnected(_))
    }
    pub fn connecting(&mut self) {
        self.phase = Phase::Connecting;
        self.since = Some(std::time::Instant::now());
    }
    pub fn connected(&mut self) {
        if matches!(self.phase, Phase::Connecting) {
            self.phase = Phase::Inactive;
        }
    }
    pub fn lost(&mut self, reason: String) {
        self.phase = Phase::Disconnected(reason);
    }
    /// Leave for the launcher.
    pub fn close(&mut self) {
        self.phase = Phase::Inactive;
    }
    fn buttons(layout: Layout) -> [(Action, [f32; 4]); 2] {
        let width = 200.0f32.min((layout.width - 20.0).max(0.0));
        let x = ((layout.width - width) / 2.0).floor();
        [
            (Action::Reconnect, [x, layout.height - 56.0, width, 20.0]),
            (Action::Quit, [x, layout.height - 30.0, width, 20.0]),
        ]
    }
    pub fn action_at(&self, layout: Layout, mouse: (f32, f32)) -> Option<Action> {
        if !self.active() {
            return None;
        }
        Self::buttons(layout)
            .into_iter()
            .find(|(action, [x, y, w, h])| {
                (*action == Action::Quit || self.disconnected())
                    && mouse.0 >= *x
                    && mouse.0 < x + w
                    && mouse.1 >= *y
                    && mouse.1 < y + h
            })
            .map(|(action, _)| action)
    }
    /// A fresh key press while the screen is shown.
    pub fn key_action(&self, key: winit::keyboard::KeyCode, command: bool) -> Option<Action> {
        use winit::keyboard::KeyCode;
        match key {
            // GuiDisconnected and GuiConnecting ignore typed keys, Escape
            // included; only Command-Q and Enter act here.
            KeyCode::KeyQ if command => Some(Action::Quit),
            KeyCode::Enter | KeyCode::NumpadEnter if self.disconnected() => Some(Action::Reconnect),
            _ => None,
        }
    }
    fn reason(&self, translate: &dyn Fn(&str) -> Option<String>) -> String {
        match &self.phase {
            Phase::Disconnected(reason) => {
                horizon_protocol_47::text::format(reason, translate).text
            }
            _ => String::new(),
        }
    }
    /// The connecting and disconnected screens in poster UI: the launcher's
    /// charcoal ground and brand, a ink panel with the status (the server
    /// being joined and a cobalt sweep, or why the connection ended), and
    /// poster UI buttons, Reconnect lit. Until the art is resident (a direct
    /// `--server` start), the vanilla look.
    pub fn draw(&self, canvas: &mut Canvas<'_>, mouse: (f32, f32), target: &str) {
        use crate::art::{Control, Image};
        if !self.active() {
            return;
        }
        let (w, h) = (canvas.layout.width, canvas.layout.height);
        let poster_art = canvas.art_loaded(Image::Control(Control::Panel).place().0)
            && canvas.art_loaded(Image::Mark.place().0);
        if poster_art {
            canvas.gradient(0.0, 0.0, w, h, GROUND_TOP, GROUND_BOTTOM);
            canvas.art(Image::Mark, [8.0, 6.0, 32.0, 30.0], 1.0);
            let base = canvas.scale;
            canvas.scale = base * 2.0;
            canvas.text("BOB CLIENT", 38.0 / 2.0, 11.0 / 2.0, 0xFFFF_FFFF, true);
            canvas.scale = base;
        } else {
            canvas.gradient(0.0, 0.0, w, h, 0xFF20_2028, 0xFF08_0810);
        }
        let key = if self.disconnected() {
            "horizon.connection.lost"
        } else {
            "connect.connecting"
        };
        let title = canvas.res.translate(key).to_owned();
        let reason = self.reason(&|key| canvas.res.language.get(key).cloned());
        let panel_w = (w - 40.0).clamp(1.0, 300.0);
        let lines = canvas
            .res
            .wrap(&reason, &[], (panel_w - 20.0).max(1.0) as i32);
        // Between the brand and the buttons, centred.
        let (top, bottom) = (40.0, Self::buttons(canvas.layout)[0].1[1] - 12.0);
        let room = ((bottom - top - 44.0) / 10.0).max(1.0) as usize;
        let shown = lines.len().min(room);
        let body = if self.disconnected() {
            shown as f32 * 10.0
        } else {
            30.0
        };
        let panel_h = 28.0 + body;
        let x0 = ((w - panel_w) / 2.0).floor();
        let y0 = (top + ((bottom - top - panel_h) / 2.0).max(0.0)).floor();
        let mid = w / 2.0;
        if poster_art {
            canvas.art_frame(
                Control::Panel,
                [x0 - 6.0, y0 - 6.0, x0 + panel_w + 6.0, y0 + panel_h + 6.0],
                10.0,
                1.0,
            );
        }
        canvas.centered(&title, mid, y0 + 8.0, 0xFFFF_FFFF, true);
        if self.disconnected() {
            for (index, (line, _)) in lines.iter().take(shown).enumerate() {
                canvas.centered(line, mid, y0 + 24.0 + index as f32 * 10.0, MUTED, true);
            }
        } else {
            canvas.centered(target, mid, y0 + 22.0, MUTED, true);
            let (tx0, tx1, ty) = (x0 + 18.0, x0 + panel_w - 18.0, y0 + 40.0);
            canvas.gradient(tx0, ty, tx1, ty + 3.0, TRACK, TRACK);
            let segment = ((tx1 - tx0) * 0.3).floor();
            let seconds = self.since.map_or(0.0, |at| at.elapsed().as_secs_f32());
            let start = (tx0 + (tx1 - tx0 - segment) * sweep(seconds)).round();
            canvas.gradient(start, ty, start + segment, ty + 3.0, GREEN, GREEN);
        }
        for (action, rect) in Self::buttons(canvas.layout) {
            let key = match action {
                Action::Reconnect => "horizon.connection.reconnect",
                Action::Quit if self.back => "gui.toMenu",
                Action::Quit => "horizon.connection.quit",
            };
            let label = canvas.res.translate(key).to_owned();
            let enabled = action == Action::Quit || self.disconnected();
            let hover = self.action_at(canvas.layout, mouse) == Some(action);
            if !poster_art {
                button_widget(canvas, &label, rect, enabled, hover);
                continue;
            }
            // Reconnect only exists once the connection is lost.
            if !enabled {
                continue;
            }
            let control = match (action == Action::Reconnect, hover) {
                (true, false) => Control::PrimaryNormal,
                (true, true) => Control::PrimaryPressed,
                (false, false) => Control::SecondaryNormal,
                (false, true) => Control::CardHover,
            };
            let [x, y, bw, bh] = rect;
            canvas.art_frame(control, [x, y, x + bw, y + bh], 4.0, 1.0);
            canvas.centered(
                &label,
                x + bw / 2.0,
                y + ((bh - 8.0) / 2.0).round(),
                0xFFFF_FFFF,
                true,
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retry_is_a_deliberate_action_and_loading_cannot_retry() {
        let layout = Layout::new((960, 600), 1.0, 0);
        let [(_, r), (_, q)] = Screen::buttons(layout);
        let mut s = Screen::new(true);
        assert_eq!(s.action_at(layout, (r[0] + 1.0, r[1] + 1.0)), None);
        assert_eq!(
            s.action_at(layout, (q[0] + 1.0, q[1] + 1.0)),
            Some(Action::Quit)
        );
        s.lost("Connection refused".into());
        assert_eq!(
            s.action_at(layout, (r[0] + 1.0, r[1] + 1.0)),
            Some(Action::Reconnect)
        );
        s.connected();
        assert!(
            s.disconnected(),
            "stale positioned state cannot dismiss a failure"
        );
        s.connecting();
        s.connected();
        assert!(!s.active());
    }
    #[test]
    fn escape_neither_quits_nor_retries_like_gui_disconnected() {
        use winit::keyboard::KeyCode;
        let mut s = Screen::new(true);
        for disconnected in [false, true] {
            if disconnected {
                s.lost("Kicked".into());
            }
            // GuiDisconnected and GuiConnecting ignore typed keys: an Escape
            // meant for a menu at the moment of a kick must not end the app.
            assert_eq!(s.key_action(KeyCode::Escape, false), None);
            assert_eq!(s.key_action(KeyCode::KeyQ, true), Some(Action::Quit));
            assert_eq!(s.key_action(KeyCode::KeyQ, false), None);
        }
        assert_eq!(s.key_action(KeyCode::Enter, false), Some(Action::Reconnect));
        s.connecting();
        assert_eq!(s.key_action(KeyCode::NumpadEnter, false), None);
    }
    #[test]
    fn reason_displays_components_and_plain_transport_errors() {
        let mut s = Screen::default();
        s.lost(r#"{"text":"Match ended", "color":"red"}"#.into());
        assert_eq!(s.reason(&|_| None), "§cMatch ended§r");
        s.lost("Connection refused (os error 61)".into());
        assert_eq!(s.reason(&|_| None), "Connection refused (os error 61)§r");
    }
    #[test]
    fn the_connecting_sweep_goes_there_and_back_inside_its_track() {
        assert_eq!(sweep(0.0), 0.0);
        assert!((sweep(1.25) - 1.0).abs() < 1e-6, "{}", sweep(1.25));
        assert!(sweep(2.5) < 1e-6);
        for step in 0..100 {
            let p = sweep(step as f32 * 0.07);
            assert!((0.0..=1.0).contains(&p), "{p}");
        }
        // Eased: slow near the ends, fastest mid-way.
        assert!(sweep(0.125) < 0.1 && sweep(0.625) > 0.4 && sweep(0.625) < 0.6);
    }

    #[test]
    fn buttons_remain_inside_small_and_retina_layouts() {
        for (size, scale) in [((320, 240), 1.0), ((960, 600), 1.0), ((1920, 1200), 2.0)] {
            let layout = Layout::new(size, scale, 0);
            for (_, [x, y, w, h]) in Screen::buttons(layout) {
                assert!(x >= 0.0 && y >= 0.0 && x + w <= layout.width && y + h <= layout.height);
            }
        }
    }
}
