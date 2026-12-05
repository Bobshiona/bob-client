//! Bridge Trainer: rhythm feedback for speed bridging, from your own inputs
//! only — when your placements land and when you sneak. It never looks at
//! the blocks around you, so it cannot tell you when to sneak at an edge;
//! like a CPS counter it reports what you already did.
//!
//! Melody: each placement in rhythm plays the next note of a pentatonic tune
//! on the note-block harp, so a steady bridge sounds like a song; a hurried
//! placement ticks a hi-hat and a dragging one thumps the bass. Graph: a HUD
//! card with blocks per second, how steady the last placements were, the
//! sneak lead, and a bar per placement against the target pace.
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// `Toggles::bridge_trainer`.
pub const MODES: [&str; 4] = ["Off", "Melody", "Graph", "Both"];
/// `Toggles::bridge_target`: 0 follows your own rhythm, the rest are blocks
/// per second.
pub const TARGETS: [(&str, f32); 5] = [
    ("Your rhythm", 0.0),
    ("4 BPS", 4.0),
    ("6 BPS", 6.0),
    ("8 BPS", 8.0),
    ("10 BPS", 10.0),
];

/// Whether the mode plays the melody.
pub fn melody(mode: u8) -> bool {
    mode == 1 || mode == 3
}

/// Whether the mode shows the graph card.
pub fn graph(mode: u8) -> bool {
    mode == 2 || mode == 3
}

/// Blocks per second for `Toggles::bridge_target`; 0 is Auto.
pub fn target_bps(index: u8) -> f32 {
    TARGETS[usize::from(index) % TARGETS.len()].1
}

/// Placements kept for the graph and the pace.
const KEEP: usize = 16;
/// A gap this long ends a bridge: the next placement starts a new one.
const BREAK: Duration = Duration::from_millis(1200);
/// A game tick. 1.8 places blocks from `Minecraft.runTick`, so intervals
/// between placements are whole ticks; the trainer rounds to them so frame
/// jitter never decides a verdict.
const TICK_MS: f32 = 50.0;
/// Within this many ticks of the target a placement is in rhythm (at least;
/// slow targets allow a tenth of the interval).
const TOLERANCE: f32 = 0.75;
/// The tune, in note-block steps (0 to 24, F#3 to F#5): a pentatonic climb
/// and fall that resolves every ten placements.
const TUNE: [u8; 10] = [6, 8, 10, 13, 15, 18, 15, 13, 10, 8];

/// How one placement landed against the target pace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beat {
    /// The first of a bridge: nothing to compare yet.
    First,
    InTime,
    Early,
    Late,
}

