//! Uncapped and frame-limited presentation without waiting on the display.
//!
//! A window shows at most one frame a refresh, and on macOS asking for a
//! drawable blocks until the display hands one back. Drawing straight into
//! drawables therefore tied an "Unlimited" game loop to the refresh rate (a
//! 60 Hz screen counted 60 FPS) and to whenever the compositor freed a
//! drawable, so input was sampled up to a refresh early and unevenly: the
//! uncapped stutter.
//!
//! Here the game renders every frame into its own target at its own rate,
//! and a presenter thread owns the drawables: it takes one as the display
//! frees it (at a refresh), waits until shortly before the next refresh,
//! copies the newest finished frame into it and presents it with vsync. The
//! game never blocks on the display, the screen never tears, and the frame
//! shown is the freshest one drawn. Queue order keeps the copy whole: it
//! runs after every frame submitted before it and before any after it.
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// How long before the next refresh the presenter copies and presents: it
/// starts here, grows a millisecond after each missed refresh (the copy
/// queues behind the game's own frames on a busy GPU) and shrinks slowly
/// while presents land.
const LEAD: Duration = Duration::from_millis(4);
const LEAD_MIN: Duration = Duration::from_millis(2);
const LEAD_STEP: Duration = Duration::from_millis(1);
const LEAD_SHRINK: Duration = Duration::from_micros(250);
/// Presents on time before the lead shrinks.
const SETTLE: u32 = 240;

pub struct Mailbox {
    shared: Arc<Shared>,
    thread: Option<std::thread::JoinHandle<()>>,
    /// Held until the presenter has stopped, so the last reference (and the
    /// window it keeps, whose drop runs on the main thread) never goes
    /// with the presenter thread.
    surface: Arc<wgpu::Surface<'static>>,
}

struct Shared {
    state: Mutex<State>,
    wake: Condvar,
}

struct State {
    /// The newest finished frame, and how many frames have been published.
    source: Option<wgpu::Texture>,
    generation: u64,
    /// The main thread is reconfiguring the surface: hold no drawable.
    paused: bool,
    /// The presenter holds (or is waiting for) a drawable.
    busy: bool,
    stop: bool,
    /// The display's refresh period.
    period: Duration,
    /// The surface needs reconfiguring (it went stale or was lost).
    stale: bool,
    presents: u64,
    intervals: Box<crate::frame_stats::FrameStats>,
    lead: Duration,
}

fn lock(shared: &Shared) -> MutexGuard<'_, State> {
    shared
        .state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Mailbox {
    pub fn start(
        surface: Arc<wgpu::Surface<'static>>,
        device: wgpu::Device,
        queue: wgpu::Queue,
        period: Duration,
    ) -> Self {
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                source: None,
                generation: 0,
                paused: false,
                busy: false,
                stop: false,
                period,
                stale: false,
                presents: 0,
                intervals: Box::default(),
                lead: LEAD,
            }),
            wake: Condvar::new(),
        });
        let worker = shared.clone();
        let own = surface.clone();
        let thread = std::thread::Builder::new()
            .name("bob-present".into())
            .spawn(move || present(&worker, &surface, &device, &queue))
            .ok();
        Self {
            shared,
            thread,
            surface: own,
        }
    }

    /// A frame was submitted into `target`: the presenter may show it.
    pub fn publish(&self, target: &wgpu::Texture) {
        let mut state = lock(&self.shared);
        if state.source.as_ref() != Some(target) {
            state.source = Some(target.clone());
        }
        state.generation += 1;
        self.shared.wake.notify_all();
    }

    pub fn set_period(&self, period: Duration) {
        let mut state = lock(&self.shared);
        if state.period != period {
            state.period = period;
        }
    }

    /// Hold the presenter off the surface (to reconfigure it): returns once
    /// it holds no drawable.
    pub fn pause(&self) {
        let mut state = lock(&self.shared);
        state.paused = true;
        state.source = None;
        self.shared.wake.notify_all();
        while state.busy {
            state = self
                .shared
                .wake
                .wait(state)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }

    pub fn resume(&self) {
        let mut state = lock(&self.shared);
        state.paused = false;
        self.shared.wake.notify_all();
    }

    /// Whether the presenter found the surface stale since last asked.
    pub fn take_stale(&self) -> bool {
        std::mem::take(&mut lock(&self.shared).stale)
    }

    /// Smoke runs: the intervals between presented frames.
    pub fn report(&self) {
        let state = lock(&self.shared);
        state.intervals.report("PRESENT_INTERVAL_US");
        eprintln!(
            "MAILBOX presents={} frames={} lead_us={}",
            state.presents,
            state.generation,
            state.lead.as_micros()
        );
    }
}

