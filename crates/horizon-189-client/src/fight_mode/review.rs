//! Passive review of our input edges and successfully sent C02 attacks only.
//! No target IDs, hit confirmation, packet changes or live coaching.
use std::time::{Duration, Instant};

const CAPACITY: usize = 2048;
const MATCH_WINDOW: Duration = Duration::from_secs(1);
#[derive(Clone, Copy)]
enum Kind {
    Forward(bool),
    Attack,
    Gap,
}
#[derive(Clone, Copy)]
struct Event {
    at: Instant,
    kind: Kind,
}

pub struct Review {
    events: [Option<Event>; CAPACITY],
    scratch: [Option<Event>; CAPACITY],
    next: usize,
    key: Option<bool>,
    dropped: Option<Instant>,
    pub latest_attack: Option<Instant>,
}
impl Default for Review {
    fn default() -> Self {
        Self {
            events: [None; CAPACITY],
            scratch: [None; CAPACITY],
            next: 0,
            key: None,
            dropped: None,
            latest_attack: None,
        }
    }
}
/// Numeric strings are built once after combat, never on a recording frame.
#[derive(Debug)]
pub struct Summary {
    pub attacks: u32,
    pub matched: u32,
    pub mean_ms: Option<u32>,
    pub bins: [u32; 4],
    pub truncated: bool,
    pub values: [String; 6],
}
impl Review {
    fn push(&mut self, kind: Kind, at: Instant) {
        if let Some(old) = self.events[self.next] {
            self.dropped = Some(self.dropped.map_or(old.at, |d| d.max(old.at)));
        }
        self.events[self.next] = Some(Event { at, kind });
        self.next = (self.next + 1) % CAPACITY;
    }
    pub fn forward(&mut self, down: bool, at: Instant) {
        if self.key == Some(down) {
            return;
        }
        self.key = Some(down);
        self.push(Kind::Forward(down), at);
    }
    pub fn attack(&mut self, at: Instant) {
        self.latest_attack = Some(at);
        self.push(Kind::Attack, at);
    }
    /// Losing gameplay input is a gap, never a fabricated key release/reset.
    pub fn gap(&mut self, at: Instant) {
        self.key = None;
        self.push(Kind::Gap, at);
    }
    pub fn counts(&self) -> (usize, usize, usize) {
        self.events
            .iter()
            .flatten()
            .fold((0, 0, 0), |(down, up, attacks), e| match e.kind {
                Kind::Forward(true) => (down + 1, up, attacks),
                Kind::Forward(false) => (down, up + 1, attacks),
                Kind::Attack => (down, up, attacks + 1),
                Kind::Gap => (down, up, attacks),
            })
    }
    pub fn clear(&mut self) {
        self.events.fill(None);
        self.next = 0;
        self.key = None;
        self.dropped = None;
        self.latest_attack = None;
    }
    pub fn finish(&mut self, start: Instant, end: Instant) -> Option<Summary> {
        // A C02 can precede the render frame which observes its swing.
        let start = start
            .checked_sub(Duration::from_millis(250))
            .unwrap_or(start);
        let mut count = 0;
        for event in self.events.iter().flatten() {
            if (start..=end).contains(&event.at) {
                self.scratch[count] = Some(*event);
                count += 1;
            }
        }
        // Input and packet writers can acquire the ring in either order.
        let events = &mut self.scratch[..count];
        events.sort_unstable_by_key(|e| e.map(|e| e.at));
        let (mut attacks, mut matched, mut micros) = (0, 0, 0u64);
        let mut bins = [0u32; 4];
        let (mut pending, mut released) = (None, false);
        for event in events.iter().flatten() {
            match event.kind {
                Kind::Attack => {
                    attacks += 1;
                    // A reset belongs to the most recent attack only.
                    pending = Some(event.at);
                }
                Kind::Forward(false) => released = true,
                Kind::Forward(true) => {
                    if released && let Some(hit) = pending.take() {
                        let delay = event.at.saturating_duration_since(hit);
                        if delay <= MATCH_WINDOW {
                            matched += 1;
                            micros += delay.as_micros() as u64;
                            let ms = delay.as_millis();
                            bins[if ms < 100 {
                                0
                            } else if ms < 200 {
                                1
                            } else if ms < 400 {
                                2
                            } else {
                                3
                            }] += 1;
                        }
                    }
                    released = false;
                }
                Kind::Gap => {
                    pending = None;
                    released = false;
                }
            }
        }
        if attacks == 0 {
            return None;
        }
        let mean_ms = (matched > 0).then(|| (micros / u64::from(matched) / 1000) as u32);
        let peak = bins.iter().copied().max().unwrap_or(0).max(1);
        let bars: [String; 4] = std::array::from_fn(|i| {
            let count = bins[i];
            if count == 0 {
                "0".into()
            } else {
                let width = (count * 8).div_ceil(peak) as usize;
                format!("{} {count}", "|".repeat(width))
            }
        });
        let [a, b, c, d] = bars;
        Some(Summary {
            attacks,
            matched,
            mean_ms,
            bins,
            truncated: self.dropped.is_some_and(|d| d >= start),
            values: [
                mean_ms.map_or_else(|| "—".into(), |v| format!("{v} ms")),
                format!("{matched} / {attacks}"),
                a,
                b,
                c,
                d,
            ],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(t: Instant, ms: u64) -> Instant {
        t + Duration::from_millis(ms)
    }
    #[test]
    fn only_real_represses_match_and_one_reset_belongs_to_one_attack() {
        let t = Instant::now();
        let mut r = Review::default();
        r.forward(true, t);
        r.attack(at(t, 10));
        r.forward(true, at(t, 15)); // repeat, not a release/re-press
        r.forward(false, at(t, 30));
        r.attack(at(t, 40));
        r.forward(true, at(t, 90)); // 50 ms after second attack
        r.attack(at(t, 100));
        r.forward(false, at(t, 130));
        r.forward(true, at(t, 350)); // 250 ms
        r.attack(at(t, 400));
        r.forward(false, at(t, 410));
        r.gap(at(t, 450));
        r.forward(true, at(t, 460)); // opening a screen/focus loss is not a reset
        let s = r.finish(t, at(t, 500)).unwrap();
        assert_eq!((s.attacks, s.matched, s.mean_ms), (4, 2, Some(150)));
        assert_eq!(s.bins, [1, 0, 1, 0]);
        assert!(!s.truncated);
    }
    #[test]
    fn timestamps_are_sorted_and_late_resets_or_other_fights_are_excluded() {
        let t = Instant::now();
        let mut r = Review::default();
        r.forward(false, t);
        r.forward(true, at(t, 200)); // recorded before tick publishes older packet time
        r.attack(at(t, 50));
        r.attack(at(t, 500));
        r.forward(false, at(t, 600));
        r.forward(true, at(t, 1600)); // > 1 second
        let s = r.finish(t, at(t, 2000)).unwrap();
        assert_eq!((s.matched, s.mean_ms), (1, Some(150)));
        assert!(r.finish(at(t, 5000), at(t, 9000)).is_none());
    }
    #[test]
    fn overflow_is_bounded_and_labelled_as_a_partial_fight() {
        let t = Instant::now();
        let mut r = Review::default();
        for i in 0..CAPACITY + 20 {
            r.attack(at(t, i as u64));
        }
        let s = r.finish(t, at(t, 3000)).unwrap();
        assert_eq!(s.attacks, CAPACITY as u32);
        assert!(s.truncated);
        r.clear();
        assert!(r.finish(t, at(t, 3000)).is_none());
    }
}
