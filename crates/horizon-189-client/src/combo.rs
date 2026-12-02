//! Combo Counter: hits in a row that landed, counted from the server's own
//! word. An attack only counts once the server reports its target hurt
//! (Entity Status 2) shortly after; taking damage, or two seconds without a
//! landed hit, ends the combo. Nothing here changes what is sent.

use std::time::{Duration, Instant};

/// How long after an attack the target's hurt status still counts for it:
/// half a second covers a round trip on a high ping.
const LANDS_WITHIN: Duration = Duration::from_millis(500);
/// A combo shows this long after its last landed hit.
const LASTS: Duration = Duration::from_secs(2);
/// Attacks waiting for a hurt status; older ones drop out first.
const PENDING: usize = 8;

#[derive(Clone, Debug, Default)]
pub struct Combo {
    /// Attacked entity IDs and when, waiting for the server's hurt status.
    pending: Vec<(i32, Instant)>,
    count: u32,
    last: Option<Instant>,
}

impl Combo {
    /// The local player attacked `id`.
    pub fn attacked(&mut self, id: i32, now: Instant) {
        self.pending
            .retain(|&(_, at)| now.saturating_duration_since(at) <= LANDS_WITHIN);
        if self.pending.len() == PENDING {
            self.pending.remove(0);
        }
        self.pending.push((id, now));
    }

    /// The server says `id` was hurt: a landed hit if we just attacked it.
    pub fn hurt(&mut self, id: i32, now: Instant) {
        let Some(at) = self.pending.iter().position(|&(target, at)| {
            target == id && now.saturating_duration_since(at) <= LANDS_WITHIN
        }) else {
            return;
        };
        self.pending.remove(at);
        if self.shown(now) == 0 {
            self.count = 0;
        }
        self.count += 1;
        self.last = Some(now);
    }

    /// The local player took damage: the combo is over.
    pub fn broken(&mut self) {
        self.count = 0;
        self.last = None;
        self.pending.clear();
    }

    /// The combo to show now: zero once it has lapsed.
    pub fn shown(&self, now: Instant) -> u32 {
        match self.last {
            Some(last) if now.saturating_duration_since(last) <= LASTS => self.count,
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landed_hits_count_until_damage_or_a_pause() {
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);
        let mut combo = Combo::default();
        // A swing nothing confirms is not a hit.
        combo.attacked(7, ms(0));
        assert_eq!(combo.shown(ms(10)), 0);
        // Confirmed hits on the target count; another entity's hurt doesn't.
        combo.hurt(7, ms(80));
        combo.attacked(7, ms(500));
        combo.hurt(9, ms(560));
        combo.hurt(7, ms(580));
        assert_eq!(combo.shown(ms(600)), 2);
        // One confirmation counts once.
        combo.hurt(7, ms(590));
        assert_eq!(combo.shown(ms(600)), 2);
        // Too late to be this attack's.
        combo.attacked(7, ms(1000));
        combo.hurt(7, ms(1600));
        assert_eq!(combo.shown(ms(1600)), 2);
        // Two seconds without a landed hit and it starts again.
        assert_eq!(combo.shown(ms(2700)), 0);
        combo.attacked(7, ms(3000));
        combo.hurt(7, ms(3050));
        assert_eq!(combo.shown(ms(3060)), 1);
        // Taking damage ends it at once.
        combo.attacked(7, ms(3200));
        combo.hurt(7, ms(3250));
        assert_eq!(combo.shown(ms(3260)), 2);
        combo.broken();
        assert_eq!(combo.shown(ms(3270)), 0);
    }
}