impl Drop for Mailbox {
    fn drop(&mut self) {
        {
            let mut state = lock(&self.shared);
            state.stop = true;
            self.shared.wake.notify_all();
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        // Only now may the surface (and its window) go, on this thread.
        let _ = Arc::strong_count(&self.surface);
    }
}

/// When the presenter copies: `lead` before the refresh after the one at
/// `refresh`, and never earlier than a quarter period after it.
fn copy_at(refresh: Instant, period: Duration, lead: Duration) -> Instant {
    refresh + period.saturating_sub(lead.min(period * 3 / 4))
}

/// The lead after a present `interval` after the last: a missed refresh
/// (over one and a half periods) widens it; `SETTLE` on-time presents in a
/// row narrow it.
fn adapt(lead: Duration, on_time: &mut u32, interval: Duration, period: Duration) -> Duration {
    if interval > period * 3 / 2 {
        *on_time = 0;
        (lead + LEAD_STEP).min(period * 3 / 4)
    } else {
        *on_time += 1;
        if *on_time >= SETTLE {
            *on_time = 0;
            lead.saturating_sub(LEAD_SHRINK).max(LEAD_MIN)
        } else {
            lead
        }
    }
}

fn present(
    shared: &Shared,
    surface: &wgpu::Surface<'static>,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) {
    // The presenter must wake on time for every refresh, ahead of the mesh
    // workers.
    horizon_threads::favour_current();
    let mut shown = 0u64;
    let mut last: Option<Instant> = None;
    let mut lead = LEAD;
    let mut on_time = 0u32;

    loop {
        {
            let mut state = lock(shared);
            loop {
                if state.stop {
                    return;
                }
                // Nothing to show yet: wait rather than hold a drawable.
                if !state.paused && state.source.is_some() {
                    break;
                }
                state = shared
                    .wake
                    .wait(state)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
            state.busy = true;
        }
        let done = |stale: bool| {
            let mut state = lock(shared);
            state.busy = false;
            state.stale |= stale;
            shared.wake.notify_all();
        };
        // Blocks until the display frees a drawable: a refresh.
        let frame = match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated
            | wgpu::CurrentSurfaceTexture::Lost
            | wgpu::CurrentSurfaceTexture::Validation => {
                done(true);
                std::thread::sleep(Duration::from_millis(4));
                continue;
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                done(false);
                std::thread::sleep(Duration::from_millis(8));
                continue;
            }
        };
        let refresh = Instant::now();
        // Just in time: the newest frame shortly before the next refresh.
        let source = {
            let mut state = lock(shared);
            let at = copy_at(refresh, state.period, lead);
            loop {
                if state.stop || state.paused {
                    break None;
                }
                let now = Instant::now();
                if now >= at && state.generation != shown && state.source.is_some() {
                    shown = state.generation;
                    break state.source.clone();
                }
                let wait = if now < at {
                    at - now
                } else {
                    Duration::from_millis(50)
                };
                state = shared
                    .wake
                    .wait_timeout(state, wait)
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .0;
            }
        };
        let Some(source) = source else {
            drop(frame);
            done(false);
            continue;
        };
        if source.size() == frame.texture.size() && source.format() == frame.texture.format() {
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Mailbox copy"),
            });
            encoder.copy_texture_to_texture(
                source.as_image_copy(),
                frame.texture.as_image_copy(),
                source.size(),
            );
            queue.submit([encoder.finish()]);
            queue.present(frame);
            let now = Instant::now();
            let mut state = lock(shared);
            if let Some(last) = last {
                state.intervals.record(now - last);
                lead = adapt(lead, &mut on_time, now - last, state.period);
            }
            state.lead = lead;
            state.presents += 1;
            last = Some(now);
        } else {
            drop(frame);
        }
        done(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_a_lead_before_the_next_refresh() {
        let refresh = Instant::now();
        let at60 = copy_at(refresh, Duration::from_micros(16_667), LEAD);
        assert_eq!(at60 - refresh, Duration::from_micros(12_667));
        // Never sooner than a quarter period after the refresh.
        let at240 = copy_at(refresh, Duration::from_micros(4_000), LEAD);
        assert_eq!(at240 - refresh, Duration::from_micros(1_000));
    }

    #[test]
    fn misses_widen_the_lead_and_on_time_presents_narrow_it() {
        let period = Duration::from_micros(16_667);
        let mut on_time = 0;
        let lead = adapt(LEAD, &mut on_time, period * 2, period);
        assert_eq!(lead, LEAD + LEAD_STEP);
        let mut narrowed = lead;
        for _ in 0..SETTLE {
            narrowed = adapt(narrowed, &mut on_time, period, period);
        }
        assert_eq!(narrowed, lead - LEAD_SHRINK);
        // Bounded both ways.
        let mut wide = LEAD;
        for _ in 0..100 {
            wide = adapt(wide, &mut on_time, period * 3, period);
        }
        assert_eq!(wide, period * 3 / 4);
        let mut narrow = LEAD_MIN;
        for _ in 0..SETTLE {
            narrow = adapt(narrow, &mut on_time, period, period);
        }
        assert_eq!(narrow, LEAD_MIN);
    }
}
