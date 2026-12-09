//! Stopwatch and Cooldowns: small clocks the HUD cards read.
use std::time::{Duration, Instant};

/// Start, stop, and a third press resets.
#[derive(Debug, Default)]
pub struct Stopwatch {
    /// Time banked from earlier runs.
    banked: Duration,
    running: Option<Instant>,
    used: bool,
}

impl Stopwatch {
    /// The key: start, pause, then reset on the next press while paused
    /// with time on it.
    pub fn press(&mut self, now: Instant) {
        match self.running.take() {
            Some(since) => self.banked += now.saturating_duration_since(since),
            None if self.used && !self.banked.is_zero() => {
                self.banked = Duration::ZERO;
                self.used = false;
            }
            None => {
                self.running = Some(now);
                self.used = true;
            }
        }
    }

    /// Seconds and whether it runs; `None` before the first start.
    pub fn read(&self, now: Instant) -> Option<(f32, bool)> {
        if !self.used {
            return None;
        }
        let live = self
            .running
            .map_or(Duration::ZERO, |since| now.saturating_duration_since(since));
        Some(((self.banked + live).as_secs_f32(), self.running.is_some()))
    }
}

/// Item cooldowns as the server announces them in chat ("You must wait 3
/// seconds before throwing another pearl"). 1.8 itself has none, so
/// nothing is guessed locally.
#[derive(Debug, Default)]
pub struct Cooldowns {
    ends: Vec<(&'static str, Instant)>,
}

impl Cooldowns {
    pub fn start(&mut self, what: &'static str, seconds: f32, now: Instant) {
        self.ends.retain(|(w, _)| *w != what);
        self.ends.push((
            what,
            now + Duration::from_secs_f32(seconds.clamp(0.0, 600.0)),
        ));
    }

    /// What is still cooling down and the seconds left, soonest first.
    pub fn lines(&mut self, now: Instant) -> Vec<(&'static str, f32)> {
        self.ends.retain(|(_, end)| *end > now);
        let mut out: Vec<_> = self
            .ends
            .iter()
            .map(|(what, end)| (*what, end.saturating_duration_since(now).as_secs_f32()))
            .collect();
        out.sort_by(|a, b| a.1.total_cmp(&b.1));
        out
    }

    /// A chat line naming a wait: "wait 4 seconds", "cooldown: 2.5s".
    pub fn hear(&mut self, line: &str, now: Instant) {
        let lower = line.to_ascii_lowercase();
        if !(lower.contains("wait") || lower.contains("cooldown")) {
            return;
        }
        let what = if lower.contains("pearl") {
            "Pearl"
        } else if lower.contains("apple") || lower.contains("gapple") {
            "Gapple"
        } else {
            "Cooldown"
        };
        if let Some(seconds) = seconds_in(&lower) {
            self.start(what, seconds, now);
        }
    }
}

/// The first number followed by "s", "sec" or "second".
fn seconds_in(text: &str) -> Option<f32> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            let number: f32 = text[start..i].parse().ok()?;
            let rest = text[i..].trim_start();
            if rest.starts_with('s') && number > 0.0 && number <= 600.0 {
                return Some(number);
            }
        } else {
            i += 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stopwatch_starts_stops_and_resets() {
        let t = Instant::now();
        let mut s = Stopwatch::default();
        assert_eq!(s.read(t), None);
        s.press(t);
        let (secs, running) = s.read(t + Duration::from_secs(2)).unwrap();
        assert!(running && (secs - 2.0).abs() < 0.01);
        s.press(t + Duration::from_secs(3));
        let (secs, running) = s.read(t + Duration::from_secs(10)).unwrap();
        assert!(!running && (secs - 3.0).abs() < 0.01);
        s.press(t + Duration::from_secs(11));
        assert_eq!(s.read(t + Duration::from_secs(12)), None);
    }

    #[test]
    fn cooldowns_count_down_and_parse_chat() {
        let t = Instant::now();
        let mut c = Cooldowns::default();
        c.start("Pearl", 15.0, t);
        c.hear("You must wait 2.5 seconds before using this again!", t);
        c.hear("Your Golden Apple is on cooldown for 30s", t);
        c.hear("gg wp 5", t);
        let lines = c.lines(t + Duration::from_secs(1));
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].0, "Cooldown");
        assert!((lines[0].1 - 1.5).abs() < 0.01);
        assert_eq!(lines[2].0, "Gapple");
        assert!(c.lines(t + Duration::from_secs(40)).is_empty());
    }
}