/// A sound to play: event name, volume and pitch.
pub type Note = (&'static str, f32, f32);

#[derive(Default)]
pub struct Trainer {
    seen: Option<u32>,
    last: Option<Instant>,
    /// Interval (ticks) and verdict for each placement after the first.
    beats: VecDeque<(f32, Beat)>,
    sneaking: bool,
    pressed: Option<Instant>,
    /// Milliseconds from pressing sneak to the next placement, recent ones.
    leads: VecDeque<f32>,
    step: usize,
}

/// `2^((note - 12) / 12)`: a note block's pitch for its step.
pub fn pitch(step: u8) -> f32 {
    2f32.powf((f32::from(step) - 12.0) / 12.0)
}

/// The verdict for an interval against a target interval (both ticks).
pub fn judge(interval: f32, target: f32) -> Beat {
    let slack = TOLERANCE.max(target * 0.1);
    if interval < target - slack {
        Beat::Early
    } else if interval > target + slack {
        Beat::Late
    } else {
        Beat::InTime
    }
}

fn median(values: impl Iterator<Item = f32>) -> Option<f32> {
    let mut v: Vec<f32> = values.collect();
    if v.is_empty() {
        return None;
    }
    v.sort_by(f32::total_cmp);
    Some(v[v.len() / 2])
}

fn mean(values: &[f32]) -> f32 {
    values.iter().sum::<f32>() / values.len().max(1) as f32
}

impl Trainer {
    /// This frame's count of blocks you've placed and whether you sneak.
    /// Returns the note to play for a new placement under Melody.
    pub fn observe(
        &mut self,
        now: Instant,
        placed: u32,
        sneaking: bool,
        target_bps: f32,
    ) -> Option<Note> {
        if sneaking && !self.sneaking {
            self.pressed = Some(now);
        }
        self.sneaking = sneaking;
        let new = match self.seen.replace(placed) {
            Some(before) => placed.wrapping_sub(before).min(4),
            None => 0,
        };
        let mut note = None;
        for _ in 0..new {
            note = Some(self.place(now, target_bps));
        }
        note
    }

    fn place(&mut self, now: Instant, target_bps: f32) -> Note {
        if let Some(at) = self.pressed.take()
            && now.duration_since(at) < BREAK
        {
            if self.leads.len() == 8 {
                self.leads.pop_front();
            }
            self.leads
                .push_back(now.duration_since(at).as_secs_f32() * 1000.0);
        }
        let beat = match self.last {
            Some(last) if now.duration_since(last) < BREAK => {
                let ms = now.duration_since(last).as_secs_f32() * 1000.0;
                let ticks = (ms / TICK_MS).round().max(1.0);
                let beat = match self.target_ticks(target_bps) {
                    Some(target) => judge(ticks, target),
                    None => Beat::InTime,
                };
                if self.beats.len() == KEEP {
                    self.beats.pop_front();
                }
                self.beats.push_back((ticks, beat));
                beat
            }
            _ => {
                self.beats.clear();
                self.step = 0;
                Beat::First
            }
        };
        self.last = Some(now);
        match beat {
            Beat::First | Beat::InTime => {
                let step = TUNE[self.step % TUNE.len()];
                self.step += 1;
                ("note.harp", 0.6, pitch(step))
            }
            Beat::Early => ("note.hat", 0.5, pitch(20)),
            Beat::Late => ("note.bass", 0.7, pitch(3)),
        }
    }

    fn recent(&self) -> Vec<f32> {
        self.beats.iter().rev().take(8).map(|(t, _)| *t).collect()
    }

    /// The interval to aim for, in ticks: the chosen pace, or under Auto the
    /// mean of your recent intervals (so the tune rewards keeping your own
    /// rhythm, a 2-3-2-3 tick bridge included).
    pub fn target_ticks(&self, target_bps: f32) -> Option<f32> {
        if target_bps > 0.0 {
            return Some(20.0 / target_bps);
        }
        let recent = self.recent();
        (recent.len() >= 3).then(|| mean(&recent))
    }

    /// Whether you're bridging now: a placement in the last `BREAK`.
    pub fn active(&self, now: Instant) -> bool {
        self.last.is_some_and(|t| now.duration_since(t) < BREAK)
    }

    /// Blocks per second over the recent placements.
    pub fn bps(&self) -> Option<f32> {
        let recent = self.recent();
        (!recent.is_empty()).then(|| 20.0 / mean(&recent))
    }

    /// How even the recent intervals were, 0 to 100: one less their spread
    /// (coefficient of variation).
    pub fn steadiness(&self) -> Option<u32> {
        let recent = self.recent();
        if recent.len() < 3 {
            return None;
        }
        let m = mean(&recent);
        let var = recent.iter().map(|v| (v - m).powi(2)).sum::<f32>() / recent.len() as f32;
        Some(((1.0 - var.sqrt() / m) * 100.0).clamp(0.0, 100.0).round() as u32)
    }

    /// Median sneak-press-to-placement time, if you sneak while bridging.
    pub fn sneak_lead(&self) -> Option<f32> {
        median(self.leads.iter().copied())
    }

    /// A bridge in progress for captures: a 2-3 tick rhythm with one hurried
    /// and one dragging placement, and a sneak lead.
    pub fn sample(&mut self, now: Instant) {
        const TICKS: [f32; 15] = [2., 3., 2., 3., 1., 3., 2., 5., 2., 3., 2., 3., 2., 3., 2.];
        self.beats = TICKS.iter().map(|&t| (t, judge(t, 2.5))).collect();
        self.leads = [88.0, 92.0, 95.0].into_iter().collect();
        self.last = Some(now);
    }

    /// Interval (ticks) and verdict for each recent placement, oldest first.
    pub fn beats(&self) -> impl Iterator<Item = (f32, Beat)> + '_ {
        self.beats.iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(trainer: &mut Trainer, start: Instant, gaps_ms: &[u64], target: f32) -> Vec<Note> {
        let mut at = start;
        let mut placed = 0;
        let mut notes = Vec::new();
        trainer.observe(at, placed, false, target);
        for gap in gaps_ms {
            at += Duration::from_millis(*gap);
            placed += 1;
            notes.extend(trainer.observe(at, placed, false, target));
        }
        notes
    }

    #[test]
    fn a_steady_bridge_plays_the_tune_and_misses_change_the_sound() {
        let start = Instant::now();
        let mut t = Trainer::default();
        // 8 BPS is 2.5 ticks a block: 2-3-2-3 ticks is in time. Frame jitter
        // (a few ms) rounds away.
        let notes = run(&mut t, start, &[100, 152, 98, 150, 50, 250, 100], 8.0);
        assert_eq!(notes.len(), 7);
        let tune: Vec<f32> = TUNE[..4].iter().map(|&s| pitch(s)).collect();
        assert_eq!(notes[..4].iter().map(|n| n.2).collect::<Vec<_>>(), tune);
        assert!(notes[..4].iter().all(|n| n.0 == "note.harp"));
        assert_eq!(notes[4].0, "note.hat", "one tick: hurried");
        assert_eq!(notes[5].0, "note.bass", "five ticks: dragging");
        assert_eq!(notes[6].0, "note.harp", "back in time, the tune goes on");
        assert!(t.steadiness().unwrap() < 100);
    }

    #[test]
    fn a_pause_starts_a_new_bridge_and_auto_follows_your_own_pace() {
        let start = Instant::now();
        let mut t = Trainer::default();
        run(&mut t, start, &[100, 100, 150, 100, 150, 100, 150], 0.0);
        assert_eq!(t.target_ticks(0.0), Some(2.5));
        assert!((t.bps().unwrap() - 8.0).abs() < 0.01);
        assert_eq!(t.steadiness(), Some(80));
        assert!(t.beats().all(|(_, b)| b == Beat::InTime));
        let later = start + Duration::from_millis(9000);
        assert!(!t.active(later));
        assert_eq!(
            t.observe(later, 8, false, 0.0).map(|n| n.0),
            Some("note.harp")
        );
        assert_eq!(t.beats().count(), 0, "a new bridge");
    }

    #[test]
    fn sneak_lead_times_the_press_before_each_placement() {
        let start = Instant::now();
        let mut t = Trainer::default();
        t.observe(start, 0, false, 0.0);
        t.observe(start + Duration::from_millis(100), 0, true, 0.0);
        t.observe(start + Duration::from_millis(190), 1, true, 0.0);
        assert_eq!(t.sneak_lead().map(f32::round), Some(90.0));
        assert_eq!(judge(2.0, 2.5), Beat::InTime);
        assert_eq!(judge(1.0, 2.5), Beat::Early);
        assert_eq!(judge(4.0, 2.5), Beat::Late);
        assert_eq!(judge(5.0, 5.0), Beat::InTime);
        assert_eq!(judge(4.0, 5.0), Beat::Early);
    }
}
