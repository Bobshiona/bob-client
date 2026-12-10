//! Allocation-free rolling frame-submit wall times for bounded smoke runs.
use std::time::Duration;

pub struct FrameStats {
    samples: [u64; 1024],
    count: usize,
    /// Over the whole run, not just the kept samples: those over 8 and 16
    /// ms (visible hitches when uncapped) and the longest.
    over_8ms: u64,
    over_16ms: u64,
    worst: u64,
}
impl Default for FrameStats {
    fn default() -> Self {
        Self {
            samples: [0; 1024],
            count: 0,
            over_8ms: 0,
            over_16ms: 0,
            worst: 0,
        }
    }
}
impl FrameStats {
    pub fn record(&mut self, time: Duration) {
        let us = time.as_micros().min(u128::from(u64::MAX)) as u64;
        self.samples[self.count % self.samples.len()] = us;
        self.count += 1;
        self.over_8ms += u64::from(us > 8_000);
        self.over_16ms += u64::from(us > 16_000);
        self.worst = self.worst.max(us);
    }
    /// Frames per second from the mean of the kept samples.
    pub fn mean_rate(&self) -> f64 {
        let count = self.count.min(self.samples.len());
        let total: u64 = self.samples[..count].iter().sum();
        if total == 0 {
            return 0.0;
        }
        count as f64 * 1e6 / total as f64
    }
    /// Print `label` with percentiles in microseconds and how many samples
    /// took over twice the median (hitches, for frame intervals).
    pub fn report(&self, label: &str) {
        let count = self.count.min(self.samples.len());
        if count == 0 {
            return;
        }
        let mut sorted = self.samples;
        let sorted = &mut sorted[..count];
        sorted.sort_unstable();
        let percentile = |p| sorted[(count - 1) * p / 100];
        let median = percentile(50);
        let slow = sorted.iter().filter(|&&sample| sample > median * 2).count();
        eprintln!(
            "{label} samples={count} p50={median} p95={} p99={} max={} over_2x_median={slow} \
             run_frames={} run_over_8ms={} run_over_16ms={} run_max={}",
            percentile(95),
            percentile(99),
            sorted[count - 1],
            self.count,
            self.over_8ms,
            self.over_16ms,
            self.worst
        );
    }
}
