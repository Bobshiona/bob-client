//! Entrance preferences are refreshed on opening, never polled while idle.
use std::sync::{
    LazyLock,
    atomic::{AtomicBool, Ordering},
};
use std::time::Instant;

pub const SECONDS: f32 = 0.18;
pub static IDLE: LazyLock<Instant> = LazyLock::new(Instant::now);
pub static PENDING: LazyLock<Instant> = LazyLock::new(|| *IDLE - std::time::Duration::from_secs(1));
static REDUCED: AtomicBool = AtomicBool::new(false);

pub fn refresh() {
    #[cfg(target_os = "macos")]
    let reduced =
        objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion();
    #[cfg(not(target_os = "macos"))]
    let reduced = false;
    REDUCED.store(reduced, Ordering::Relaxed);
}

pub fn reduced(settings: &crate::settings::Settings) -> bool {
    settings.lyrics.extras[12] != 0 || REDUCED.load(Ordering::Relaxed)
}

pub fn offset(age: f32) -> f32 {
    8.0 * (1.0 - (age / SECONDS).clamp(0.0, 1.0)).powi(3)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entrance_is_short_monotonic_and_stops_exactly() {
        assert_eq!(offset(0.0), 8.0);
        let values: Vec<_> = (0..=18).map(|i| offset(i as f32 / 100.0)).collect();
        assert!(values.windows(2).all(|p| p[0] >= p[1] && p[1] >= 0.0));
        assert_eq!(offset(SECONDS), 0.0);
        assert_eq!(offset(1.0), 0.0);
    }
}
