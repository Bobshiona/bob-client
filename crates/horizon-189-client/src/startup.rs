//! Process-relative timing for startup and first usable frames.
use std::{sync::OnceLock, time::Instant};

static START: OnceLock<Instant> = OnceLock::new();

pub fn mark(phase: &str) {
    let now = Instant::now();
    let start = START.get_or_init(|| now);
    eprintln!(
        "BOB_STARTUP phase={phase} elapsed_ms={:.3}",
        now.saturating_duration_since(*start).as_secs_f64() * 1_000.0
    );
}
