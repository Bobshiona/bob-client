//! Cosmetic combat fading and admission control for non-gameplay background work.
//! The render thread only updates an atomic deadline; it never waits for workers.
use std::cell::Cell;
use std::sync::{
    LazyLock,
    atomic::{AtomicU64, Ordering},
};
use std::time::{Duration, Instant};

pub const QUIET: Duration = Duration::from_secs(3);
const FADE: f32 = 0.25;

pub struct Gate {
    epoch: Instant,
    until: AtomicU64,
}
impl Gate {
    fn new() -> Self {
        Self {
            epoch: Instant::now(),
            until: AtomicU64::new(0),
        }
    }
    fn stamp(&self, at: Instant) -> u64 {
        at.saturating_duration_since(self.epoch)
            .as_nanos()
            .min(u128::from(u64::MAX)) as u64
    }
    fn defer(&self, at: Instant) {
        let end = at + Duration::from_secs_f32(crate::lyrics::FIGHT_SECONDS) + QUIET;
        self.until.fetch_max(self.stamp(end), Ordering::Release);
    }
    fn remaining(&self, at: Instant) -> Duration {
        Duration::from_nanos(
            self.until
                .load(Ordering::Acquire)
                .saturating_sub(self.stamp(at)),
        )
    }
}
static WORK: LazyLock<Gate> = LazyLock::new(Gate::new);

pub fn blocked() -> bool {
    !WORK.remaining(Instant::now()).is_zero()
}
/// Worker checkpoint: already admitted I/O/one encode may finish; the next unit
/// parks here until combat and its quiet period have elapsed. No render lock.
pub fn wait() {
    loop {
        let left = WORK.remaining(Instant::now());
        if left.is_zero() {
            return;
        }
        std::thread::park_timeout(left.min(Duration::from_millis(100)));
    }
}

struct Fade {
    active: bool,
    from: f32,
    changed: Option<Instant>,
}
impl Default for Fade {
    fn default() -> Self {
        Self {
            active: false,
            from: 1.0,
            changed: None,
        }
    }
}
impl Fade {
    fn alpha(&self, at: Instant) -> f32 {
        let target = if self.active { 0.25 } else { 1.0 };
        let t = self
            .changed
            .map_or(1.0, |s| {
                at.saturating_duration_since(s).as_secs_f32() / FADE
            })
            .clamp(0.0, 1.0);
        self.from + (target - self.from) * t * t * (3.0 - 2.0 * t)
    }
    fn set(&mut self, active: bool, at: Instant) {
        if self.active != active {
            self.from = self.alpha(at);
            self.active = active;
            self.changed = Some(at);
        }
    }
}

#[derive(Default)]
pub struct State {
    swing: Option<u8>,
    hurt: u8,
    fade: Fade,
    pub settings_pending: Cell<bool>,
}
impl State {
    pub fn activity(&mut self, swing: Option<u8>, hurt: u8) -> bool {
        // The vanilla swing clock starts at 0; later clock ticks are not hits.
        let began = swing.is_some_and(|n| n <= 1) && (self.swing.is_none() || self.swing > swing);
        self.swing = swing;
        let damaged = hurt > self.hurt;
        self.hurt = hurt;
        began || damaged
    }
    pub fn hit(&self, at: Instant) {
        WORK.defer(at);
    }
    pub fn update(&mut self, since: Option<f32>, at: Instant) {
        self.fade
            .set(since.is_some_and(|s| s < crate::lyrics::FIGHT_SECONDS), at);
    }
    pub fn alpha(&self, at: Instant) -> f32 {
        self.fade.alpha(at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quiet_work_waits_three_seconds_after_combat_and_hits_extend_it() {
        let gate = Gate::new();
        let t = gate.epoch;
        gate.defer(t);
        assert!(!gate.remaining(t + Duration::from_millis(6999)).is_zero());
        assert!(gate.remaining(t + Duration::from_secs(7)).is_zero());
        gate.defer(t + Duration::from_secs(2));
        assert!(!gate.remaining(t + Duration::from_secs(7)).is_zero());
        assert!(gate.remaining(t + Duration::from_secs(9)).is_zero());
    }
    #[test]
    fn sky_fades_both_ways_and_repeated_hits_do_not_restart_the_fade() {
        let t = Instant::now();
        let mut f = Fade::default();
        f.set(true, t);
        assert_eq!(f.alpha(t), 1.0);
        assert!((f.alpha(t + Duration::from_millis(125)) - 0.625).abs() < 0.001);
        f.set(true, t + Duration::from_millis(150));
        assert_eq!(f.alpha(t + Duration::from_millis(250)), 0.25);
        f.set(false, t + Duration::from_secs(4));
        assert_eq!(f.alpha(t + Duration::from_millis(4250)), 1.0);
        let mut s = State::default();
        assert!(s.activity(Some(0), 0));
        assert!(!s.activity(Some(1), 0));
        assert!(!s.activity(Some(5), 0));
        assert!(s.activity(Some(0), 0));
        assert!(s.activity(None, 10));
        assert!(!s.activity(None, 9));
        assert!(s.activity(None, 10));
    }
}
