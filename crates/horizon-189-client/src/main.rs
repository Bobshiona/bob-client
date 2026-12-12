//! Native Protocol 47 client entry. World and gameplay integration follow the
//! transport and platform gates recorded in HANDOFF.md.
#![forbid(unsafe_code)]

mod arena;
mod art;
mod audio;
mod bindings;
mod bridge;
mod chat;
mod clouds;
mod combo;
mod lyrics;
mod now_playing;
mod ui_motion;

/// Low Fire: how much lower the first-person fire overlay sits, in view
/// units (vanilla draws it 0.3 below centre).
const LOW_FIRE: f32 = 0.15;
mod connection;
mod container_input;
mod controls_screen;
mod cosmetics;
mod cosmetics_sync;
mod debug;
mod emote_music;
mod emote_picker;
mod entity_cull;
mod fight_mode;
mod frame_stats;
mod framed_art;
mod gameplay;
mod glass;
mod greedy;
mod hand;
mod hand_anim;
mod hardness;
mod head_items;
mod hud;
mod hud_mods;
mod hypixel;
mod importer;
mod inventory;
mod item_data;
mod items;
mod keyboard;
mod launcher;
mod locker;
mod mailbox;
mod menu;
mod mesh_priority;
mod models;
mod mods;
mod motion_blur;
mod network;
mod nick;
mod options;
mod outline;
mod pacing;
mod packs;
mod packs_screen;
mod particles;
mod pause;
mod pvp_metrics;
mod radial;
mod render_regions;
mod renderer;
mod scene;
#[cfg(test)]
mod scene_tests;
mod scheduling;
mod scoreboard;
mod screenshot;
mod settings;
mod shadows;
mod skin3d;
mod skins;
mod sky;
mod startup;
mod stats;
mod status;
mod style;
mod sysfont;
mod terrain;
mod terrain_bindings;
mod timers;
mod tooltip;
mod trace_bench;
mod ui;
mod updater;
mod upscale;
mod view;
mod view_walk;
mod watchdog;
mod waypoints;
mod weather;
mod wheel;
mod workshop_art;

use horizon_client_platform::is_quit_shortcut_down;

/// mimalloc keeps a heap per thread, so the network, mesh and audio threads never wait on
/// each other's allocations; it counts them in an `alloc-count` build.
#[global_allocator]
static ALLOCATOR: horizon_threads::GameAllocator = horizon_threads::GAME_ALLOCATOR;
use bindings::Bind;
use horizon_physics_189::player::{EYE_HEIGHT, Keys};
use horizon_protocol_47::play::PositionLook;
use keyboard::Keyboard;
use renderer::Renderer;
use std::{
    error::Error,
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{DeviceEvent, DeviceId, ElementState, MouseButton, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, ModifiersState, PhysicalKey},
    window::{CursorGrabMode, Window, WindowId},
};

/// `BossStatus.setBossStatus`, set as `RenderWither` and `RenderDragon`
/// draw: the nearest wither or ender dragon within 64 blocks, its name
/// (the custom name, or the mob's) and health over its maximum.
fn boss_status(
    entities: &[(i32, horizon_world_189::entities::Entity)],
    feet: [f64; 3],
) -> Option<(String, f32)> {
    use horizon_world_189::entities::Kind;
    entities
        .iter()
        .filter_map(|(_, e)| {
            let (name, max) = match e.kind {
                Kind::Mob(64) => ("Wither", 300.0),
                Kind::Mob(63) => ("Ender Dragon", 200.0),
                _ => return None,
            };
            let d2: f64 = (0..3).map(|a| (e.position[a] - feet[a]).powi(2)).sum();
            (d2 < 64.0 * 64.0).then(|| {
                let name = e.custom_name.clone().unwrap_or_else(|| name.to_owned());
                (d2, name, e.health / max)
            })
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, name, health)| (name, health))
}

/// `host`, or `host:port` off the default port.
fn address_of(server: Option<&network::Config>) -> String {
    server.map_or_else(String::new, |s| {
        if s.port == 25565 {
            s.host.clone()
        } else {
            format!("{}:{}", s.host, s.port)
        }
    })
}

/// Victory Cam's pose and length.
/// Weather Mood's strongest pull of the sky toward the song's colour.
const MOOD_STRENGTH: f32 = 0.22;

/// A cover's accent (0xRRGGBB) as a sky colour: kept bright and not too
/// saturated, so the world still reads.
fn sky_mood(accent: u32) -> [f32; 3] {
    let c = [(accent >> 16) & 255, (accent >> 8) & 255, accent & 255].map(|v| v as f32 / 255.0);
    let luma = c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11;
    c.map(|v| (luma + (v - luma) * 0.8 + 0.15).clamp(0.0, 1.0))
}

/// Weather Mood: the sky and fog pulled `amount` of the way toward `colour`,
/// at the sky's own brightness so night stays night.
fn tint_sky(state: &mut sky::State, colour: [f32; 3], amount: f32) {
    for c in [&mut state.sky, &mut state.fog] {
        let luma = c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11;
        let shade = colour[0] * 0.3 + colour[1] * 0.59 + colour[2] * 0.11;
        let scaled = colour.map(|v| v * luma / shade.max(0.05));
        *c = std::array::from_fn(|i| (c[i] + (scaled[i] - c[i]) * amount).clamp(0.0, 1.0));
    }
}

/// Victory Cam's poses, one per win in turn.
const VICTORY_POSES: [&str; 4] = [
    "emote_sky_point",
    "emote_double_bi",
    "emote_rip_the_shirt",
    "emote_most_muscular",
];
const VICTORY_SECONDS: f32 = 3.2;

/// A win title: VICTORY, in any colours.
fn victory_title(text: &str) -> bool {
    let mut plain = String::new();
    let mut skip = false;
    for c in text.chars() {
        if skip {
            skip = false;
        } else if c == '\u{a7}' {
            skip = true;
        } else {
            plain.push(c);
        }
    }
    plain.trim().to_uppercase().starts_with("VICTORY")
}

/// Victory Cam's look `t` seconds in: from the player's side round to
/// their face, slowing to a stop, looking a little down.
fn victory_orbit(yaw: f32, t: f32) -> (f32, f32) {
    let u = (t / VICTORY_SECONDS).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - u).powi(3);
    (yaw + 60.0 + 140.0 * ease, 14.0 - 6.0 * ease)
}

/// Freelook's own camera look, and the perspective it came from.
#[derive(Clone, Copy, Debug)]
struct Freelook {
    yaw: f32,
    pitch: f32,
    restore: u8,
}

/// How long a request popup stays up.
const POPUP_LIFE: Duration = Duration::from_secs(12);

struct App {
    renderer: Option<Renderer>,
    /// Last requested windowed size; fullscreen clears this for restoration on exit.
    applied_window_size: Option<[u32; 2]>,
    keyboard: Keyboard,
    captured: bool,
    focused: bool,
    /// The window cannot be seen (minimized, covered, another Space).
    occluded: bool,
    /// Alt+F3's lagometer: frame-to-frame times and when this frame began.
    frame_timer: Box<debug::FrameTimer>,
    last_frame: Option<Instant>,
    /// Raw Input: GameController's unaccelerated mouse motion, while on.
    raw_mouse: Option<horizon_threads::raw_mouse::RawMouse>,
    /// When the display's refresh rate was last read (it can change without the
    /// window moving: a monitor plugged in, a rate picked in System Settings).
    display_checked: Instant,
    auto_captured: bool,
    /// Raw pointer deltas since the last frame, in AppKit points (y down).
    mouse: (f64, f64),
    skip_motion: bool,
    cursor: (f64, f64),
    menu_open: bool,
    sensitivity: f32,
    view_distance: u8,
    frames: u64,
    /// The six 8 KB sample rings and the lagometer are boxed: inline they
    /// made up most of `App`, so any size change elsewhere shifted the hot
    /// fields and rings together and moved CPU p99 (HANDOFF 154/157/161).
    frame_stats: Box<frame_stats::FrameStats>,
    /// Present-to-present times in smoke runs: the frame pacing.
    frame_intervals: Box<frame_stats::FrameStats>,
    /// Just-in-time vsync pacing, and (smoke runs) each frame's input age
    /// when shown.
    pacer: pacing::Pacer,
    /// Automatic Max FPS (two frames in flight) when uncapped.
    auto_in_flight: Box<pacing::AutoInFlight>,
    jit: bool,
    input_ages: Box<frame_stats::FrameStats>,
    /// When the pacer asked for the redraw now pending.
    planned: Option<Instant>,
    last_present: Option<Instant>,
    smoke_frames: Option<u64>,
    started: Instant,
    next_frame: Instant,
    /// Redraw cadence, just under the display's refresh period so the vsync
    /// drawable queue sets the rate.
    frame_period: Duration,
    failure: Option<String>,
    assets: Option<std::path::PathBuf>,
    capture: Option<std::path::PathBuf>,
    server: Option<network::Config>,
    connection: connection::Screen,
    bridge: bridge::Trainer,
    /// `--smoke-bridge`: replay a sample bridge each frame.
    smoke_bridge: bool,
    /// Lyrics: the Mac's Now Playing reader (while a style is on), what
    /// changed when, this frame's line, and when you last fought.
    music: Option<now_playing::Player>,
    /// Weather Mood: the playing song's cover colour, and the tint eased
    /// toward it (colour and strength).
    mood_target: Option<[f32; 3]>,
    mood: ([f32; 3], f32, Option<Instant>),
    lyric_display: lyrics::Display,
    lyric_view: Option<lyrics::View>,
    /// The Hide Lyrics key's toggle.
    lyrics_hidden: bool,
    fight: (Option<std::time::Instant>, u32, f32),
    /// Fade and deferred-save state stay off App’s inline hot data.
    fight_mode: Box<fight_mode::State>,
    /// `--smoke-lyrics`: a sample song instead of the Mac's.
    smoke_lyrics: Option<std::time::Instant>,
    /// `--smoke-emote`: an emote held at one moment, for captures.
    smoke_emote: Option<(String, f32)>,
    /// `--smoke-inspect`: the held item's inspect held at one moment.
    smoke_inspect: Option<f32>,
    /// `BOB_SMOKE_SEQ=COUNT:FPS` with `--capture`: once ready, capture COUNT
    /// frames (NAME-000.png ...) stepping the held emote or inspect by 1/FPS
    /// seconds each, for animation previews from one launch.
    smoke_seq: Option<(u32, u32, f32)>,
    /// Publishes our cosmetics and fetches other Bob players'.
    cosmetics_sync: cosmetics_sync::Sync,
    /// The emote wheel while its key is held: mouse travel since it opened.
    emote_picker: Option<Box<emote_picker::Picker>>,
    /// The perspective to return to when an emote ends.
    emote_camera: Option<u8>,
    /// Victory Cam: when it began, the perspective to return to, and the
    /// facing it circles from.
    victory: Option<(Instant, u8, f32, &'static str)>,
    /// Wins seen this session, to turn through the poses.
    wins: usize,
    /// Victory Cam's look this frame.
    victory_now: Option<(f32, f32)>,
    /// The dance's beat last seen, for Emote Stage's bursts on each bar.
    stage_beat: Option<u32>,
    /// The emote whose music is playing.
    emote_music: Option<&'static str>,
    /// A chest window is open, and whether it was a chest block being opened
    /// (Hypixel's chest menus are not).
    chest_window: bool,
    chest_action: bool,
    network: Option<network::Network>,
    chat: chat::Chat,
    hud: hud::Hud,
    modifiers: ModifiersState,
    clipboard: Option<arboard::Clipboard>,
    gui_scale: u32,
    /// Wheel and trackpad notches (trackpad debouncing for the hotbar).
    wheel: wheel::Wheel,
    smoke_chat: Option<String>,
    /// The player-list key, held with no screen open.
    tab_held: bool,
    smoke_tab: bool,
    smoke_inventory: bool,
    smoke_menu: bool,
    /// `--smoke-fps-limit`: a smoke run that keeps the frame limit it was
    /// given (uncapped stutter runs) instead of following the display.
    smoke_limited: bool,
    smoke_menu_tab: Option<usize>,
    smoke_menu_focus: Option<usize>,
    /// Validation only: draw the fire overlay as if burning.
    smoke_burning: bool,
    smoke_mod_settings: bool,
    smoke_video_bottom: bool,
    smoke_hud_editor: bool,
    smoke_armor_hud: bool,
    smoke_settings: bool,
    smoke_sounds: bool,
    smoke_skin: bool,
    smoke_controls: bool,
    smoke_chat_settings: bool,
    smoke_video_settings: bool,
    smoke_stats: bool,
    smoke_packs: bool,
    smoke_pack_reload: bool,
    smoke_pause: bool,
    smoke_pitch: Option<f32>,
    bench: bool,
    /// Smoothed CPU cost of a frame for the FPS card.
    frame_time: pvp_metrics::FrameTime,
    bench_gpu: Box<frame_stats::FrameStats>,
    bench_cpu: Box<frame_stats::FrameStats>,
    bench_wall: Box<frame_stats::FrameStats>,
    bench_last: Option<Instant>,
    /// `--watchdog`: the scripted parity session.
    watchdog: Option<watchdog::Watchdog>,
    /// `--bench-trace` statistics, by phase.
    trace_bench: Option<trace_bench::TraceBench>,
    container_pointer: container_input::Pointer,
    particles: particles::Particles,
    /// The last client tick particles advanced to.
    particle_tick: u64,
    player_epoch: u64,
    world_epoch: u64,
    view_bobbing: bool,
    /// F1, F3 and F5.
    view: view::View,
    /// F2: where screenshots go, and the worker's results for chat.
    screenshot_dir: Option<std::path::PathBuf>,
    /// `--resource-pack`: this run's packs instead of the selected ones.
    pack_override: Vec<std::path::PathBuf>,
    /// A registry building over a newly chosen pack stack.
    pack_reload: Option<std::sync::mpsc::Receiver<Result<Arc<terrain::Registry>, String>>>,
    /// The sound engine; silent until the window opens, or with
    /// `HORIZON_NO_AUDIO`.
    audio: audio::Audio,
    screenshots: (
        std::sync::mpsc::Sender<Result<String, String>>,
        std::sync::mpsc::Receiver<Result<String, String>>,
    ),
    smoke_screenshot: bool,
    /// `orientCamera`'s block traces.
    camera_rays: horizon_physics_189::raycast::Raycaster,
    /// F3: meshes uploaded in all, the CPU's name (read once), and section
    /// rebuilds over the last second (`RenderChunk.renderChunksUpdated`).
    meshes_applied: u64,
    cpu_name: Option<String>,
    rebuilds: (Instant, u64, u32),
    fov: f32,
    metrics: pvp_metrics::Metrics,
    settings: settings::Settings,
    /// Zoom factor applied to the FOV, eased toward its target.
    zoom: f32,
    zoom_at: Instant,
    /// Toggle Sprint / Toggle Sneak latches.
    sprint_latched: bool,
    sneak_latched: bool,
    /// Freelook while its key is held: the camera's own look and the
    /// perspective to go back to.
    freelook: Option<Freelook>,
    stopwatch: timers::Stopwatch,
    cooldowns: timers::Cooldowns,
    /// Markers placed by this player and Bob teammates.
    markers: Vec<waypoints::Marker>,
    /// Request Popups: the latest request and when it came.
    popup: Option<(hypixel::Request, Instant)>,
    /// AutoGG: when it last spoke, so a game's end lines say it once.
    gg_said: Option<Instant>,
    /// Quickplay's wheel while its key is held: where the mouse aims.
    quickplay_wheel: Option<[f64; 2]>,
    /// The open wheel's page (the scroll wheel turns it).
    wheel_page: usize,
    /// 1.7 Animations: when the attack button was pressed while using an
    /// item (vanilla 1.8 ignores it, so nothing is sent); the hand swings.
    using_swing: Option<Instant>,
    /// Item Inspect: the item id being shown off and when it started.
    inspect: Option<(i16, Instant)>,
    /// Throw Animation: the stack just dropped and when.
    thrown: Option<(horizon_protocol_47::nbt::Item, Instant)>,
    /// Kill Effects: the player last near the crosshair (feet) and when,
    /// and an effect waiting for the next frame to place it.
    kill_target: Option<([f64; 3], Instant)>,
    pending_kill: Option<u8>,
    /// Kill Streaks: kills in a row this life and the last one's time; a
    /// banner waiting for the next frame.
    kill_streak: (u32, Option<Instant>),
    pending_streak: Option<u32>,
    /// Active Mods' names this frame.
    active_mods: Vec<String>,
    /// Target HUD: the player last hit, and when.
    last_hit: Option<(i32, Instant)>,
    /// Combo Ink: where the last stroke ended, when, and the combo so far.
    ink: Option<([f64; 3], Instant, u32)>,
    /// The fullbright state the terrain was last meshed with.
    fullbright: bool,
    /// The Clear Glass mode the resources were last loaded with.
    clear_glass: u8,
    menu: menu::Menu,
    /// The Escape game menu and settings.
    pause: pause::Pause,
    /// The installed app's launcher screen, shown while not in a world.
    /// Boxed so `App`'s in-game layout never depends on the launcher's
    /// size: a 16-byte change to `Launcher` once doubled the game's CPU
    /// frame-time tail (HANDOFF 155, 157).
    launcher: Option<Box<launcher::Launcher>>,
    /// The launcher's live scene.
    /// Boxed for the same reason as `launcher`.
    arena: Option<Box<arena::Arena>>,
    updater: Option<updater::Updater>,
    /// Started by the launcher: leaving the game reopens it.
    from_launcher: bool,
    /// Play was pressed during an update: hidden until it is installed.
    closing: bool,
    /// Per-frame block targeting for the outline (no entities: the tick's
    /// own ray says when an entity is aimed at).
    selector: horizon_physics_189::raycast::Raycaster,
    no_entities: horizon_world_189::entities::Entities,
    /// HUD card rectangles from the last frame, for the layout editor.
    hud_rects: Vec<(settings::HudKind, [f32; 4])>,
}

/// What one frame reads from the simulation, under one lock.
struct Snapshot {
    view: Arc<inventory::View>,
    swing: Option<u8>,
    vitals: gameplay::Vitals,
    game_mode: u8,
    experience: (f32, i32),
    hardcore: bool,
    inbox: Vec<network::ChatEvent>,
    scoreboard: Arc<scoreboard::Scoreboard>,
    tab: Arc<scoreboard::TabList>,
    username: String,
    encrypted: bool,
    hand: hand::Tracked,
    effects: Vec<(i32, bool)>,
    /// Combo Counter's hits in a row, as of this frame.
    combo: u32,
    tnt_fuse: Option<u32>,
    placed: u32,
    sneaking: bool,
    own: Option<(u128, Arc<horizon_protocol_47::player_list::Profile>)>,
    entity_id: i32,
    player_epoch: u64,
    world_epoch: u64,
    cracks: Vec<([i32; 3], horizon_world_189::BlockState, u8)>,
    visuals: Vec<particles::Event>,
    breaks: Vec<([i32; 3], horizon_world_189::BlockState)>,
    sounds: Vec<network::Sound>,
    armor: [Option<horizon_protocol_47::nbt::Item>; 4],
    potions: Vec<(u8, i8, i32)>,
    current: [f64; 3],
    aiming_entity: bool,
    own_body: Option<horizon_world_189::entities::Entity>,
    difficulty: u8,
    time_of_day: i64,
    flat: bool,
    weather: sky::Weather,
    reduced_debug: bool,
    stats: Option<Arc<Vec<(String, i32)>>>,
}

impl App {
    fn disconnected(&mut self, event_loop: &ActiveEventLoop, reason: String) {
        if self.smoke_frames.is_some() {
            self.fail(event_loop, reason);
            return;
        }
        eprintln!("NETWORK_DISCONNECTED {reason}");
        if let Some(picker) = &mut self.emote_picker {
            picker.open = false;
        }
        self.release_cursor();
        self.network.take();
        if let Some(renderer) = &mut self.renderer {
            renderer.clear_world();
        }
        self.audio.stop_all();
        self.chat = chat::Chat::default();
        self.hud = hud::Hud::default();
        self.particles = particles::Particles::default();
        self.metrics = pvp_metrics::Metrics::default();
        self.player_epoch = 0;
        self.world_epoch = 0;
        self.menu_open = false;
        self.auto_captured = false;
        self.wheel.reset();
        self.connection.lost(reason);
    }

    fn reconnect(&mut self, event_loop: &ActiveEventLoop) {
        if !self.connection.disconnected() {
            return;
        }
        let config = self.server.clone();
        let registry = self.renderer.as_ref().and_then(|r| r.registry.clone());
        if let (Some(config), Some(registry)) = (config, registry) {
            self.connection.connecting();
            eprintln!("NETWORK_RECONNECTING");
            let mut config = config;
            config.skin_parts = self.settings.skin_parts;
            config.chat = (self.settings.chat.visibility, self.settings.chat.colors);
            match network::Network::start(config, registry) {
                Ok(network) => self.network = Some(network),
                Err(error) => self.disconnected(event_loop, error.to_string()),
            }
        }
    }

    /// Apply the video settings: FOV, sensitivity and bobbing at once,
    /// render distance to the fog and the server, GUI scale and fullscreen.
    fn apply_video(&mut self) {
        let video = self.settings.video;
        self.fov = video.fov;
        self.sensitivity = video.sensitivity;
        self.view_bobbing = video.view_bobbing;
        self.gui_scale = video.gui_scale;
        crate::scene::FOG_CULLING.store(video.fog_culling, std::sync::atomic::Ordering::Relaxed);
        if let Some(registry) = self.renderer.as_ref().and_then(|r| r.registry.as_ref())
            && registry.set_fancy_graphics(video.fancy_graphics)
        {
            eprintln!("GRAPHICS fancy={}", video.fancy_graphics);
        }
        // After a pack reload the meshers still hold the registry they
        // started with.
        if let Some(network) = &self.network {
            network.registry.set_fancy_graphics(video.fancy_graphics);
        }
        if video.render_distance != self.view_distance {
            self.view_distance = video.render_distance;
            if let Some(network) = &self.network
                && let Ok(mut shared) = network.shared.lock()
            {
                shared.view_distance = Some(video.render_distance);
            }
            if let Some(server) = &mut self.server {
                server.view_distance = video.render_distance;
            }
        }
        if let Some(renderer) = &mut self.renderer {
            renderer.set_view_distance(video.render_distance);
            renderer.set_gui_scale(video.gui_scale);
            renderer.set_render_scale(video.render_scale);
            renderer.set_mipmaps(video.mipmaps);
            let window_size = window_size_request(
                &mut self.applied_window_size,
                &video,
                self.bench,
                self.smoke_frames.is_some(),
            );
            if renderer.window.fullscreen().is_some() != video.fullscreen {
                renderer.window.set_fullscreen(
                    video
                        .fullscreen
                        .then_some(winit::window::Fullscreen::Borderless(None)),
                );
            }
            if let Some([width, height]) = window_size {
                let _ = renderer
                    .window
                    .request_inner_size(winit::dpi::LogicalSize::new(width, height));
            }
        }
    }

    fn pause_click(&mut self, event_loop: &ActiveEventLoop, click: pause::Click) {
        match click {
            pause::Click::Changed => {
                self.apply_video();
                self.audio.set_volumes(self.settings.sound);
                self.save_settings();
            }
            pause::Click::Mods => self.menu.toggle(),
            pause::Click::Stats => self.request_stats(),
            pause::Click::ChatSettings => {
                self.save_settings();
                if let Some(network) = &self.network
                    && let Ok(mut shared) = network.shared.lock()
                {
                    shared.chat = Some((self.settings.chat.visibility, self.settings.chat.colors));
                }
            }
            pause::Click::SkinParts => {
                self.save_settings();
                if let Some(network) = &self.network
                    && let Ok(mut shared) = network.shared.lock()
                {
                    shared.skin_parts = Some(self.settings.skin_parts);
                }
            }
            pause::Click::Packs => {
                self.save_settings();
                self.reload_packs();
            }
            pause::Click::OpenFolder => {
                // GuiScreenResourcePacks: `open` on the folder (made if missing).
                if let Some(folder) = packs::directory()
                    && std::fs::create_dir_all(&folder).is_ok()
                    && let Err(error) = std::process::Command::new("/usr/bin/open")
                        .arg(&folder)
                        .spawn()
                {
                    eprintln!("PACKS_FOLDER_FAILED {error}");
                }
            }
            pause::Click::Leave => {
                if self.pause.leave_to_launcher {
                    self.back_to_launcher(event_loop);
                } else {
                    event_loop.exit();
                }
            }
            pause::Click::Resume | pause::Click::Nothing => {}
        }
    }

    /// Build a registry over the selected packs off the main thread; the
    /// frame loop swaps it in when it lands.
    /// `GuiStats.initGui`: ask the server (C16 action 1) and show
    /// "Downloading" until its S37 reply.
    fn request_stats(&mut self) {
        if let Some(network) = &self.network
            && let Ok(mut shared) = network.shared.lock()
        {
            shared.stats = None;
            shared.request_stats = true;
        }
        self.pause.stats = None;
    }

    fn reload_packs(&mut self) {
        let Some(jar) = self.assets.clone() else {
            return;
        };
        let packs = packs::selected(&self.settings.resource_packs);
        let (send, receive) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("Resource reload".into())
            .spawn(move || {
                let result = terrain::Registry::open_with_packs(&jar, &packs)
                    .map(Arc::new)
                    .map_err(|error| error.to_string());
                let _ = send.send(result);
            });
        match spawned {
            Ok(_) => self.pack_reload = Some(receive),
            Err(error) => eprintln!("PACKS_RELOAD_FAILED {error}"),
        }
    }

    /// A finished pack reload: swap the registry into the renderer.
    fn finish_pack_reload(&mut self) {
        let Some(result) = self.pack_reload.as_ref().and_then(|r| r.try_recv().ok()) else {
            return;
        };
        self.pack_reload = None;
        match result {
            Ok(registry) => {
                self.open_audio();
                registry.set_fancy_graphics(self.settings.video.fancy_graphics);
                let swapped = self
                    .renderer
                    .as_mut()
                    .is_some_and(|renderer| renderer.reload_resources(registry));
                eprintln!(
                    "PACKS_RELOADED packs={} swapped={swapped}",
                    self.settings.resource_packs.len()
                );
            }
            Err(error) => eprintln!("PACKS_RELOAD_FAILED {error}"),
        }
    }

    /// The sound engine over the selected packs and the launcher's assets
    /// beside the game jar (`.../minecraft/versions/1.8.9/1.8.9.jar`).
    fn open_audio(&mut self) {
        if std::env::var_os("HORIZON_NO_AUDIO").is_some() {
            return;
        }
        let assets = self
            .assets
            .as_deref()
            .and_then(|jar| jar.ancestors().nth(3))
            .map(|minecraft| minecraft.join("assets"));
        let packs = if self.pack_override.is_empty() {
            packs::selected(&self.settings.resource_packs)
        } else {
            self.pack_override.clone()
        };
        let sources = audio::Sources::open(assets.as_deref(), &packs);
        self.audio = audio::Audio::new(sources, self.settings.sound);
    }

    /// The launcher is on screen: no world and no connection screen.
    fn launcher_shown(&self) -> bool {
        self.launcher.is_some() && self.network.is_none() && !self.connection.active()
    }

    fn launcher_action(&mut self, event_loop: &ActiveEventLoop, action: Option<launcher::Action>) {
        match action {
            Some(launcher::Action::Play(host, port)) => self.launch_game(event_loop, &host, port),
            Some(launcher::Action::Restart)
                if self.updater.as_ref().is_some_and(updater::Updater::restart) =>
            {
                event_loop.exit();
            }
            Some(launcher::Action::Restart) | None => {}
        }
    }

    /// Play from the launcher: start the game as its own process with the
    /// signed-in account (or an offline "Player" for a server on this Mac)
    /// on its stdin, then close. While an update is still building, the
    /// launcher hides instead and closes once the update is installed.
    fn launch_game(&mut self, event_loop: &ActiveEventLoop, host: &str, port: u16) {
        let session = match self
            .launcher
            .as_deref()
            .and_then(launcher::Launcher::session)
        {
            Some(session) => session,
            None => match horizon_auth::Session::offline("Player", None) {
                Ok(session) => Arc::new(session),
                Err(error) => {
                    self.notice(error.to_string());
                    return;
                }
            },
        };
        let display = self.renderer.as_ref().and_then(|r| display_of(&r.window));
        if let Err(error) = spawn_game(
            &format!("{host}:{port}"),
            &options::handoff(&session),
            display.as_deref(),
        ) {
            self.notice(format!("Couldn't start the game: {error}"));
            return;
        }
        eprintln!("LAUNCHER_PLAY");
        if self.updating() {
            self.closing = true;
            if let Some(renderer) = &self.renderer {
                renderer.window.set_visible(false);
            }
        } else {
            event_loop.exit();
        }
    }

    /// An update is being checked or built.
    fn updating(&self) -> bool {
        matches!(
            self.updater.as_ref().map(updater::Updater::status),
            Some(updater::Status::Checking | updater::Status::Building(_))
        )
    }

    fn notice(&mut self, message: String) {
        if let Some(launcher) = &mut self.launcher {
            launcher.notice(message);
        }
    }

    /// The launcher changed a setting: apply display changes and save.
    fn settings_changed(&mut self, before: &settings::Settings) {
        if self.settings.video != before.video {
            self.apply_video();
        }
        self.save_settings();
    }

    /// The connection screen's second button: back to the launcher when it
    /// started this session, otherwise quit.
    fn quit_or_back(&mut self, event_loop: &ActiveEventLoop) {
        if self.connection.back {
            self.back_to_launcher(event_loop);
        } else {
            event_loop.exit();
        }
    }

    fn back_to_launcher(&mut self, event_loop: &ActiveEventLoop) {
        if self.from_launcher {
            reopen_launcher(
                self.renderer
                    .as_ref()
                    .and_then(|r| display_of(&r.window))
                    .as_deref(),
            );
            event_loop.exit();
            return;
        }
        if self.network.is_some() {
            self.disconnected(event_loop, String::new());
        }
        self.connection.close();
        self.server = None;
        self.release_cursor();
    }

    fn emote_picker_action(&mut self, action: emote_picker::Action) {
        use emote_picker::Action;
        match action {
            Action::None => return,
            Action::Close => {}
            Action::Play(id) => {
                cosmetics::play(Some(id));
                if let Some(picker) = &mut self.emote_picker {
                    picker.record(id);
                }
                // Face yourself while dancing, as in the original wheel.
                if self.view.perspective == 0 {
                    self.emote_camera = Some(0);
                    self.view.perspective = 2;
                }
            }
        }
        if let Some(picker) = &mut self.emote_picker {
            picker.open = false;
        }
    }

    /// A key from the window, or from the Watchdog script, which presses
    /// keys exactly where the keyboard does.
    fn key_input(
        &mut self,
        event_loop: &ActiveEventLoop,
        key: KeyCode,
        pressed: bool,
        repeat: bool,
        text: Option<&str>,
    ) {
        // `dispatchKeypresses`: F2 works over any screen.
        let binds = self.settings.bindings;
        if pressed
            && !repeat
            && binds.is(Bind::Screenshot, key)
            && let Some(renderer) = &mut self.renderer
        {
            renderer.screenshot = true;
        }
        // Minecraft.toggleFullscreen: F11 over any screen, saved.
        if pressed && !repeat && key == KeyCode::F11 && self.renderer.is_some() {
            self.settings.video.fullscreen = !self.settings.video.fullscreen;
            self.apply_video();
            self.save_settings();
            return;
        }
        if self.launcher_shown() {
            if pressed {
                if key == KeyCode::KeyQ && self.modifiers.super_key() {
                    event_loop.exit();
                    return;
                }
                let before = self.settings.clone();
                let action = self
                    .launcher
                    .as_mut()
                    .and_then(|launcher| launcher.key(key, text, &mut self.settings));
                if self.settings != before {
                    self.settings_changed(&before);
                }
                self.launcher_action(event_loop, action);
            }
            return;
        }
        if self.connection.active() {
            if pressed && !repeat {
                match self.connection.key_action(key, self.modifiers.super_key()) {
                    Some(connection::Action::Reconnect) => self.reconnect(event_loop),
                    Some(connection::Action::Quit) => self.quit_or_back(event_loop),
                    None => {}
                }
            }
            return;
        }
        if let Some(picker) = self.emote_picker.as_mut().filter(|picker| picker.open) {
            if pressed && key == KeyCode::KeyQ && self.modifiers.super_key() {
                event_loop.exit();
            } else if pressed && !self.modifiers.super_key() && !self.modifiers.control_key() {
                let action = picker.key(key, text);
                self.emote_picker_action(action);
            }
            return;
        }
        if self.chat.open {
            if !pressed {
                self.keyboard.release(key);
            } else if key == KeyCode::KeyQ
                && self.modifiers.super_key()
                && !self.modifiers.shift_key()
            {
                event_loop.exit();
            } else {
                self.chat_key(key, text);
            }
            return;
        }
        let screen = self.network.as_ref().is_some_and(|network| {
            network
                .shared
                .lock()
                .is_ok_and(|s| s.inventory.open || s.vitals.health <= 0.0)
        });
        let chat_key = binds.is(Bind::Chat, key);
        let command_key = binds.is(Bind::Command, key);
        if pressed
            && !repeat
            && !screen
            && !self.pause.active()
            && !self.menu.active()
            && self.network.is_some()
            && (chat_key || command_key)
            && self.settings.chat.visibility != 2
            && !self.modifiers.super_key()
        {
            self.open_chat(if command_key && !chat_key { "/" } else { "" });
            return;
        }
        // Right Shift opens the mod menu over the world; while it
        // or the HUD editor is up it takes every key.
        if pressed && !repeat && key == KeyCode::ShiftRight && !screen && self.network.is_some() {
            self.menu.toggle();
            if !self.menu.active() {
                self.save_settings();
            }
            return;
        }
        // The Cosmetics key opens the locker alone, and closes it again.
        if pressed && !repeat && binds.is(Bind::Cosmetics, key) && self.network.is_some() {
            if self.menu.locker_only() {
                self.menu.close();
                self.save_settings();
                return;
            }
            if !screen && !self.menu.active() {
                self.menu.open_locker();
                return;
            }
        }
        if self.menu.active() {
            // Typing searches the open menu; Escape clears the
            // search first, then closes.
            // Command-V pastes into the search like any macOS text field.
            let pasted = if pressed && key == KeyCode::KeyV && self.modifiers.super_key() {
                self.clipboard().and_then(|c| c.get_text().ok())
            } else {
                None
            };
            let used = pressed
                && match &pasted {
                    Some(pasted) => self.menu.key(key, Some(pasted), ModifiersState::empty()),
                    None => self.menu.key(key, text, self.modifiers),
                };
            if pressed && !used && !repeat && key == KeyCode::Escape {
                self.menu.close();
                self.save_settings();
            }
            if !pressed {
                self.keyboard.release(key);
            }
            return;
        }
        if self.pause.active() {
            if pressed && !repeat && self.pause.key(key, &mut self.settings) {
                self.save_settings();
            } else if pressed && !repeat && key == KeyCode::Escape {
                self.pause.back();
                self.save_settings();
            }
            if !pressed {
                self.keyboard.release(key);
            }
            return;
        }
        if binds.is(Bind::PlayerList, key) {
            self.tab_held = pressed && !screen;
        }
        if pressed && !repeat {
            let toggles = self.settings.toggles;
            let sprint = binds.is(Bind::Sprint, key)
                || (binds.is(Bind::Sprint, KeyCode::ControlLeft)
                    && matches!(key, KeyCode::ControlRight | KeyCode::AltLeft));
            if toggles.toggle_sprint && sprint {
                self.sprint_latched = !self.sprint_latched;
            }
            let mods = &self.settings.mods;
            if mods.on(mods::Mod::ToggleSneak) && binds.is(Bind::Sneak, key) && !screen {
                self.sneak_latched = !self.sneak_latched;
            }
            if binds.is(Bind::Freelook, key) && !screen && self.captured && self.freelook_allowed()
            {
                self.start_freelook();
            }
            if binds.is(Bind::Stopwatch, key)
                && !screen
                && self.settings.hud(settings::HudKind::Stopwatch).enabled
            {
                self.stopwatch.press(Instant::now());
            }
            if !screen && self.captured {
                if binds.is(Bind::Waypoint, key) {
                    self.waypoint_key();
                }
                if binds.is(Bind::Marker, key) && self.settings.mods.on(mods::Mod::Markers) {
                    self.place_marker();
                }
                if binds.is(Bind::Quickplay, key) && self.settings.mods.on(mods::Mod::Quickplay) {
                    self.quickplay_wheel = Some([0.0; 2]);
                    self.wheel_page = 0;
                }
                if self.settings.mods.on(mods::Mod::AutoText)
                    && let Some(slot) = (0..mods::AUTO_TEXTS as u8)
                        .find(|&slot| binds.is(Bind::AutoText(slot), key))
                {
                    let text = self.settings.mods.texts[usize::from(slot)].clone();
                    if !text.is_empty() {
                        self.say(text);
                    }
                }
                if key == KeyCode::KeyY && self.answer_popup(!self.modifiers.shift_key()) {
                    return;
                }
            }
            if binds.is(Bind::Lyrics, key) && !screen && self.settings.lyrics.style != 0 {
                self.lyrics_hidden = !self.lyrics_hidden;
            }
            if !screen && self.captured && self.network.is_some() {
                if binds.is(Bind::Emote, key) {
                    ui_motion::refresh();
                    self.emote_picker
                        .get_or_insert_with(emote_picker::Picker::new)
                        .show("");
                    self.quickplay_wheel = None;
                    self.menu_open = true;
                    self.release_cursor();
                    return;
                }
                if binds.is(Bind::EmoteQuickPlay, key) {
                    let picker = self
                        .emote_picker
                        .get_or_insert_with(emote_picker::Picker::new);
                    if let Some(id) = picker.quick_pick() {
                        self.emote_picker_action(emote_picker::Action::Play(id));
                    } else {
                        self.chat_notice("Play or favorite an emote in the Emote Library first.");
                    }
                    return;
                }
            }
            // Moving, jumping or sneaking ends an emote.
            if [
                Bind::Forward,
                Bind::Left,
                Bind::Back,
                Bind::Right,
                Bind::Jump,
                Bind::Sneak,
            ]
            .into_iter()
            .any(|bind| binds.is(bind, key))
            {
                cosmetics::play(None);
            }
        }
        if !pressed && binds.is(Bind::Freelook, key) {
            self.end_freelook();
        }
        if !pressed
            && binds.is(Bind::Quickplay, key)
            && let Some(aim) = self.quickplay_wheel.take()
            && let Some(i) = radial::pick_paged(aim, radial::QUICKPLAY.len(), self.wheel_page)
        {
            self.say(format!("/play {}", radial::QUICKPLAY[i].1));
        }
        if !repeat
            && !screen
            && self.captured
            && binds.is(Bind::Forward, key)
            && let Some(review) = &self.fight_mode.review
            && let Ok(mut review) = review.lock()
        {
            review.forward(pressed, Instant::now());
        }
        if pressed {
            self.keyboard.press(key, repeat);
        } else {
            self.keyboard.release(key);
        }
        if is_quit_shortcut_down(self.keyboard.state(), self.keyboard.held()) {
            event_loop.exit();
            return;
        }
        if pressed && !repeat {
            if self.network.is_some() {
                if key != KeyCode::F3 && self.keyboard.down(KeyCode::F3) {
                    match self.view.combo(key, screen) {
                        Some(view::Combo::ClearChat) => self.chat.clear(),
                        // F3+H saves the options, as vanilla does.
                        Some(view::Combo::AdvancedTooltips) => {
                            let t = &mut self.settings.toggles;
                            t.advanced_tooltips = !t.advanced_tooltips;
                            self.save_settings();
                        }
                        // Off the main thread here, swapped in when ready.
                        Some(view::Combo::ReloadResources) => self.reload_packs(),
                        Some(view::Combo::ReloadChunks) => {
                            if let Some(network) = &self.network
                                && let Ok(mut shared) = network.shared.lock()
                            {
                                shared.remesh = true;
                            }
                        }
                        None => {}
                    }
                }
                // F5's action follows its binding; F1 and F3 stay put.
                let view_key = if binds.is(Bind::Perspective, key) {
                    KeyCode::F5
                } else if key == KeyCode::F5 {
                    KeyCode::F24
                } else {
                    key
                };
                self.view.key(view_key, screen, self.modifiers.alt_key());
            }
            if let Some(network) = &self.network
                && let Ok(mut state) = network.shared.lock()
            {
                use gameplay::Action;
                let action = if state.vitals.health <= 0.0 {
                    // Enter stands in for the Respawn button, which
                    // GuiGameOver enables only after twenty ticks.
                    if matches!(key, KeyCode::Enter | KeyCode::NumpadEnter)
                        && self.hud.respawn_ready(self.tick())
                    {
                        Some(Action::Respawn)
                    } else {
                        None
                    }
                } else if state.inventory.open {
                    // GuiContainer.keyTyped: hotbar keys and Q act
                    // on the hovered slot.
                    let hovered = self.renderer.as_ref().and_then(|r| {
                        hud::hovered_slot(&state.inventory, r.layout, self.mouse_gui())
                    });
                    let digit = binds.hotbar(key);
                    let inventory_key = binds.is(Bind::Inventory, key);
                    let drop_key = binds.is(Bind::Drop, key);
                    match (key, hovered, digit) {
                        (_, _, _) if inventory_key || key == KeyCode::Escape => {
                            self.container_pointer.clear();
                            Some(Action::CloseInventory)
                        }
                        (_, Some(slot), Some(button)) if state.inventory.cursor.is_none() => {
                            Some(Action::Click {
                                slot,
                                mode: 2,
                                button,
                            })
                        }
                        (_, Some(slot), _) if drop_key => Some(Action::Click {
                            slot,
                            mode: 4,
                            button: u8::from(self.modifiers.control_key()),
                        }),
                        _ => None,
                    }
                } else {
                    // The binding order of Minecraft.runTick: drop, hotbar,
                    // inventory.
                    if binds.is(Bind::Inspect, key) {
                        if self.settings.mods.on(mods::Mod::ItemInspect)
                            && let Some(item) = &state.hand.item
                        {
                            self.inspect = Some((item.id, Instant::now()));
                        }
                        None
                    } else if binds.is(Bind::Drop, key) {
                        if self.settings.mods.on(mods::Mod::ThrowAnimation)
                            && let Some(item) = state.hand.item.clone()
                        {
                            self.thrown = Some((item, Instant::now()));
                        }
                        self.inspect = None;
                        Some(Action::Drop {
                            all: self.modifiers.control_key(),
                        })
                    } else if let Some(slot) = binds.hotbar(key) {
                        Some(Action::Select(slot))
                    } else if binds.is(Bind::Inventory, key) {
                        Some(Action::OpenInventory)
                    } else {
                        None
                    }
                };
                if let Some(action) = action
                    && state.input.actions.len() < 128
                {
                    state.input.actions.push_back(action);
                }
            }
            if key == KeyCode::Escape {
                // GuiIngameMenu, when no other screen is open.
                if !screen && self.network.is_some() {
                    self.pause.open();
                }
                self.release_cursor();
            }
        }
        self.publish_keys();
    }

    /// A mouse button from the window, or from the Watchdog script.
    fn mouse_input(&mut self, event_loop: &ActiveEventLoop, button: MouseButton, pressed: bool) {
        if self.launcher_shown() {
            if pressed
                && button == MouseButton::Left
                && let Some(layout) = self.renderer.as_ref().map(|r| r.layout)
            {
                let mouse = self.mouse_gui();
                let status = self
                    .updater
                    .as_ref()
                    .map_or(updater::Status::Off, updater::Updater::status);
                let before = self.settings.clone();
                let action = self.launcher.as_mut().and_then(|launcher| {
                    launcher.click(layout, mouse, &mut self.settings, &status)
                });
                if self.settings != before {
                    self.settings_changed(&before);
                }
                self.launcher_action(event_loop, action);
            }
            return;
        }
        if self.connection.active() {
            if pressed
                && button == MouseButton::Left
                && let Some(renderer) = &self.renderer
            {
                match self.connection.action_at(renderer.layout, self.mouse_gui()) {
                    Some(connection::Action::Reconnect) => self.reconnect(event_loop),
                    Some(connection::Action::Quit) => self.quit_or_back(event_loop),
                    None => {}
                }
            }
            return;
        }
        if self.emote_picker.as_ref().is_some_and(|picker| picker.open) {
            let mouse = self.mouse_gui();
            if pressed
                && button == MouseButton::Left
                && let (Some(renderer), Some(picker)) = (&self.renderer, &mut self.emote_picker)
            {
                let action = picker.click(renderer.layout, mouse);
                self.emote_picker_action(action);
            }
            return;
        }
        if self.pause.active() {
            if button == MouseButton::Left
                && let Some(layout) = self.renderer.as_ref().map(|r| r.layout)
            {
                if pressed {
                    let mouse = self.mouse_gui();
                    let click = self.pause.press(layout, mouse, &mut self.settings);
                    if std::mem::take(&mut self.pause.pressed) {
                        self.audio.play("gui.button.press", None, 1.0, 1.0);
                    }
                    self.pause_click(event_loop, click);
                } else if self.pause.release() {
                    self.save_settings();
                }
            }
            return;
        }
        if self.menu.active() {
            let mouse = self.mouse_gui();
            if button == MouseButton::Left
                && let Some(layout) = self.renderer.as_ref().map(|r| r.layout)
            {
                if !pressed {
                    if self.menu.release() {
                        self.save_settings();
                    }
                } else if self.menu.editing {
                    if self
                        .menu
                        .editor_click(layout, mouse, &mut self.settings, &self.hud_rects)
                    {
                        self.save_settings();
                    } else {
                        if !self.menu.press_art(layout, mouse, &self.settings) {
                            self.menu.press(mouse, &self.hud_rects);
                        }
                    }
                } else {
                    let video = self.settings.video;
                    let click = self.menu.click(layout, mouse, &mut self.settings);
                    if click != menu::Click::Nothing {
                        // Mipmap Levels reaches the renderer here.
                        if self.settings.video != video {
                            self.apply_video();
                        }
                        self.save_settings();
                    }
                    open_menu_packs(click, &mut self.pause, &self.settings);
                }
            }
            return;
        }
        if let Some(index) = match button {
            MouseButton::Left => Some(0),
            MouseButton::Right => Some(1),
            _ => None,
        } {
            let eligible = self.focused
                && self.captured
                && !self.chat.open
                && self.network.as_ref().is_some_and(|network| {
                    network
                        .shared
                        .lock()
                        .is_ok_and(|s| !s.inventory.open && s.vitals.health > 0.0)
                });
            self.metrics
                .button(index, pressed, eligible, self.started.elapsed());
        }
        let mouse = self.mouse_gui();
        if self.chat.open {
            if pressed
                && button == MouseButton::Left
                && let Some(registry) = self.renderer.as_ref().and_then(|r| r.registry.clone())
            {
                let height = self.renderer.as_ref().map_or(0.0, |r| r.layout.height);
                // Command-click copies the whole message.
                if self.modifiers.super_key()
                    && let Some(message) = self.chat.message_at(height, mouse)
                {
                    if let Some(clipboard) = self.clipboard() {
                        let _ = clipboard.set_text(message);
                    }
                    self.chat_notice("Message copied.");
                    return;
                }
                let request = self.chat.click(&registry.gui, height, mouse);
                self.chat_request(request);
            }
            return;
        }
        let layout = self.renderer.as_ref().map(|r| r.layout);
        let tick = self.tick();
        let death = layout.and_then(|layout| self.hud.death_button_at(layout, mouse, tick));
        if pressed && button == MouseButton::Left && death == Some(hud::DeathButton::TitleScreen) {
            event_loop.exit();
            return;
        }
        let mut open = false;
        if let Some(network) = &self.network
            && let Ok(mut state) = network.shared.lock()
        {
            open = state.inventory.open || state.vitals.health <= 0.0;
            if open {
                if let Some(layout) = layout {
                    if state.vitals.health <= 0.0 {
                        if pressed
                            && button == MouseButton::Left
                            && death == Some(hud::DeathButton::Respawn)
                            && state.input.actions.len() < 128
                        {
                            state.input.actions.push_back(gameplay::Action::Respawn);
                        }
                    } else if matches!(button, MouseButton::Left | MouseButton::Right)
                        && state.input.actions.len() < 128
                    {
                        // GuiContainer.mouseClicked: a slot, or -999
                        // outside the window to drop the carried stack.
                        let slot =
                            hud::hovered_slot(&state.inventory, layout, mouse).or_else(|| {
                                (!hud::inside_window(&state.inventory, layout, mouse))
                                    .then_some(-999)
                            });
                        let button = u8::from(button == MouseButton::Right);
                        let clicks = if pressed {
                            self.container_pointer.press(
                                &state.inventory,
                                slot,
                                button,
                                self.modifiers.shift_key(),
                                Instant::now(),
                            )
                        } else {
                            self.container_pointer
                                .release(&state.inventory, slot, button)
                        };
                        if !clicks.is_empty() && state.input.actions.len() < 128 {
                            let window = state.inventory.window;
                            state
                                .input
                                .actions
                                .push_back(gameplay::Action::ContainerGesture { window, clicks });
                        }
                    }
                }
            } else if self.captured {
                let action = match button {
                    MouseButton::Left => {
                        state.input.attack = pressed;
                        if pressed
                            && self.settings.toggles.old_animations
                            && state.hand.using.is_some()
                        {
                            self.using_swing = Some(Instant::now());
                        }
                        Some(gameplay::Action::Attack)
                    }
                    MouseButton::Right => {
                        state.input.using = pressed;
                        Some(gameplay::Action::Use)
                    }
                    _ => None,
                };
                if pressed
                    && let Some(action) = action
                    && state.input.actions.len() < 128
                {
                    state.input.actions.push_back(action);
                }
            }
        }
        if !open && !self.captured && pressed && button == MouseButton::Left {
            self.capture_cursor();
        }
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, error: impl ToString) {
        self.failure = Some(error.to_string());
        event_loop.exit();
    }

    /// `setIngameFocus`: lock and hide the cursor, discard the warp delta.
    fn capture_cursor(&mut self) {
        let Some(renderer) = &self.renderer else {
            return;
        };
        match renderer.window.set_cursor_grab(CursorGrabMode::Locked) {
            Ok(()) => {
                renderer.window.set_cursor_visible(false);
                self.captured = true;
                self.mouse = (0.0, 0.0);
                if let Some(raw) = &self.raw_mouse {
                    raw.take();
                }
                self.skip_motion = true;
                eprintln!("cursor_captured=true");
                self.publish_keys();
            }
            Err(error) => eprintln!("cursor_capture_failed={error}"),
        }
    }

    /// `setIngameNotInFocus`: release the cursor and unpress every key, as
    /// `KeyBinding.unPressAllKeys` does when a screen opens.
    /// Per-frame mod state: zoom easing, the frame cap's present mode and
    /// the fullbright remesh.
    fn update_mods(&mut self) {
        let toggles = self.settings.toggles;
        self.fight_mode.set_review(toggles.sprint_review);
        // Reuse the existing mods lock; review adds no idle lock acquisition.
        let cache = toggles.keep_chunks.then_some(self.view_distance);
        if let Some(network) = &self.network
            && let Ok(mut shared) = network.shared.lock()
        {
            if shared.sprint_review.is_some() != self.fight_mode.review.is_some() {
                shared.sprint_review.clone_from(&self.fight_mode.review);
            }
            if shared.chunk_cache != cache {
                shared.chunk_cache = cache;
            }
        }
        let now = Instant::now();
        let dt = now.duration_since(self.zoom_at).as_secs_f32().min(0.25);
        self.zoom_at = now;
        let zoom_key = self.settings.bindings.key(Bind::Zoom);
        let target = if toggles.zoom && self.captured && self.keyboard.down(zoom_key) {
            0.25
        } else {
            1.0
        };
        self.zoom = if toggles.smooth_zoom {
            self.zoom + (target - self.zoom) * (1.0 - (-dt * 14.0).exp())
        } else {
            target
        };
        if (self.zoom - target).abs() < 1e-3 {
            self.zoom = target;
        }
        self.menu.step(dt, &self.settings);
        self.pause.step(dt);
        let schedule = self.schedule();
        let vsync = schedule == pacing::Schedule::Vsync;
        // Uncapped, short frames get two in flight automatically.
        let max_fps = self.settings.video.max_fps
            || (schedule == pacing::Schedule::Timer(Duration::ZERO) && self.auto_in_flight.two);
        if let Some(renderer) = &mut self.renderer {
            renderer.bench = self.bench;
            renderer.display_period = self.frame_period;
            if renderer.set_vsync(vsync, max_fps) {
                self.pacer.reset_phase();
                self.planned = None;
                self.next_frame = now;
            }
        }
        let gamma = self.settings.video.gamma.to_bits();
        if toggles.fullbright != self.fullbright
            || gamma != terrain::GAMMA.load(std::sync::atomic::Ordering::Relaxed)
        {
            self.fullbright = toggles.fullbright;
            terrain::FULLBRIGHT.store(self.fullbright, std::sync::atomic::Ordering::Relaxed);
            terrain::GAMMA.store(gamma, std::sync::atomic::Ordering::Relaxed);
            if let Some(network) = &self.network
                && let Ok(mut shared) = network.shared.lock()
            {
                shared.remesh = true;
            }
        }
    }

    /// How frames are scheduled for the frame limit: benchmarks render back
    /// to back offscreen, smoke runs follow the display, and interactive
    /// frames preserve the requested limit in every window mode.
    fn schedule(&self) -> pacing::Schedule {
        if self.bench {
            return pacing::Schedule::Timer(Duration::ZERO);
        }
        if self.smoke_frames.is_some() {
            if self.smoke_limited {
                return pacing::schedule(self.settings.toggles.fps_limit);
            }
            return pacing::Schedule::Vsync;
        }
        let visibility = if self.occluded {
            pacing::Visibility::Hidden
        } else if self.focused {
            pacing::Visibility::Focused
        } else {
            pacing::Visibility::Unfocused
        };
        pacing::throttle(
            pacing::schedule(self.settings.toggles.fps_limit),
            visibility,
        )
    }

    /// The wait between redraws for the frame cap.
    fn redraw_period(&self) -> Duration {
        match self.schedule() {
            pacing::Schedule::Vsync => self.frame_period,
            pacing::Schedule::Timer(period) => period,
        }
    }

    fn save_settings(&self) {
        self.fight_mode.settings_pending.set(true);
        if fight_mode::blocked() {
            return;
        }
        self.fight_mode.settings_pending.set(false);
        if let Err(error) = self.settings.save() {
            eprintln!("SETTINGS_SAVE_FAILED {error}");
        }
    }

    fn release_cursor(&mut self) {
        if let Some(renderer) = &self.renderer {
            let _ = renderer.window.set_cursor_grab(CursorGrabMode::None);
            renderer.window.set_cursor_visible(true);
        }
        self.container_pointer.clear();
        self.metrics.release_input();
        self.captured = false;
        self.mouse = (0.0, 0.0);
        self.tab_held = false;
        self.fight_mode.review_gap();
        self.keyboard.clear();
        if let Some(network) = &self.network
            && let Ok(mut state) = network.shared.lock()
        {
            state.input.attack = false;
            state.input.using = false;
        }
        self.publish_keys();
    }

    /// `Minecraft.updateCounter` as a continuous tick count.
    /// A grey line in chat only this player sees.
    fn chat_notice(&mut self, text: &str) {
        if let Some(registry) = self.renderer.as_ref().and_then(|r| r.registry.clone()) {
            let tick = self.tick();
            self.chat
                .notice(&registry.gui, &format!("\u{a7}7{text}"), tick);
        }
    }

    /// Sends a chat line or command as if typed.
    fn say(&mut self, text: String) {
        if let Some(network) = &self.network
            && let Ok(mut state) = network.shared.lock()
            && state.chat_outbox.len() < 64
        {
            state.chat_outbox.push(network::Outgoing::Message(text));
        }
    }

    /// The joined address, `host` or `host:port`.
    fn server_address(&self) -> String {
        address_of(self.server.as_ref())
    }

    fn on_hypixel(&self) -> bool {
        mods::is_hypixel(&self.server_address())
    }

    /// Freelook's setting: 1 everywhere but Hypixel, 2 everywhere.
    fn freelook_allowed(&self) -> bool {
        match self.settings.mods.get(mods::Mod::Freelook) {
            1 => !self.on_hypixel(),
            2 => true,
            _ => false,
        }
    }

    fn start_freelook(&mut self) {
        if self.freelook.is_some() {
            return;
        }
        let (yaw, pitch) = self
            .network
            .as_ref()
            .and_then(|n| n.shared.lock().ok().map(|s| (s.yaw, s.pitch)))
            .unwrap_or_default();
        self.freelook = Some(Freelook {
            yaw,
            pitch,
            restore: self.view.perspective,
        });
        if self.view.perspective == 0 {
            self.view.perspective = 1;
        }
    }

    /// Victory Cam: the camera circles the player, who strikes a pose. The
    /// game is over when a win title shows (Duels, SkyWars, Bed Wars and
    /// the rest of Hypixel's modes all show VICTORY), so taking the view for
    /// three seconds costs nothing.
    fn start_victory(&mut self, at: Instant) {
        if self.victory.is_some() || !self.settings.mods.on(mods::Mod::VictoryCam) {
            return;
        }
        let yaw = self
            .network
            .as_ref()
            .and_then(|n| n.shared.lock().ok().map(|s| s.yaw))
            .unwrap_or_default();
        self.end_freelook();
        let pose = VICTORY_POSES[self.wins % VICTORY_POSES.len()];
        self.wins += 1;
        self.victory = Some((at, self.view.perspective, yaw, pose));
        self.view.perspective = 1;
        cosmetics::play(Some(pose));
    }

    /// The camera's look while Victory Cam runs, or None once it is over
    /// (the view and the pose are then put back).
    fn victory_look(&mut self) -> Option<(f32, f32)> {
        let (at, restore, yaw, pose) = self.victory?;
        let t = at.elapsed().as_secs_f32();
        if t >= VICTORY_SECONDS {
            self.victory = None;
            self.view.perspective = restore;
            if cosmetics::playing() == Some(pose) {
                cosmetics::play(None);
            }
            return None;
        }
        Some(victory_orbit(yaw, t))
    }

    fn end_freelook(&mut self) {
        if let Some(look) = self.freelook.take() {
            self.view.perspective = look.restore;
        }
    }

    /// The feet position and the block under the crosshair, if any.
    fn aimed_block(&self, reach: f64) -> Option<[i32; 3]> {
        let network = self.network.as_ref()?;
        let (eye, yaw, pitch) = {
            let s = network.shared.lock().ok()?;
            let mut eye = s.current;
            eye[1] += f64::from(EYE_HEIGHT);
            (eye, s.yaw, s.pitch)
        };
        let world = network.world.try_read().ok()?;
        let rad = |d: f32| f64::from(d).to_radians();
        let dir = [
            -rad(yaw).sin() * rad(pitch).cos(),
            -rad(pitch).sin(),
            rad(yaw).cos() * rad(pitch).cos(),
        ];
        let end = std::array::from_fn(|a| eye[a] + dir[a] * reach);
        let mut rays = horizon_physics_189::raycast::Raycaster::default();
        let hit = rays.trace_blocks(&world, eye, end)?;
        // A touch past the hit point lands inside the block.
        Some(std::array::from_fn(|a| {
            (hit[a] + dir[a] * 0.01).floor() as i32
        }))
    }

    /// Waypoints' key: add one here, or with Shift remove the nearest.
    fn waypoint_key(&mut self) {
        if !self.settings.mods.on(mods::Mod::Waypoints) {
            return;
        }
        if self.on_hypixel() {
            self.chat_notice("Waypoints are off on Hypixel.");
            return;
        }
        let Some(feet) = self
            .network
            .as_ref()
            .and_then(|n| n.shared.lock().ok().map(|s| s.current))
        else {
            return;
        };
        let server = self.server_address();
        let text = if self.modifiers.shift_key() {
            match waypoints::remove_nearest(&mut self.settings.waypoints, &server, feet) {
                Some(name) => format!("Removed {name}."),
                None => "No waypoints here.".to_owned(),
            }
        } else {
            let at = feet.map(|v| v.floor() as i32);
            let name = waypoints::add(&mut self.settings.waypoints, &server, at);
            format!(
                "Added {name} at {} {} {}. Shift+N removes the nearest.",
                at[0], at[1], at[2]
            )
        };
        self.save_settings();
        self.chat_notice(&text);
    }

    /// Markers' key: ping the block under the crosshair.
    fn place_marker(&mut self) {
        let Some(at) = self.aimed_block(128.0) else {
            return;
        };
        let by = self
            .network
            .as_ref()
            .and_then(|n| n.shared.lock().ok().map(|s| s.username.clone()))
            .unwrap_or_default();
        self.markers.retain(|m| m.by != by);
        self.markers.push(waypoints::Marker {
            at,
            by,
            placed: Instant::now(),
        });
        self.cosmetics_sync.share_marker(at);
        self.audio.play("random.orb", None, 0.6, 1.6);
    }

    /// Y accepts the latest request, Shift+Y turns it down.
    fn answer_popup(&mut self, accept: bool) -> bool {
        if !self.settings.mods.on(mods::Mod::RequestPopups) {
            return false;
        }
        let Some((request, at)) = self.popup.take() else {
            return false;
        };
        if at.elapsed() > POPUP_LIFE {
            return false;
        }
        match (accept, request.deny) {
            (true, _) => self.say(request.accept),
            (false, Some(deny)) => self.say(deny),
            (false, None) => {}
        }
        true
    }

    /// A chat line from the server, for AutoGG, popups, kill sounds and
    /// cooldowns.
    fn heard(&mut self, line: &str, me: &str) {
        let now = Instant::now();
        self.cooldowns.hear(line, now);
        let mods = &self.settings.mods;
        let gg = mods.get(mods::Mod::AutoGg);
        if gg != 0
            && hypixel::game_ended(line)
            && self
                .gg_said
                .is_none_or(|at| at.elapsed() > Duration::from_secs(10))
        {
            self.gg_said = Some(now);
            let text = mods::spec(mods::Mod::AutoGg).choices[usize::from(gg)].to_owned();
            self.say(text);
        }
        if self.settings.mods.on(mods::Mod::RequestPopups)
            && let Some(request) = hypixel::request(line)
        {
            self.popup = Some((request, now));
            self.audio.play("random.pop", None, 0.5, 1.2);
        }
        let effect = self.settings.mods.get(mods::Mod::KillEffect);
        if effect != 0 && hypixel::killed_by_me(line, me) {
            self.pending_kill = Some(effect);
        }
        if hypixel::killed_by_me(line, me) {
            let (count, last) = self.kill_streak;
            let fresh = last.is_some_and(|t| t.elapsed() < Duration::from_secs(60));
            let count = if fresh { count + 1 } else { 1 };
            self.kill_streak = (count, Some(Instant::now()));
            if count >= 2 && self.settings.mods.on(mods::Mod::KillStreaks) {
                self.pending_streak = Some(count);
            }
        }
        let sound = self.settings.mods.get(mods::Mod::KillSound);
        if sound != 0 && hypixel::killed_by_me(line, me) {
            let (name, pitch) = match sound {
                1 => ("note.pling", 1.6),
                2 => ("random.levelup", 1.2),
                3 => ("random.anvil_land", 1.4),
                _ => ("random.pop", 0.8),
            };
            self.audio.play(name, None, 0.8, pitch);
        }
    }

    /// Switch from another client: `/bobimport` lists what is on this Mac,
    /// `/bobimport <source>` carries its settings over.
    fn import_command(&mut self, which: &str) -> String {
        let Some(home) = std::env::var_os("HOME").map(std::path::PathBuf::from) else {
            return "No home folder.".to_owned();
        };
        let found = importer::sources(&home);
        if found.is_empty() {
            return "No Lunar, OneClient or Dawn settings found on this Mac.".to_owned();
        }
        if which.is_empty() {
            let list: Vec<String> = found
                .iter()
                .map(|s| format!("{} (/bobimport {})", s.label(), s.key()))
                .collect();
            return format!("Import from: {}", list.join(", "));
        }
        let which = which.to_lowercase();
        let Some(source) = found.iter().find(|s| {
            s.key() == which || (which == "lunar" && matches!(s, importer::Source::Lunar(..)))
        }) else {
            return format!("No {which} settings here. /bobimport lists them.");
        };
        let changed = importer::import(source, &mut self.settings);
        self.save_settings();
        if changed.is_empty() {
            return format!("{}: nothing to bring over.", source.label());
        }
        let shown: Vec<&str> = changed.iter().take(8).map(String::as_str).collect();
        let more = changed.len().saturating_sub(shown.len());
        format!(
            "Imported {} settings from {}: {}{}",
            changed.len(),
            source.label(),
            shown.join(", "),
            if more > 0 {
                format!(" and {more} more")
            } else {
                String::new()
            }
        )
    }

    /// The screenshot manager's chat buttons: `/bobshot <action> <name>`.
    fn screenshot_command(&mut self, rest: &str) -> String {
        let (action, name) = rest.trim().split_once(' ').unwrap_or((rest.trim(), ""));
        let Some(dir) = screenshot::directory() else {
            return "No screenshots folder.".to_owned();
        };
        if action == "folder" {
            let _ = std::process::Command::new("open").arg(&dir).spawn();
            return "Opened the screenshots folder.".to_owned();
        }
        if !screenshot::own_name(name) {
            return "That isn't a screenshot.".to_owned();
        }
        let path = dir.join(name);
        if !path.is_file() {
            return format!("{name} is gone.");
        }
        match action {
            "open" => {
                let _ = std::process::Command::new("open").arg(&path).spawn();
                format!("Opened {name}.")
            }
            "copy" => match screenshot::read_rgba(&path) {
                Ok((width, height, rgba)) => {
                    let copied = self.clipboard().is_some_and(|clipboard| {
                        clipboard
                            .set_image(arboard::ImageData {
                                width,
                                height,
                                bytes: rgba.into(),
                            })
                            .is_ok()
                    });
                    if copied {
                        format!("Copied {name}.")
                    } else {
                        "Couldn't reach the clipboard.".to_owned()
                    }
                }
                Err(error) => format!("Couldn't read {name}: {error}"),
            },
            "delete" => match std::fs::remove_file(&path) {
                Ok(()) => format!("Deleted {name}."),
                Err(error) => format!("Couldn't delete {name}: {error}"),
            },
            _ => "Use the buttons under a screenshot.".to_owned(),
        }
    }

    /// `/bobtext 1 <message>` sets an AutoText hotkey; `/bobtext` lists them.
    fn client_command(&mut self, text: &str) -> Option<String> {
        if let Some(rest) = text.strip_prefix("/bobshot ") {
            return Some(self.screenshot_command(rest));
        }
        if let Some(rest) = text.strip_prefix("/bobimport") {
            return Some(self.import_command(rest.trim()));
        }
        let rest = text.strip_prefix("/bobtext")?;
        if !(rest.is_empty() || rest.starts_with(' ')) {
            return None;
        }
        let rest = rest.trim();
        let binds = self.settings.bindings;
        let key = |slot: u8| bindings::name(binds.key(Bind::AutoText(slot))).unwrap_or("NONE");
        if rest.is_empty() {
            let list: Vec<String> = (0..mods::AUTO_TEXTS as u8)
                .map(|i| {
                    format!(
                        "{} [{}]: {}",
                        i + 1,
                        key(i),
                        self.settings.mods.texts[usize::from(i)]
                    )
                })
                .collect();
            return Some(format!("AutoText: {}", list.join(" | ")));
        }
        let (slot, message) = rest.split_once(' ').unwrap_or((rest, ""));
        let Some(slot) = slot
            .parse::<usize>()
            .ok()
            .filter(|s| (1..=mods::AUTO_TEXTS).contains(s))
        else {
            return Some(format!("Use /bobtext 1-{} <message>", mods::AUTO_TEXTS));
        };
        self.settings.mods.texts[slot - 1] = mods::clean_text(message);
        self.save_settings();
        Some(format!("AutoText {slot} set."))
    }

    fn tick(&self) -> f64 {
        self.started.elapsed().as_secs_f64() * 20.0
    }

    /// Wheel motion in vanilla notches; trackpads report pixels.
    fn notches(&mut self, delta: winit::event::MouseScrollDelta, phase: TouchPhase) -> i32 {
        self.wheel.notches(delta, phase, Instant::now(), false)
    }

    fn clipboard(&mut self) -> Option<&mut arboard::Clipboard> {
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        self.clipboard.as_mut()
    }

    fn mouse_gui(&self) -> (f32, f32) {
        self.renderer
            .as_ref()
            .map_or((0.0, 0.0), |r| r.layout.gui(self.cursor))
    }

    fn open_chat(&mut self, text: &str) {
        let tick = self.tick();
        self.chat.open_with(text, tick);
        self.release_cursor();
    }

    fn chat_request(&mut self, request: chat::Request) {
        if let chat::Request::Send { text, .. } = &request
            && let Some(reply) = self.client_command(text)
        {
            self.chat_notice(&reply);
            return;
        }
        let outgoing = match request {
            chat::Request::Send { text, .. } => Some(network::Outgoing::Message(text)),
            chat::Request::Complete(text) => Some(network::Outgoing::Complete(text)),
            chat::Request::Copy(url) => {
                if let Some(clipboard) = self.clipboard() {
                    let _ = clipboard.set_text(url.clone());
                }
                if let Some(registry) = self.renderer.as_ref().and_then(|r| r.registry.clone()) {
                    let tick = self.tick();
                    self.chat.notice(
                        &registry.gui,
                        &format!("§7Link copied to the clipboard: {url}"),
                        tick,
                    );
                }
                None
            }
            chat::Request::Closed | chat::Request::None => None,
        };
        if let Some(outgoing) = outgoing
            && let Some(network) = &self.network
            && let Ok(mut state) = network.shared.lock()
            && state.chat_outbox.len() < 64
        {
            state.chat_outbox.push(outgoing);
        }
    }

    /// A key while `GuiChat` is open: Command shortcuts, then the editor.
    fn chat_key(&mut self, key: KeyCode, typed: Option<&str>) {
        let m = self.modifiers;
        if m.super_key() && !m.alt_key() && !m.control_key() {
            match key {
                KeyCode::KeyF => {
                    self.chat.toggle_search();
                    return;
                }
                KeyCode::KeyA => self.chat.select_all(),
                KeyCode::KeyC | KeyCode::KeyX => {
                    let selected = self.chat.selected_text();
                    if !selected.is_empty() {
                        if let Some(clipboard) = self.clipboard() {
                            let _ = clipboard.set_text(selected);
                        }
                        if key == KeyCode::KeyX {
                            self.chat.insert("");
                        }
                    }
                }
                KeyCode::KeyV => {
                    let pasted = self.clipboard().and_then(|c| c.get_text().ok());
                    if let Some(text) = pasted {
                        self.chat.insert(&text);
                    }
                }
                _ => {}
            }
            if matches!(
                key,
                KeyCode::KeyA | KeyCode::KeyC | KeyCode::KeyX | KeyCode::KeyV
            ) {
                return;
            }
        }
        let request = self.chat.key(key, typed, m);
        self.chat_request(request);
    }

    /// Movement keys act only while the cursor is captured (no screen open).
    fn publish_keys(&self) {
        let Some(network) = &self.network else {
            return;
        };
        let keys = if self.captured {
            let mut keys = self.keyboard.keys(&self.settings.bindings);
            let toggles = self.settings.toggles;
            if toggles.toggle_sprint {
                keys.sprint = self.sprint_latched;
            }
            if self.settings.mods.on(mods::Mod::ToggleSneak) {
                keys.sneak = self.sneak_latched;
            }
            keys
        } else {
            Keys::default()
        };
        if let Ok(mut shared) = network.shared.lock() {
            shared.keys = if shared.inventory.open || shared.vitals.health <= 0.0 {
                Keys::default()
            } else {
                keys
            };
        }
    }

    /// `EntityRenderer.updateCameraAndRender`, once per frame: sensitivity
    /// `f = s * 0.6 + 0.2`, factor `f³ * 8`, then `Entity.setAngles`. LWJGL
    /// reports vertical motion upward-positive; AppKit downward-positive.
    fn apply_look(&mut self) {
        // Captures: Victory Cam already this many seconds in.
        if self
            .smoke_frames
            .is_some_and(|limit| self.frames + 60 >= limit)
            && self.victory.is_none()
            && let Some(secs) = std::env::var("BOB_SMOKE_VICTORY")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
        {
            let at = Instant::now()
                .checked_sub(Duration::from_secs_f32(secs))
                .unwrap_or_else(Instant::now);
            self.start_victory(at);
        }
        self.victory_now = self.victory_look();
        if self.emote_camera.is_some() && cosmetics::playing().is_none() {
            self.view.perspective = self.emote_camera.take().unwrap_or(0);
        }
        // Emote Music: each dance's own loop, started on its first beat.
        let dancing = cosmetics::playing_since();
        if dancing.map(|(id, _)| id) != self.emote_music {
            if self.emote_music.is_some() {
                self.audio.stop_loop();
            }
            if let Some((id, since)) = dancing
                && self.settings.mods.on(mods::Mod::EmoteMusic)
                && let Some(bytes) = emote_music::get(id)
            {
                self.audio.play_loop(id, bytes, since);
            }
            self.emote_music = dancing.map(|(id, _)| id);
        }
        let (mut dx, mut dy) = std::mem::take(&mut self.mouse);
        // Raw Input replaces AppKit's motion once GameController reports any.
        if let Some(raw) = &self.raw_mouse {
            let motion = raw.take();
            if raw.events() > 0 {
                (dx, dy) = motion;
            }
        }
        if std::mem::take(&mut self.skip_motion) || !self.captured {
            return;
        }
        // The emote and Quickplay wheels take the mouse while open.
        if let Some(aim) = self.quickplay_wheel.as_mut() {
            aim[0] += dx;
            aim[1] += dy;
            let length = aim[0].hypot(aim[1]);
            if length > 120.0 {
                aim[0] *= 120.0 / length;
                aim[1] *= 120.0 / length;
            }
            return;
        }
        let Some(network) = &self.network else {
            return;
        };
        let f = self.sensitivity * 0.6 + 0.2;
        // Zoom slows the look with the narrower view.
        let factor = f * f * f * 8.0 * self.zoom;
        let yaw_delta = dx as f32 * factor;
        let invert = if self.settings.toggles.invert_mouse {
            -1.0
        } else {
            1.0
        };
        let pitch_delta = (-dy) as f32 * factor * invert;
        if (yaw_delta == 0.0 && pitch_delta == 0.0)
            || !yaw_delta.is_finite()
            || !pitch_delta.is_finite()
        {
            return;
        }
        // Freelook turns the camera alone; the player keeps facing ahead.
        if let Some(look) = &mut self.freelook {
            look.yaw += yaw_delta * 0.15;
            look.pitch = (look.pitch - pitch_delta * 0.15).clamp(-90.0, 90.0);
            return;
        }
        if let Ok(mut shared) = network.shared.lock() {
            shared.yaw = (f64::from(shared.yaw) + f64::from(yaw_delta) * 0.15) as f32;
            shared.pitch = ((f64::from(shared.pitch) - f64::from(pitch_delta) * 0.15) as f32)
                .clamp(-90.0, 90.0);
        }
    }

    /// Eye pose and tracked entities at this frame's partial tick.
    #[allow(clippy::type_complexity)]
    fn camera_pose(
        &self,
    ) -> Option<(
        PositionLook,
        f32,
        Arc<Vec<(i32, horizon_world_189::entities::Entity)>>,
    )> {
        let shared = self.network.as_ref()?.shared.lock().ok()?;
        if !shared.positioned {
            return None;
        }
        let partial = shared.ticked_at.map_or(1.0, |at| {
            (at.elapsed().as_secs_f64() / 0.05).clamp(0.0, 1.0)
        });
        let eye = f64::from(if shared.sneaking {
            EYE_HEIGHT - 0.08
        } else {
            EYE_HEIGHT
        });
        let mut position: [f64; 3] = std::array::from_fn(|axis| {
            shared.previous[axis] + (shared.current[axis] - shared.previous[axis]) * partial
        });
        position[1] += eye;
        Some((
            PositionLook {
                position,
                yaw: shared.yaw,
                pitch: shared.pitch,
            },
            partial as f32,
            shared.entities.clone(),
        ))
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.renderer.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("Bob Client")
            // Benchmark windows never take desktop input. Physical dimensions
            // keep paired runs independent of display/backing-scale changes.
            .with_visible(!self.bench)
            .with_inner_size(if self.bench {
                // `BOB_BENCH_SIZE=WxH` measures at a real display's resolution.
                let (width, height) = std::env::var("BOB_BENCH_SIZE")
                    .ok()
                    .and_then(|size| {
                        let (w, h) = size.split_once('x')?;
                        Some((w.parse().ok()?, h.parse().ok()?))
                    })
                    .filter(|&(w, h): &(u32, u32)| {
                        (320..=8192).contains(&w) && (240..=8192).contains(&h)
                    })
                    .unwrap_or((960, 600));
                winit::dpi::Size::Physical(winit::dpi::PhysicalSize::new(width, height))
            } else if self.smoke_frames.is_some() {
                // Preserve established capture dimensions independently of user settings.
                winit::dpi::Size::Logical(LogicalSize::new(960.0, 600.0))
            } else {
                let [width, height] = self.settings.video.window_size;
                winit::dpi::Size::Logical(LogicalSize::new(f64::from(width), f64::from(height)))
            })
            .with_min_inner_size(LogicalSize::new(320.0, 240.0));
        // The launcher and the game it starts open on the same display: the
        // one named in `BOB_DISPLAY` (the other window's), else the main one.
        let attributes = match (!self.bench && self.smoke_frames.is_none())
            .then(|| display_origin(event_loop, &self.settings.video.window_size))
            .flatten()
        {
            Some(position) => attributes.with_position(position),
            None => attributes,
        };
        let result = event_loop
            .create_window(attributes)
            .map_err(|error| error.to_string())
            .and_then(|window| {
                startup::mark("window");
                let login = self
                    .server
                    .as_ref()
                    .map(network::PendingLogin::start)
                    .transpose()
                    .map_err(|error| error.to_string())?;
                pollster::block_on(Renderer::new(
                    Arc::new(window),
                    self.assets.clone(),
                    if self.pack_override.is_empty() {
                        packs::selected(&self.settings.resource_packs)
                    } else {
                        self.pack_override.clone()
                    },
                    self.server.is_some() || self.launcher.is_some(),
                    self.view_distance,
                    self.gui_scale,
                    self.fov,
                ))
                .map(|renderer| (renderer, login))
                .map_err(|error| error.to_string())
            });
        match result {
            Ok((mut renderer, login)) => {
                self.open_audio();
                // Meshing starts with the saved Graphics setting, the first
                // frame with the saved render scale.
                if let Some(registry) = &renderer.registry {
                    registry.set_fancy_graphics(self.settings.video.fancy_graphics);
                }
                renderer.set_render_scale(self.settings.video.render_scale);
                renderer.set_mipmaps(self.settings.video.mipmaps);
                if let Some(mut config) = self.server.clone() {
                    config.skin_parts = self.settings.skin_parts;
                    config.chat = (self.settings.chat.visibility, self.settings.chat.colors);
                    let Some(registry) = renderer.registry.clone() else {
                        self.fail(event_loop, "Connected viewport requires owned assets");
                        return;
                    };
                    let login = login.expect("server login started with the window");
                    match network::Network::start_prepared(config, registry, login) {
                        Ok(network) => self.network = Some(network),
                        Err(error) => {
                            self.fail(event_loop, error);
                            return;
                        }
                    }
                }
                if self.smoke_frames.is_some() && !self.bench {
                    renderer.window.focus_window();
                }
                if (self.launcher.is_some() || self.from_launcher) && self.settings.video.fullscreen
                {
                    renderer
                        .window
                        .set_fullscreen(Some(winit::window::Fullscreen::Borderless(None)));
                }
                renderer.window.request_redraw();
                self.frame_period = frame_period(&renderer.window);
                self.pacer.set_period(refresh_period(&renderer.window));
                // Creation already requested this size. Other video changes must not
                // resize a window the player subsequently resized by hand.
                self.applied_window_size =
                    (!self.bench && self.smoke_frames.is_none() && !self.settings.video.fullscreen)
                        .then_some(self.settings.video.window_size);
                self.renderer = Some(renderer);
                if self.launcher.is_some() || self.from_launcher {
                    self.apply_video();
                }
            }
            Err(error) => self.fail(event_loop, error),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size);
                    self.frame_period = frame_period(&renderer.window);
                    self.pacer.set_period(refresh_period(&renderer.window));
                }
            }
            // A move can change displays and with them the refresh rate.
            WindowEvent::Moved(_) => {
                if let Some(renderer) = &self.renderer {
                    self.frame_period = frame_period(&renderer.window);
                    self.pacer.set_period(refresh_period(&renderer.window));
                }
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                eprintln!("backing_scale={scale_factor}");
            }
            WindowEvent::Focused(focused) => {
                eprintln!("focused={focused}");
                self.focused = focused;
                if !focused {
                    self.release_cursor();
                }
            }
            WindowEvent::Occluded(occluded) => {
                eprintln!("occluded={occluded}");
                self.occluded = occluded;
                if occluded {
                    self.release_cursor();
                }
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
                self.keyboard.modifiers(modifiers.state());
                self.publish_keys();
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                if is_synthetic {
                    return;
                }
                if let PhysicalKey::Code(key) = event.physical_key {
                    self.key_input(
                        event_loop,
                        key,
                        event.state == ElementState::Pressed,
                        event.repeat,
                        event.text.as_deref(),
                    );
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = (position.x, position.y);
                if self.pause.active()
                    && let Some(layout) = self.renderer.as_ref().map(|r| r.layout)
                {
                    let mouse = self.mouse_gui();
                    if self.pause.moved(layout, mouse, &mut self.settings) == pause::Click::Changed
                    {
                        self.apply_video();
                        self.audio.set_volumes(self.settings.sound);
                    }
                }
                if self.menu.editing
                    && let Some(layout) = self.renderer.as_ref().map(|r| r.layout)
                {
                    let mouse = self.mouse_gui();
                    self.menu.moved(layout, mouse, &mut self.settings);
                }
                if self.menu.locker.is_some()
                    && let Some(layout) = self.renderer.as_ref().map(|r| r.layout)
                {
                    let mouse = self.mouse_gui();
                    self.menu.locker_moved(layout, mouse);
                }
                if let (Some(network), Some(renderer)) = (&self.network, &self.renderer)
                    && let Ok(state) = network.shared.lock()
                    && state.inventory.open
                {
                    self.container_pointer.moved(
                        &state.inventory,
                        hud::hovered_slot(&state.inventory, renderer.layout, self.mouse_gui()),
                    );
                }
            }
            WindowEvent::MouseWheel { .. } if self.connection.active() => {}
            WindowEvent::MouseWheel { delta, phase, .. }
                if self.emote_picker.as_ref().is_some_and(|picker| picker.open) =>
            {
                let notches = self.notches(delta, phase);
                if notches != 0
                    && let Some(picker) = &mut self.emote_picker
                {
                    picker.scroll(notches);
                }
            }
            WindowEvent::MouseWheel { delta, phase, .. } if self.quickplay_wheel.is_some() => {
                let notches = self.notches(delta, phase);
                let pages = radial::pages(radial::QUICKPLAY.len()) as i64;
                let next = self.wheel_page as i64 - i64::from(notches.signum());
                self.wheel_page = next.rem_euclid(pages) as usize;
            }
            WindowEvent::MouseWheel { delta, phase, .. } if self.pause.active() => {
                let notches = self.notches(delta, phase);
                if notches != 0
                    && let Some(layout) = self.renderer.as_ref().map(|r| r.layout)
                {
                    let mouse = self.mouse_gui();
                    self.pause.scroll(layout, mouse, notches);
                }
            }
            WindowEvent::MouseWheel { delta, phase, .. } if self.chat.open => {
                let notches = self.notches(delta, phase);
                if notches != 0 {
                    self.chat
                        .wheel(f64::from(notches), self.modifiers.shift_key());
                }
            }
            WindowEvent::MouseWheel { delta, phase, .. } if self.menu.editing => {
                let notches = self.notches(delta, phase);
                let mouse = self.mouse_gui();
                if self
                    .menu
                    .scroll(mouse, notches, &self.hud_rects, &mut self.settings)
                {
                    self.save_settings();
                }
            }
            WindowEvent::MouseWheel { delta, phase, .. } if self.menu.open => {
                let notches = self.notches(delta, phase);
                if let Some(layout) = self.renderer.as_ref().map(|r| r.layout) {
                    self.menu.wheel(layout, notches, &self.settings);
                }
            }
            // Scrollable Tooltips: the wheel moves a hovered tooltip while a
            // container is open (nothing is sent).
            WindowEvent::MouseWheel { delta, phase, .. }
                if !self.captured
                    && self.settings.mods.on(mods::Mod::ScrollTooltips)
                    && self
                        .network
                        .as_ref()
                        .and_then(|n| n.shared.lock().ok().map(|s| s.inventory.open))
                        .unwrap_or(false) =>
            {
                let notches = self.notches(delta, phase);
                tooltip::scroll(notches);
            }
            WindowEvent::MouseWheel { delta, phase, .. } if self.captured => {
                // The hotbar: one slot per event, none from trackpad momentum.
                let amount = f64::from(self.wheel.notches(delta, phase, Instant::now(), true));
                if let Some(network) = &self.network
                    && let Ok(mut state) = network.shared.lock()
                    && amount != 0.0
                    && state.input.actions.len() < 128
                {
                    let current = state
                        .input
                        .actions
                        .iter()
                        .rev()
                        .find_map(|a| {
                            if let gameplay::Action::Select(slot) = a {
                                Some(*slot)
                            } else {
                                None
                            }
                        })
                        .unwrap_or(state.inventory.selected);
                    state.input.actions.push_back(gameplay::Action::Select(
                        (i32::from(current) - if amount > 0.0 { 1 } else { -1 }).rem_euclid(9)
                            as u8,
                    ));
                }
            }
            WindowEvent::MouseInput {
                state: button_state,
                button,
                ..
            } => self.mouse_input(event_loop, button, button_state == ElementState::Pressed),
            WindowEvent::RedrawRequested => {
                if self.smoke_frames.is_some_and(|limit| self.frames >= limit) {
                    return;
                }
                let frame_started = Instant::now();
                if self.fight_mode.settings_pending.get() && !fight_mode::blocked() {
                    self.save_settings();
                }
                // `Minecraft.runGameLoop`: the time since the last frame began.
                if let Some(previous) = self.last_frame.replace(frame_started) {
                    let nanos = frame_started.duration_since(previous).as_nanos();
                    self.frame_timer
                        .record(u64::try_from(nanos).unwrap_or(u64::MAX));
                }
                if self.keyboard.reconcile() {
                    eprintln!("keys_reconciled=true");
                    self.publish_keys();
                }
                let menu = self
                    .network
                    .as_ref()
                    .and_then(|network| {
                        network
                            .shared
                            .lock()
                            .ok()
                            .map(|s| s.inventory.open || s.vitals.health <= 0.0)
                    })
                    .unwrap_or(false)
                    || self.chat.open
                    || self.menu.active()
                    || self.pause.active();
                if let Some(picker) = &mut self.emote_picker {
                    if menu {
                        picker.open = false;
                    }
                    picker.flush();
                }
                let menu = menu || self.emote_picker.as_ref().is_some_and(|picker| picker.open);
                if menu && self.captured {
                    self.release_cursor();
                }
                if !menu && self.menu_open && self.focused && self.smoke_frames.is_none() {
                    self.capture_cursor();
                }
                self.menu_open = menu;
                self.update_mods();
                // This frame's schedule, as `update_mods` set the present
                // mode: paced frames teach the pacer.
                let vsync = self.schedule() == pacing::Schedule::Vsync;
                self.apply_look();
                let pose = self.camera_pose();
                let tick = self.tick();
                let mouse = self.mouse_gui();
                if pose.is_some() {
                    self.connection.connected();
                }
                let mut snapshot = self.network.as_ref().and_then(|n| {
                    n.shared.lock().ok().map(|mut s| Snapshot {
                        view: s.inventory.clone(),
                        swing: s.swing,
                        vitals: s.vitals,
                        game_mode: s.game_mode,
                        experience: s.experience,
                        hardcore: s.hardcore,
                        inbox: std::mem::take(&mut s.chat_inbox),
                        scoreboard: s.scoreboard.clone(),
                        tab: s.tab.clone(),
                        username: s.username.clone(),
                        encrypted: s.encrypted,
                        hand: s.hand.clone(),
                        effects: std::mem::take(&mut s.effects),
                        combo: s.combo.shown(std::time::Instant::now()),
                        tnt_fuse: s.tnt_fuse,
                        placed: s.placed,
                        sneaking: s.sneaking,
                        own: s.own.clone(),
                        entity_id: s.entity_id,
                        player_epoch: s.player_epoch,
                        world_epoch: s.world_epoch,
                        cracks: s.cracks.clone(),
                        visuals: std::mem::take(&mut s.visuals),
                        breaks: std::mem::take(&mut s.breaks),
                        sounds: std::mem::take(&mut s.sounds),
                        armor: if self.smoke_armor_hud {
                            [310, 311, 312, 313].map(|id| {
                                Some(horizon_protocol_47::nbt::Item {
                                    id,
                                    count: 1,
                                    damage: 0,
                                    nbt: None,
                                })
                            })
                        } else {
                            s.armor.clone()
                        },
                        potions: s.potions.clone(),
                        current: s.current,
                        aiming_entity: s.aiming_entity,
                        own_body: s.own_body.clone(),
                        difficulty: s.difficulty,
                        time_of_day: s.time_of_day,
                        flat: s.flat,
                        weather: s.weather,
                        reduced_debug: s.reduced_debug,
                        stats: s.stats.clone(),
                    })
                });
                if let Some(s) = &snapshot {
                    if self.player_epoch != s.player_epoch {
                        self.player_epoch = s.player_epoch;
                        self.fight_mode.clear_review();
                        self.container_pointer.clear();
                        self.metrics.release_input();
                    }
                    // The Statistics screen shows the latest S37 reply.
                    self.pause.stats.clone_from(&s.stats);
                    if self.world_epoch != s.world_epoch {
                        self.world_epoch = s.world_epoch;
                        self.particles = particles::Particles::default();
                    }
                }
                // Opening a chest: reach for the lid, lift it, lean in and
                // look, while it stays open (a chest block, not a menu).
                let chest_window = snapshot.as_ref().is_some_and(|s| {
                    s.view.open && matches!(s.view.kind, inventory::Kind::Chest(_))
                });
                if chest_window != self.chest_window {
                    self.chest_window = chest_window;
                    if chest_window {
                        let block = self.aimed_block(5.0).and_then(|[x, y, z]| {
                            let network = self.network.as_ref()?;
                            let world = network.world.try_read().ok()?;
                            world.block(x, y, z).map(|b| b.block_id())
                        });
                        self.chest_action = matches!(block, Some(54 | 130 | 146));
                        if self.chest_action {
                            cosmetics::play_action(Some("action_chest_open"));
                        }
                    } else if std::mem::take(&mut self.chest_action) {
                        cosmetics::play_action(None);
                    }
                }
                if let Some(s) = &mut snapshot
                    && let Some(preview) = self.container_pointer.preview(&s.view)
                {
                    s.view = Arc::new(preview);
                }
                let registry = self.renderer.as_ref().and_then(|r| r.registry.clone());
                if let (Some(snapshot), Some(registry)) = (&snapshot, &registry) {
                    self.chat.options = self.settings.chat;
                    self.chat.heads = self.settings.mods.on(mods::Mod::ChatHeads).then(|| {
                        let renderer = self.renderer.as_ref();
                        snapshot
                            .tab
                            .sorted(&snapshot.scoreboard)
                            .into_iter()
                            .map(|(uuid, entry)| {
                                let layer = renderer.and_then(|r| r.skin_of(uuid)).map_or_else(
                                    || {
                                        if horizon_world_189::entities::slim_skin(uuid) {
                                            models::Texture::Alex.into()
                                        } else {
                                            models::Texture::Steve.into()
                                        }
                                    },
                                    |(layer, _)| layer,
                                );
                                (entry.name.clone(), layer)
                            })
                            .collect()
                    });
                    for event in &snapshot.inbox {
                        match event {
                            network::ChatEvent::Message(message) => {
                                if let Some(bench) = &mut self.trace_bench
                                    && bench.chat(&message.unformatted)
                                {
                                    continue;
                                }
                                self.chat.hidden_name = self
                                    .settings
                                    .toggles
                                    .nick_hider
                                    .then(|| snapshot.username.clone());
                                self.chat.receive(&registry.gui, message, tick);
                                self.heard(&message.unformatted, &snapshot.username);
                            }
                            network::ChatEvent::ActionBar(text) => {
                                self.hud.set_action_bar(text.clone(), tick);
                            }
                            network::ChatEvent::Title(title) => {
                                if let horizon_protocol_47::scoreboard::Title::Title(text) = title
                                    && victory_title(text)
                                {
                                    self.start_victory(Instant::now());
                                }
                                self.hud.set_title(title.clone(), tick);
                            }
                            network::ChatEvent::Completions(matches) => {
                                if let Some(listing) = self.chat.completions(matches.clone()) {
                                    self.chat.notice(&registry.gui, &listing, tick);
                                }
                            }
                        }
                    }
                }
                if let Some(snapshot) = &snapshot {
                    self.particles.setting = self.settings.video.particles;
                    for event in &snapshot.visuals {
                        self.particles.event(
                            event,
                            pose.as_ref().map_or([0.0; 3], |(pose, _, _)| pose.position),
                        );
                    }
                    // Particle Multiplier: each hit's crit or Sharpness burst,
                    // that many times.
                    let times = settings::PARTICLE_MULTIPLIERS[usize::from(
                        self.settings.toggles.particle_multiplier,
                    ) % settings::PARTICLE_MULTIPLIERS
                        .len()];
                    for &(entity, magic) in &snapshot.effects {
                        for _ in 0..times {
                            self.particles.emit(entity, magic);
                        }
                    }
                    if let Some(registry) = &registry {
                        for &(at, state) in &snapshot.breaks {
                            if let Some((layer, color)) = registry.particle(state) {
                                self.particles.destroy(at, layer, color);
                            }
                        }
                    }
                    if let Some((pose, _, _)) = &pose {
                        self.audio.set_listener(pose.position, pose.yaw);
                    }
                    // RenderGlobal.playAuxSFX 2001: the block's break sound.
                    for &(at, state) in &snapshot.breaks {
                        let sound = audio::block_sound(state.block_id());
                        let centre = at.map(|v| f64::from(v) + 0.5);
                        let volume = (sound.volume + 1.0) / 2.0;
                        self.audio
                            .play(&sound.dig(), Some(centre), volume, sound.pitch * 0.8);
                    }
                    for sound in &snapshot.sounds {
                        self.audio
                            .play(&sound.name, Some(sound.at), sound.volume, sound.pitch);
                    }
                    // Bridge Trainer: your own placements and sneaks, timed.
                    let t = &self.settings.toggles;
                    // Track combat even when lyrics are off. Render work never waits.
                    let at = frame_started;
                    if let Some(review) = &self.fight_mode.review
                        && let Ok(review) = review.lock()
                        && let Some(attack) = review.latest_attack
                        && self.fight.0.is_none_or(|last| attack > last)
                    {
                        self.fight.0 = Some(attack);
                        self.fight_mode.hit(attack);
                    }
                    let (_, combo, health) = self.fight;
                    let swung = self.fight_mode.activity(snapshot.swing, snapshot.hand.hurt);
                    if snapshot.combo > combo || snapshot.vitals.health < health || swung {
                        self.fight.0 = Some(at);
                        self.fight_mode.hit(at);
                    }
                    self.fight.1 = snapshot.combo;
                    self.fight.2 = snapshot.vitals.health;
                    let fight = self
                        .fight
                        .0
                        .map(|t| at.saturating_duration_since(t).as_secs_f32());
                    self.fight_mode.update(fight, at);
                    // Lyrics: the Mac's Now Playing song while a style is on;
                    // a hit landed or taken dims them for a few seconds.
                    let mut options = self.settings.lyrics;
                    let preview = options.extras[10] != 0 && self.menu.active();
                    if preview && options.style == 0 {
                        options.style = 1;
                    }
                    if options.style == 0 {
                        self.music = None;
                        self.lyric_view = None;
                    } else {
                        let at = std::time::Instant::now();
                        if self.music.is_none()
                            && self.smoke_lyrics.is_none()
                            && !preview
                            && !fight_mode::blocked()
                        {
                            self.music = Some(now_playing::Player::start());
                        }
                        let song = match self.smoke_lyrics {
                            // BOB_SMOKE_LYRICS_AT freezes the sample song at
                            // one moment, for captures of brief effects.
                            Some(start) => Some(lyrics::sample(
                                std::env::var("BOB_SMOKE_LYRICS_AT")
                                    .ok()
                                    .and_then(|v| v.parse::<f64>().ok())
                                    .unwrap_or(5.0 + at.duration_since(start).as_secs_f64() % 16.0),
                            )),
                            None if preview => Some(lyrics::sample(lyrics::preview_time())),
                            None => self
                                .music
                                .as_ref()
                                .and_then(now_playing::Player::now)
                                .or_else(|| Some(lyrics::idle())),
                        };
                        self.mood_target = song
                            .as_ref()
                            .filter(|s| s.playing && s.track.app != "Idle")
                            .and_then(|s| s.art.as_ref())
                            .map(|art| sky_mood(art.accent));
                        let yaw = pose.as_ref().map_or(0.0, |(look, ..)| look.yaw);
                        // Hypixel's lobbies run in Adventure mode; games don't.
                        let in_game = options.lobbies_only && snapshot.game_mode != 2;
                        self.lyric_display.set_hidden(self.lyrics_hidden || in_game);
                        self.lyric_view = song.and_then(|song| {
                            if song.track.app == "Idle"
                                || (self.smoke_frames.is_some() && self.capture.is_some())
                            {
                                options.toast = false;
                            }
                            if self.lyric_display.track_changed(&song.track) {
                                self.settings.lyrics.offset = 0;
                                options.offset = 0;
                            }
                            let sky = matches!(options.style, 3 | 4);
                            self.lyric_display
                                .view(&song, options, yaw, if sky { None } else { fight }, at)
                                .map(|mut view| {
                                    if let Some(world) = &mut view.world {
                                        world.alpha *= self.fight_mode.alpha(at);
                                    }
                                    view
                                })
                        });
                    }
                    if self.smoke_bridge {
                        self.bridge.sample(std::time::Instant::now());
                    } else if t.bridge_trainer != 0 {
                        let target = bridge::target_bps(t.bridge_target);
                        let note = self.bridge.observe(
                            std::time::Instant::now(),
                            snapshot.placed,
                            snapshot.sneaking,
                            target,
                        );
                        if let Some((name, volume, pitch)) = note
                            && bridge::melody(t.bridge_trainer)
                        {
                            self.audio.play(name, None, volume, pitch);
                        }
                    }
                }
                // Per-frame settings the other threads and systems read.
                gameplay::INSTANT_SWING.store(
                    self.settings.mods.get(mods::Mod::SwingReset) == 1,
                    std::sync::atomic::Ordering::Relaxed,
                );
                self.particles.beams = self.settings.mods.get(mods::Mod::LootBeams);
                if self.hud.dead() {
                    self.kill_streak = (0, None);
                }
                if let Some(count) = self.pending_streak.take() {
                    let text = match count {
                        2 => "§b§lDOUBLE KILL".to_owned(),
                        3 => "§d§lTRIPLE KILL".to_owned(),
                        4 => "§6§lQUADRA KILL".to_owned(),
                        5 => "§c§lPENTA KILL".to_owned(),
                        n => format!("§4§lRAMPAGE §f§l{n}"),
                    };
                    self.hud.announce(text, tick);
                    self.audio.play(
                        "random.levelup",
                        None,
                        0.8,
                        (0.8 + 0.1 * count as f32).min(1.6),
                    );
                }
                self.active_mods.clear();
                if self.settings.mods.on(mods::Mod::ActiveMods) {
                    for (i, spec) in mods::OPTIONS.iter().enumerate() {
                        let value = self.settings.mods.values[i];
                        if value == 0 || spec.id == "active_mods" {
                            continue;
                        }
                        let title = spec.title.split(" (").next().unwrap_or(spec.title);
                        self.active_mods.push(if spec.choices.len() > 2 {
                            format!(
                                "{title} §7{}",
                                spec.choices[usize::from(value).min(spec.choices.len() - 1)]
                            )
                        } else {
                            title.to_owned()
                        });
                    }
                }
                if let Some((pose, _, entities)) = &pose {
                    // Captures: a three-hit Combo Ink stroke in front of you.
                    static INKED: std::sync::atomic::AtomicBool =
                        std::sync::atomic::AtomicBool::new(false);
                    if self
                        .smoke_frames
                        .is_some_and(|limit| self.frames + 40 >= limit)
                        && std::env::var_os("BOB_SMOKE_INK").is_some()
                        && !INKED.swap(true, std::sync::atomic::Ordering::Relaxed)
                    {
                        let yaw = f64::from(pose.yaw).to_radians();
                        let ahead = |side: f64, up: f64| {
                            [
                                pose.position[0] - yaw.sin() * 3.0 + yaw.cos() * side,
                                pose.position[1] - 0.5 + up,
                                pose.position[2] + yaw.cos() * 3.0 + yaw.sin() * side,
                            ]
                        };
                        let points = [
                            ahead(-1.2, 0.3),
                            ahead(-0.2, -0.2),
                            ahead(0.8, 0.4),
                            ahead(1.4, -0.1),
                        ];
                        for (k, pair) in points.windows(2).enumerate() {
                            self.particles
                                .ink(pair[0], pair[1], k as u32 + 2 + 2 * k as u32);
                        }
                    }
                    // Hit Effect: where your hits land.
                    let hit_kind = self.settings.mods.get(mods::Mod::HitEffect);
                    let hits = crate::particles::HITS
                        .lock()
                        .map(|mut h| std::mem::take(&mut *h))
                        .unwrap_or_default();
                    for id in hits {
                        if let Some((_, e)) = entities.iter().find(|(eid, _)| *eid == id) {
                            if matches!(e.kind, horizon_world_189::entities::Kind::Player { .. }) {
                                self.last_hit = Some((id, Instant::now()));
                            }
                            let at = [e.position[0], e.position[1] + 1.1, e.position[2]];
                            self.particles.hit_effect(hit_kind, at);
                            // Hit Sounds: Bob's own, a touch of pitch
                            // variation so a combo doesn't sound looped.
                            let sound = usize::from(self.settings.mods.get(mods::Mod::HitSound));
                            if let Some((name, bytes)) = sound
                                .checked_sub(1)
                                .and_then(|i| crate::audio::HIT_SOUNDS.get(i))
                            {
                                let wobble = (id.unsigned_abs() % 7) as f32 / 7.0 - 0.5;
                                self.audio
                                    .play_embedded(name, bytes, 0.7, 1.0 + wobble * 0.12);
                            }
                            // Combo Ink: a stroke from the last hit, while
                            // the combo lasts (a second and a half).
                            if self.settings.mods.on(mods::Mod::ComboInk) {
                                let now = Instant::now();
                                let combo = match self.ink {
                                    Some((from, when, combo))
                                        if now.duration_since(when)
                                            < Duration::from_millis(1500) =>
                                    {
                                        self.particles.ink(from, at, combo + 1);
                                        combo + 1
                                    }
                                    _ => 1,
                                };
                                self.ink = Some((at, now, combo));
                            }
                        }
                    }
                    // Kill Effects: remember the player nearest the
                    // crosshair; a kill line places its effect there.
                    if let Some(at) = kill_target(pose.position, pose.yaw, pose.pitch, entities) {
                        self.kill_target = Some((at, Instant::now()));
                    }
                    if let Some(kind) = self.pending_kill.take() {
                        let at = self
                            .kill_target
                            .filter(|(_, when)| when.elapsed() < Duration::from_secs(3))
                            .map_or_else(
                                || {
                                    let yaw = f64::from(pose.yaw).to_radians();
                                    [
                                        pose.position[0] - yaw.sin() * 2.5,
                                        pose.position[1],
                                        pose.position[2] + yaw.cos() * 2.5,
                                    ]
                                },
                                |(at, _)| at,
                            );
                        self.particles.kill_effect(kind, at);
                        let (sound, pitch) = match kind {
                            1 => ("ambient.weather.thunder", 1.4),
                            2 => ("mob.ghast.moan", 1.8),
                            3 => ("fireworks.blast", 1.0),
                            4 => ("mob.endermen.portal", 0.6),
                            5 => ("dig.stone", 0.6),
                            _ => ("random.orb", 0.8),
                        };
                        self.audio.play(sound, Some(at), 0.7, pitch);
                    }
                    let now = tick.floor() as u64;
                    // Refresh shape snapshots without waiting on the network writer.
                    let world = self.network.as_ref().and_then(|n| n.world.try_read().ok());
                    for _ in 0..now.saturating_sub(self.particle_tick).min(10) {
                        self.particles.tick(entities, world.as_deref());
                    }
                    self.particle_tick = now;
                }
                while let Ok(result) = self.screenshots.1.try_recv() {
                    let text = screenshot::message(&result);
                    eprintln!("SCREENSHOT {text}");
                    if let Some(registry) = self.renderer.as_ref().and_then(|r| r.registry.clone())
                    {
                        let tick = self.tick();
                        self.chat.notice(&registry.gui, &text, tick);
                        if let Ok(name) = &result {
                            self.chat
                                .receive(&registry.gui, &screenshot::actions(name), tick);
                        }
                    }
                }
                if let Some(renderer) = &mut self.renderer {
                    // The connection screens stand on the poster ink ground:
                    // the island's meshes go until the launcher shows again
                    // (mipmapped leaf fringes otherwise show over the panel).
                    if self.connection.active()
                        && let Some(arena) = &mut self.arena
                        && arena.meshed
                    {
                        renderer.clear_world();
                        arena.meshed = false;
                    }
                    // The launcher's live scene: the island, your skin, and
                    // the page's camera.
                    // Only when the island is the launcher's scene: the
                    // still artwork needs no world at all.
                    if let (Some(arena), Some(launcher)) = (&mut self.arena, &self.launcher)
                        && self.network.is_none()
                        && !self.connection.active()
                        && let Some(scene) = arena::Scene::of(self.settings.toggles.launcher_scene)
                    {
                        arena.set_scene(scene);
                        if !arena.meshed
                            && let Some(registry) = renderer.registry.clone()
                        {
                            arena.meshed = true;
                            for update in arena::meshes(&registry, arena.world(), arena.scene()) {
                                if let Err(error) = renderer.apply_mesh(update) {
                                    self.fail(event_loop, error);
                                    return;
                                }
                            }
                        }
                        if let Some(session) = launcher.session() {
                            arena.show_skin(session.profile.uuid);
                        }
                        let layout = renderer.layout;
                        let pointer = (
                            mouse.0 / layout.width.max(1.0) * 2.0 - 1.0,
                            mouse.1 / layout.height.max(1.0) * 2.0 - 1.0,
                        );
                        let (camera, player) = arena.frame(launcher.page(), pointer);
                        renderer.set_pose(camera);
                        renderer.set_sky(arena.scene().sky(camera));
                        let own = arena.own();
                        let name = own.as_ref().map_or(String::new(), |(_, p)| p.name.clone());
                        if let Err(error) = renderer.set_entities(
                            &[(0, player)],
                            1.0,
                            &scoreboard::Scoreboard::default(),
                            &name,
                            own.as_ref(),
                            None,
                            &[],
                            &[],
                            &[],
                            &[],
                            None,
                        ) {
                            self.fail(event_loop, error);
                            return;
                        }
                    }
                    if let Some((pose, partial, entities)) = pose {
                        if let Some(snapshot) = &snapshot {
                            let effects = hand::camera_effects(
                                &snapshot.hand,
                                partial,
                                self.view_bobbing,
                                !self.settings.toggles.no_hurt_cam,
                            );
                            renderer.set_camera_effects(effects);
                            let t = &self.settings.toggles;
                            let hit = settings::HIT_COLORS
                                [usize::from(t.hit_color) % settings::HIT_COLORS.len()];
                            renderer.set_hit_colour(hit.1);
                            let glint = settings::GLINT_COLORS
                                [usize::from(t.glint_color) % settings::GLINT_COLORS.len()];
                            models::set_glint(glint.1);
                        }
                        // F5: `orientCamera` moves the view; the player's own
                        // eye still picks blocks and casts the fishing line.
                        let world = self.network.as_ref().and_then(|n| n.world.try_read().ok());
                        let (look_yaw, look_pitch) = self.victory_now.unwrap_or(
                            self.freelook
                                .map_or((pose.yaw, pose.pitch), |f| (f.yaw, f.pitch)),
                        );
                        let (position, yaw, pitch) = match &world {
                            Some(world) => view::camera(
                                world,
                                &mut self.camera_rays,
                                pose.position,
                                look_yaw,
                                look_pitch,
                                self.view.perspective,
                            ),
                            None => (pose.position, look_yaw, look_pitch),
                        };
                        let camera = PositionLook {
                            position,
                            yaw,
                            pitch,
                        };
                        let in_water = world
                            .as_ref()
                            .is_some_and(|world| hand::eye_in_water(world, camera.position));
                        drop(world);
                        let fov = snapshot.as_ref().map_or(self.fov, |s| {
                            let dynamic = self.settings.toggles.dynamic_fov;
                            hand::world_fov(self.fov, &s.hand, partial, in_water, dynamic)
                        });
                        renderer.set_fov(fov * self.zoom);
                        renderer.set_pose(camera);
                        if let Some(snapshot) = &snapshot {
                            // Time Changer and Clear Weather: what this client
                            // shows, never what it sends or the F3 screen reads.
                            let toggles = &self.settings.toggles;
                            let time_of_day = match settings::TIMES
                                [usize::from(toggles.time_changer) % settings::TIMES.len()]
                            .1
                            {
                                ticks if ticks >= 0 => ticks,
                                _ => snapshot.time_of_day,
                            };
                            let weather = if toggles.clear_weather {
                                sky::Weather::default()
                            } else {
                                snapshot.weather
                            };
                            // World.getSkyColor reads the biome under the camera.
                            let temperature = self
                                .network
                                .as_ref()
                                .and_then(|n| n.world.try_read().ok())
                                .and_then(|world| {
                                    let x = camera.position[0].floor() as i32;
                                    let z = camera.position[2].floor() as i32;
                                    world
                                        .column(x.div_euclid(16), z.div_euclid(16))?
                                        .biome(x.rem_euclid(16) as u8, z.rem_euclid(16) as u8)
                                })
                                .map_or(0.8, terrain::temperature);
                            let (yaw, pitch) = (camera.yaw.to_radians(), camera.pitch.to_radians());
                            let look = glam::Vec3::new(
                                -yaw.sin() * pitch.cos(),
                                -pitch.sin(),
                                yaw.cos() * pitch.cos(),
                            );
                            let mut sky_state = sky::state(
                                time_of_day,
                                partial,
                                temperature,
                                self.view_distance,
                                look,
                                camera.position[1],
                                snapshot.flat,
                                weather,
                            );
                            // Weather Mood: eased toward the song's colour
                            // over a couple of seconds, and back out.
                            let target = self
                                .mood_target
                                .or_else(|| {
                                    std::env::var("BOB_SMOKE_MOOD")
                                        .ok()
                                        .filter(|_| self.smoke_frames.is_some())
                                        .and_then(|v| u32::from_str_radix(&v, 16).ok())
                                        .map(sky_mood)
                                })
                                .filter(|_| self.settings.mods.on(mods::Mod::WeatherMood));
                            let now = Instant::now();
                            let dt = self
                                .mood
                                .2
                                .map_or(0.0, |at| now.duration_since(at).as_secs_f32().min(0.1));
                            self.mood.2 = Some(now);
                            let k = 1.0 - (-dt * 1.5).exp();
                            if let Some(colour) = target {
                                self.mood.0 = std::array::from_fn(|i| {
                                    self.mood.0[i] + (colour[i] - self.mood.0[i]) * k
                                });
                            }
                            let goal = if target.is_some() { MOOD_STRENGTH } else { 0.0 };
                            self.mood.1 += (goal - self.mood.1) * k;
                            if self.mood.1 > 0.002 {
                                tint_sky(&mut sky_state, self.mood.0, self.mood.1);
                            }
                            renderer.set_sky(sky_state);
                            let rain = self
                                .network
                                .as_ref()
                                .filter(|_| weather.rain > 0.0)
                                .and_then(|n| n.world.try_read().ok())
                                .map(|world| {
                                    let feet = [
                                        pose.position[0],
                                        pose.position[1] - f64::from(EYE_HEIGHT),
                                        pose.position[2],
                                    ];
                                    weather::vertices(
                                        &world,
                                        feet,
                                        camera.position,
                                        models::millis() / 50,
                                        partial,
                                        weather.rain,
                                        self.settings.video.fancy_graphics,
                                        |at| terrain::light_at(&world, at),
                                    )
                                })
                                .unwrap_or_default();
                            renderer.set_weather(&rain);
                            // shouldRenderClouds: render distance 4 and up;
                            // renderClouds: the surface world only.
                            let overworld = self
                                .network
                                .as_ref()
                                .and_then(|n| n.world.try_read().ok())
                                .is_none_or(|world| world.has_sky());
                            let clouds = (self.settings.video.clouds > 0
                                && self.view_distance >= 4
                                && overworld)
                                .then(|| {
                                    let celestial = sky::celestial_angle(time_of_day, partial);
                                    let colour =
                                        clouds::colour(celestial, weather.rain, weather.thunder);
                                    let ticks = models::millis() as f64 / 50.0;
                                    clouds::frame(colour, camera.position, ticks)
                                });
                            renderer.set_clouds(clouds);
                        }
                        if let Some(network) = &self.network {
                            network.prioritize(renderer.mesh_view());
                        }
                        let empty = scoreboard::Scoreboard::default();
                        let (board, own_name) = snapshot
                            .as_ref()
                            .map_or((&empty, ""), |s| (&*s.scoreboard, s.username.as_str()));
                        let mut extra = Vec::new();
                        let mut heads = Vec::new();
                        let mut banners = Vec::new();
                        if let Some(scene_origin) = renderer.origin() {
                            self.particles.draw(
                                &mut extra,
                                partial,
                                scene_origin,
                                pose.yaw,
                                pose.pitch,
                            );
                            if let Some(world) =
                                self.network.as_ref().and_then(|n| n.world.try_read().ok())
                            {
                                terrain::open_chests(&mut extra, &world, partial, scene_origin);
                                heads = terrain::heads(&world, pose.position, scene_origin);
                                banners = terrain::banners(&world, pose.position, scene_origin);
                            }
                        }
                        let own = snapshot.as_ref().and_then(|s| s.own.as_ref());
                        let world_gui = self.view.world_gui();
                        let first_person = self.view.perspective == 0;
                        renderer.names = world_gui;
                        renderer.own_nametag = self.settings.toggles.own_nametag;
                        // TNT Timer: vanilla's 80 ticks until this server shows
                        // its own fuse.
                        renderer.tnt_fuse = self
                            .settings
                            .toggles
                            .tnt_timer
                            .then(|| snapshot.as_ref().and_then(|s| s.tnt_fuse).unwrap_or(80));
                        renderer.lyric = self.lyric_view.as_ref().and_then(|v| v.world.clone());
                        // Bob cosmetics: what the local player wears, and the
                        // music's beat for the parts that pulse with it.
                        let hologram = self
                            .lyric_view
                            .as_ref()
                            .filter(|v| !v.title.is_empty())
                            .map(|v| crate::cosmetics::Hologram {
                                title: v.title.clone(),
                                artist: v.artist.clone(),
                                pixels: v
                                    .art
                                    .as_ref()
                                    .and_then(|a| a.variants.raw32.first().cloned())
                                    .filter(|px| px.len() == 32 * 32 * 3)
                                    .unwrap_or_default(),
                                accent: [16, 8, 0].map(|s| ((v.accent >> s) & 0xFF) as f32 / 255.0),
                            });
                        crate::cosmetics::set_own(
                            snapshot
                                .as_ref()
                                .and_then(|s| s.own.as_ref())
                                .map_or(0, |(uuid, _)| *uuid),
                            &self.settings.cosmetics,
                            renderer.lyric.as_ref().map_or(0.0, |l| l.pulse),
                            hologram,
                        );
                        if let Some((id, at)) = &self.smoke_emote {
                            crate::cosmetics::freeze(id, *at);
                        }
                        if let Some(line) = renderer.lyric.as_mut() {
                            // The time this client shows (Time Changer), as the
                            // sky itself does.
                            let shown = match settings::TIMES[usize::from(
                                self.settings.toggles.time_changer,
                            ) % settings::TIMES.len()]
                            .1
                            {
                                ticks if ticks >= 0 => Some(ticks),
                                _ => snapshot.as_ref().map(|s| s.time_of_day),
                            };
                            // Constellation "At night".
                            if line.stars == 1 {
                                let night = shown.is_some_and(|t| {
                                    (13_000..23_000).contains(&t.rem_euclid(24_000))
                                });
                                line.stars = u8::from(night);
                            }
                            // Weather-aware lyrics: rain and golden hour.
                            line.rain = if self.settings.toggles.clear_weather {
                                0.0
                            } else {
                                snapshot.as_ref().map_or(0.0, |s| s.weather.rain)
                            };
                            if let Some(ticks) = shown {
                                let angle =
                                    sky::celestial_angle(ticks, partial) * std::f32::consts::TAU;
                                // Vanilla paints its sunrise fan while the sun is
                                // within this band of the horizon.
                                line.sunset = (1.0 - (angle.cos() / 0.4).abs()).clamp(0.0, 1.0);
                                // Moon: rotate(-90, Y) then rotate(angle, X) puts
                                // the moon at (sin, -cos, 0); east is yaw -90.
                                let (east, up) = (angle.sin(), -angle.cos());
                                let elevation = up.atan2(east.abs()).to_degrees();
                                line.moon = (line.moon_wanted && elevation > 8.0)
                                    .then_some((if east > 0.0 { -90.0 } else { 90.0 }, elevation));
                            }
                        }
                        renderer.hide_name = self.settings.toggles.nick_hider;
                        // `doRenderEntity` skips the debug box when debug info is reduced.
                        let reduced = self.settings.chat.reduced_debug
                            || snapshot.as_ref().is_some_and(|s| s.reduced_debug);
                        renderer.hitboxes = self.view.hitboxes && !reduced;
                        renderer.own_body = snapshot
                            .as_ref()
                            .filter(|s| !first_person && s.game_mode != 3)
                            .and_then(|s| own_body(s, pose, self.settings.skin_parts));
                        let hand_shown = self.view.hand();
                        if let Some(at) = self.smoke_inspect
                            && let Some(id) = snapshot
                                .as_ref()
                                .and_then(|s| s.hand.item.as_ref().map(|i| i.id))
                        {
                            self.inspect = Instant::now()
                                .checked_sub(Duration::from_secs_f32(at))
                                .map(|start| (id, start));
                        }
                        // Item Inspect ends on a swing, an item change or its own end.
                        if let Some((id, at)) = self.inspect
                            && snapshot.as_ref().is_none_or(|s| {
                                s.swing.is_some()
                                    || s.hand.item.as_ref().map(|i| i.id) != Some(id)
                                    || at.elapsed().as_secs_f32()
                                        > s.hand.item.as_ref().map_or(0.0, |i| {
                                            hand_anim::inspect_length(hand_anim::inspect_kind(i))
                                        })
                            })
                        {
                            self.inspect = None;
                        }
                        if self
                            .thrown
                            .as_ref()
                            .is_some_and(|(_, at)| at.elapsed().as_secs_f32() > hand_anim::THROW)
                        {
                            self.thrown = None;
                        }
                        let hand_frame = snapshot
                            .as_ref()
                            .filter(|s| s.game_mode != 3 && hand_shown)
                            .map(|s| {
                                let own_uuid = s.own.as_ref().map(|(uuid, _)| *uuid);
                                let (skin, slim) = own_uuid
                                    .and_then(|uuid| renderer.skin_of(uuid))
                                    .unwrap_or_else(|| {
                                        let slim = own_uuid
                                            .is_some_and(horizon_world_189::entities::slim_skin);
                                        let default = if slim {
                                            models::Texture::Alex
                                        } else {
                                            models::Texture::Steve
                                        };
                                        (default as u32, slim)
                                    });
                                hand::Frame {
                                    state: &s.hand,
                                    partial,
                                    swing: {
                                        let sent = s.swing.map_or(0.0, |v| {
                                            ((f32::from(v) + partial) / 6.0).min(1.0)
                                        });
                                        // A visual-only swing over vanilla's six ticks.
                                        let shown = self
                                            .using_swing
                                            .map(|at| at.elapsed().as_secs_f32() / 0.3)
                                            .filter(|&p| p < 1.0 && s.hand.using.is_some());
                                        shown.unwrap_or(sent)
                                    },
                                    skin,
                                    slim,
                                    sleeve: true,
                                    invisible: s.vitals.effects & (1 << 14) != 0,
                                    bobbing: self.view_bobbing,
                                    hurt_shake: !self.settings.toggles.no_hurt_cam,
                                    old_animations: self.settings.toggles.old_animations,
                                    look: [pose.pitch, pose.yaw],
                                    millis: models::millis(),
                                    item_scale: [1.0, 0.9, 0.8, 0.7, 0.6, 0.5][usize::from(
                                        self.settings.mods.get(mods::Mod::HeldItemScale),
                                    )
                                    .min(5)],
                                    inspect: self.inspect.map(|(_, at)| at.elapsed().as_secs_f32()),
                                    swing_style: hand_anim::SwingStyle::from_choice(
                                        self.settings.mods.get(mods::Mod::SwingStyle),
                                    ),
                                    block_style: self.settings.mods.get(mods::Mod::BlockStyle),
                                    smoke_block: self
                                        .smoke_frames
                                        .and_then(|_| std::env::var("BOB_SMOKE_BLOCK").ok())
                                        .and_then(|v| v.parse().ok()),
                                    thrown: self
                                        .thrown
                                        .as_ref()
                                        .map(|(item, at)| (item, at.elapsed().as_secs_f32())),
                                    cast: entities.iter().any(|(_, entity)| {
                                        entity.kind == horizon_world_189::entities::Kind::Object(90)
                                            && entity.data == s.entity_id
                                    }),
                                }
                            });
                        // `renderOverlays`: the fire overlay in first person while
                        // burning, outside spectator mode.
                        let fire = snapshot
                            .as_ref()
                            .filter(|s| {
                                first_person
                                    && s.game_mode != 3
                                    && (s.vitals.burning || self.smoke_burning)
                            })
                            .map(|_| {
                                let drop = if self.settings.toggles.low_fire {
                                    LOW_FIRE
                                } else {
                                    0.0
                                };
                                (models::millis() / 50, drop)
                            });
                        if let Err(error) = renderer.set_hand(hand_frame.as_ref(), fire) {
                            self.fail(event_loop, error);
                            return;
                        }
                        // `RenderFish` draws the local player's line from the camera.
                        // Third person draws it from the model's hand instead.
                        let angler = snapshot
                            .as_ref()
                            .filter(|s| s.game_mode != 3 && first_person)
                            .map(|s| models::Angler {
                                id: s.entity_id,
                                eye: pose.position,
                                yaw: pose.yaw,
                                pitch: pose.pitch,
                                swing: s
                                    .swing
                                    .map_or(0.0, |v| ((f32::from(v) + partial) / 6.0).min(1.0)),
                            });
                        // EntityRenderer.getMouseOver for the outline, each frame:
                        // only where vanilla draws it (players who may edit, not
                        // while aiming at an entity).
                        let outline = crate::outline::style(self.settings.toggles.outline)
                            .zip(snapshot.as_ref())
                            .filter(|(_, s)| {
                                matches!(s.game_mode, 0 | 1) && !s.aiming_entity && world_gui
                            })
                            .and_then(|(style, s)| {
                                let world = self.network.as_ref()?.world.try_read().ok()?;
                                let hit = self.selector.select(
                                    &world,
                                    &self.no_entities,
                                    pose.position,
                                    pose.yaw,
                                    pose.pitch,
                                    s.game_mode == 1,
                                );
                                let Some(horizon_physics_189::raycast::Hit::Block { at, .. }) = hit
                                else {
                                    return None;
                                };
                                let bounds =
                                    horizon_physics_189::raycast::selection_box(&world, at)?;
                                Some((
                                    horizon_physics_189::shapes::lo(bounds),
                                    horizon_physics_189::shapes::hi(bounds),
                                    style,
                                ))
                            });
                        self.cosmetics_sync.tick(
                            Instant::now(),
                            self.server
                                .as_ref()
                                .filter(|c| !c.offline)
                                .map(|c| &c.session),
                            &self.settings.cosmetics,
                            entities.iter().filter_map(|(_, e)| {
                                matches!(e.kind, horizon_world_189::entities::Kind::Player { .. })
                                    .then_some(e.uuid)
                            }),
                        );
                        // Markers, Levelhead and Tier Tagger: what the
                        // service knows about the players around.
                        let players: Vec<(u128, &str)> = entities
                            .iter()
                            .filter_map(|(_, e)| Some((e.uuid, e.profile.as_ref()?.name.as_str())))
                            .collect();
                        let own_team = board.team_of(own_name).map(|(team, _)| team.to_owned());
                        let teammates: Vec<u128> =
                            own_team.as_deref().map_or_else(Vec::new, |team| {
                                players
                                    .iter()
                                    .filter(|(_, name)| {
                                        board.team_of(name).is_some_and(|(t, _)| t == team)
                                    })
                                    .map(|(id, _)| *id)
                                    .collect()
                            });
                        let address = address_of(self.server.as_ref());
                        let hypixel = mods::is_hypixel(&address);
                        let m = &self.settings.mods;
                        let uuids: Vec<u128> = players.iter().map(|(id, _)| *id).collect();
                        self.cosmetics_sync.tick_social(
                            Instant::now(),
                            cosmetics_sync::Around {
                                server: &address,
                                teammates: if m.on(mods::Mod::Markers) {
                                    teammates.clone()
                                } else {
                                    Vec::new()
                                },
                                stats: m.on(mods::Mod::Levelhead) && hypixel,
                                tiers: m.on(mods::Mod::TierTagger),
                                crowd: m.on(mods::Mod::CrowdSync),
                            },
                            &uuids,
                        );
                        let now = Instant::now();
                        let mut beacons = Vec::new();
                        if m.on(mods::Mod::Waypoints) && !hypixel {
                            beacons.extend(waypoints::beacons(
                                &self.settings.waypoints,
                                &address,
                                pose.position,
                            ));
                        }
                        if m.on(mods::Mod::Markers) {
                            cosmetics_sync::known(|known| {
                                for (id, name) in &players {
                                    if let Some((at, placed)) = known.markers.get(id)
                                        && teammates.contains(id)
                                        && let Some(beacon) = waypoints::marker_beacon(
                                            &waypoints::Marker {
                                                at: *at,
                                                by: (*name).to_owned(),
                                                placed: *placed,
                                            },
                                            pose.position,
                                            now,
                                        )
                                    {
                                        beacons.push(beacon);
                                    }
                                }
                            });
                            self.markers.retain(|marker| {
                                now.duration_since(marker.placed).as_secs_f32()
                                    < waypoints::MARKER_LIFE
                            });
                            beacons.extend(
                                self.markers.iter().filter_map(|m| {
                                    waypoints::marker_beacon(m, pose.position, now)
                                }),
                            );
                        }
                        renderer.beacons = beacons;
                        renderer.tags = models::Tags::default();
                        let level_mode = m.get(mods::Mod::Levelhead);
                        let tier_tags = m.on(mods::Mod::TierTagger);
                        if (level_mode != 0 && hypixel) || tier_tags {
                            cosmetics_sync::known(|known| {
                                for (id, _) in &players {
                                    let mut parts = Vec::new();
                                    if hypixel && let Some(&(level, bw)) = known.stats.get(id) {
                                        parts.push(match level_mode {
                                            2 => format!("\u{a7}6{bw}\u{2730}"),
                                            _ => format!("\u{a7}bLevel \u{a7}e{}", level.floor()),
                                        });
                                    }
                                    if tier_tags && let Some(tier) = known.tiers.get(id) {
                                        parts.push(format!("\u{a7}d{tier}"));
                                    }
                                    if !parts.is_empty() {
                                        renderer.tags.above.insert(*id, parts.join(" \u{a7}7| "));
                                    }
                                }
                            });
                        }
                        renderer.tags.team = (m.on(mods::Mod::TeamView) && hypixel)
                            .then(|| teammates.iter().copied().collect());
                        // BOB_SMOKE_TAGS: Levelhead, a tier and Team View on
                        // the local player's own model (captures).
                        if std::env::var_os("BOB_SMOKE_TAGS").is_some()
                            && let Some((id, _)) = own
                        {
                            renderer.tags.above.insert(
                                *id,
                                "\u{a7}bLevel \u{a7}e142 \u{a7}7| \u{a7}dHT2".to_owned(),
                            );
                            renderer.tags.team = Some([*id].into_iter().collect());
                        }
                        renderer.tags.look = m.get(mods::Mod::NametagLook);
                        renderer.chunk_borders =
                            self.view.chunk_borders && m.on(mods::Mod::ChunkBorders);
                        renderer.stage = cosmetics::stage_timing()
                            .filter(|_| m.on(mods::Mod::EmoteStage))
                            .map(|(seconds, phase)| {
                                let mut feet = pose.position;
                                feet[1] -= f64::from(EYE_HEIGHT);
                                (seconds, phase, feet)
                            });
                        // The music lands on the floor: a ring on every bar,
                        // a burst every four bars.
                        let beat = cosmetics::dance_beat().filter(|_| renderer.stage.is_some());
                        if let (Some(beat), Some((_, _, feet))) = (beat, renderer.stage)
                            && self.stage_beat != Some(beat)
                            && beat % 4 == 0
                        {
                            self.particles.beat_burst(feet, beat % 16 == 0);
                        }
                        self.stage_beat = beat;
                        renderer.motion_blur_level = m.get(mods::Mod::MotionBlur);
                        models::set_world_mods(models::WorldMods {
                            shiny_pots: m.on(mods::Mod::ShinyPots),
                            drops: if m.on(mods::Mod::ItemPhysics) {
                                1
                            } else if m.on(mods::Mod::Items2d) {
                                2
                            } else {
                                0
                            },
                            view_yaw: camera.yaw,
                            skin_3d: m.on(mods::Mod::Skin3d),
                            eye: camera.position,
                            faces: m.on(mods::Mod::LivingFaces),
                        });
                        if let Err(error) = renderer.set_entities(
                            &entities,
                            partial,
                            board,
                            own_name,
                            own,
                            angler.as_ref(),
                            snapshot.as_ref().map_or(&[][..], |s| &s.cracks),
                            &extra,
                            &heads,
                            &banners,
                            outline,
                        ) {
                            self.fail(event_loop, error);
                            return;
                        }
                        // Render.doRenderShadowAndFire for what was drawn.
                        let mut shadow_quads = Vec::new();
                        if self.settings.video.entity_shadows
                            && let Some(world) =
                                self.network.as_ref().and_then(|n| n.world.try_read().ok())
                        {
                            shadows::vertices(
                                &world,
                                entities
                                    .iter()
                                    .map(|(_, e)| e)
                                    .chain(renderer.own_body.as_ref().map(|(_, e)| e)),
                                partial,
                                camera.position,
                                |at| terrain::light_at(&world, at),
                                &mut shadow_quads,
                            );
                        }
                        renderer.set_shadows(&shadow_quads);
                        // GuiInventory's player model.
                        let model = snapshot
                            .as_ref()
                            .filter(|s| {
                                s.view.open
                                    && s.view.kind == inventory::Kind::Player
                                    && s.vitals.health > 0.0
                            })
                            .and_then(|s| {
                                let at = hud::inventory_model_point(&s.view, renderer.layout);
                                own_model(s, self.settings.skin_parts).map(|entity| (entity, at))
                            });
                        let shown = model.as_ref().map(|(entity, _)| entity);
                        let at = model.as_ref().map_or((0.0, 0.0), |(_, at)| *at);
                        let picker = self.emote_picker.as_deref().filter(|picker| picker.open);
                        let stage = if let Some(picker) = picker {
                            Some(picker.stage(renderer.layout))
                        } else {
                            self.menu.locker_stage(renderer.layout)
                        };
                        let stage = stage.zip(snapshot.as_ref()).and_then(|(stage, s)| {
                            own_model(s, self.settings.skin_parts).map(|e| (e, stage))
                        });
                        let placed = match &stage {
                            Some((entity, stage)) => {
                                let preview = picker.and_then(|picker| {
                                    picker.preview(ui_motion::reduced(&self.settings))
                                });
                                renderer.set_stage_model(entity, *stage, preview)
                            }
                            None => renderer.set_inventory_model(shown, at, mouse),
                        };
                        if let Err(error) = placed {
                            self.fail(event_loop, error);
                            return;
                        }
                        if let Some(snapshot) = &snapshot {
                            // Only isolated smoke captures: never clear a player's live history or an explicitly opened chat preview.
                            if self.smoke_frames.is_some()
                                && self.capture.is_some()
                                && !self.chat.open
                            {
                                self.chat.clear();
                            }
                            let (hud, chat) = (&mut self.hud, &mut self.chat);
                            let tab_held = self.tab_held || self.smoke_tab;
                            let sample = self.metrics.sample(self.started.elapsed());
                            let frame_ms = self.frame_time.millis();
                            let (settings, menu, rects) =
                                (&self.settings, &self.menu, &mut self.hud_rects);
                            let pause = &self.pause;
                            // Victory Cam is a clean shot: no HUD.
                            let overlay = self.victory_now.is_none()
                                && self.view.overlay(
                                    snapshot.view.open
                                        || snapshot.vitals.health <= 0.0
                                        || chat.open
                                        || menu.visible()
                                        || pause.active(),
                                );
                            let keys = self.keyboard.keys(&self.settings.bindings);
                            let buttons = self.metrics.held();
                            let ping = snapshot
                                .own
                                .as_ref()
                                .and_then(|(uuid, _)| snapshot.tab.entries.get(uuid))
                                .map(|entry| entry.ping);
                            let yaw = pose.yaw;
                            // The facts only the newer HUD mods read, looked
                            // up only while one of them is shown.
                            let wants = |kind: settings::HudKind| {
                                settings.hud(kind).enabled || menu.editing
                            };
                            let clock = wants(settings::HudKind::Clock)
                                .then(|| {
                                    let now = std::time::SystemTime::now()
                                        .duration_since(std::time::UNIX_EPOCH)
                                        .ok()?
                                        .as_secs()
                                        as i64;
                                    let local = now + horizon_threads::utc_offset()?;
                                    u32::try_from(local.rem_euclid(86_400)).ok()
                                })
                                .flatten();
                            let memory = wants(settings::HudKind::Memory)
                                .then(horizon_threads::process_memory::resident_bytes)
                                .flatten();
                            // The player's own 36 slots end every window.
                            let slots = &snapshot.view.slots;
                            let player_slots = &slots[slots.len().saturating_sub(36)..];
                            let held = slots
                                .get(
                                    slots.len().saturating_sub(9)
                                        + usize::from(snapshot.view.selected),
                                )
                                .and_then(Option::as_ref);
                            let server = self.server.as_ref().map_or_else(String::new, |s| {
                                if s.port == 25565 {
                                    s.host.clone()
                                } else {
                                    format!("{}:{}", s.host, s.port)
                                }
                            });
                            let pack = settings.resource_packs.first().map_or_else(
                                || "Default".to_owned(),
                                |name| name.trim_end_matches(".zip").to_owned(),
                            );
                            let debug_text = (self.view.debug && overlay).then(|| {
                                let cpu = self.cpu_name.get_or_insert_with(cpu_name).clone();
                                let (display, gpu, sections, view_distance) =
                                    renderer.debug_facts();
                                let network = self.network.as_ref();
                                let stats = network.map(|n| &n.mesh_stats);
                                let sent = stats.map_or(0, |s| {
                                    s.sent.load(std::sync::atomic::Ordering::Relaxed)
                                });
                                if self.rebuilds.0.elapsed() >= Duration::from_secs(1) {
                                    let meshed = sent.saturating_sub(self.rebuilds.1);
                                    self.rebuilds = (
                                        Instant::now(),
                                        sent,
                                        u32::try_from(meshed * 16).unwrap_or(u32::MAX),
                                    );
                                }
                                let world = network.and_then(|n| n.world.try_read().ok());
                                let feet = snapshot.current;
                                let block = feet.map(|v| v.floor() as i32);
                                let here = world.as_ref().and_then(|world| {
                                    let column = world
                                        .column(block[0].div_euclid(16), block[2].div_euclid(16))?;
                                    Some(debug::Here {
                                        biome: column.biome(
                                            block[0].rem_euclid(16) as u8,
                                            block[2].rem_euclid(16) as u8,
                                        ),
                                        light: world.light(block[0], block[1], block[2]),
                                        difficulty: snapshot.difficulty,
                                        time_of_day: snapshot.time_of_day,
                                    })
                                });
                                let looking_at = world
                                    .as_ref()
                                    .filter(|_| !snapshot.aiming_entity)
                                    .and_then(|world| {
                                        let hit = self.selector.select(
                                            world,
                                            &self.no_entities,
                                            pose.position,
                                            pose.yaw,
                                            pose.pitch,
                                            snapshot.game_mode == 1,
                                        );
                                        let Some(horizon_physics_189::raycast::Hit::Block {
                                            at,
                                            ..
                                        }) = hit
                                        else {
                                            return None;
                                        };
                                        let state = world.block(at[0], at[1], at[2])?;
                                        Some((
                                            at,
                                            horizon_world_189::blocks::block(state.block_id()).name,
                                        ))
                                    });
                                let columns = world.as_ref().map_or(0, |w| w.column_count());
                                drop(world);
                                let limit = self.settings.toggles.fps_limit;
                                let info = debug::Info {
                                    fps: sample.fps.unwrap_or(0),
                                    chunk_updates: self.rebuilds.2,
                                    fps_limit: (limit != 0 && limit != u32::MAX).then_some(limit),
                                    vsync,
                                    sections,
                                    view_distance,
                                    mesher: [
                                        stats.map_or(0, |s| {
                                            s.pending.load(std::sync::atomic::Ordering::Relaxed)
                                        }),
                                        usize::try_from(sent.saturating_sub(self.meshes_applied))
                                            .unwrap_or(0),
                                        stats.map_or(0, |s| {
                                            s.idle.load(std::sync::atomic::Ordering::Relaxed)
                                        }),
                                    ],
                                    entities: (renderer.entities_drawn, entities.len() + 1),
                                    particles: self.particles.len(),
                                    columns,
                                    feet,
                                    yaw: pose.yaw,
                                    pitch: pose.pitch,
                                    here,
                                    looking_at,
                                    reduced: snapshot.reduced_debug
                                        || self.settings.chat.reduced_debug,
                                    build: updater::BUILD.unwrap_or("dev"),
                                    cpu: &cpu,
                                    display,
                                    gpu: &gpu,
                                };
                                (debug::left(&info), debug::right(&info))
                            });
                            // Alt+F3's frame-time graph, with the cap's line.
                            let limit = self.settings.toggles.fps_limit;
                            let lagometer =
                                (self.view.lagometer && debug_text.is_some()).then(|| {
                                    (
                                        &self.frame_timer,
                                        (limit != 0 && limit != u32::MAX).then_some(limit),
                                    )
                                });
                            // Bridge Trainer's card and its pace.
                            let bridge_card = bridge::graph(self.settings.toggles.bridge_trainer)
                                .then(|| {
                                    (
                                        &self.bridge,
                                        bridge::target_bps(self.settings.toggles.bridge_target),
                                    )
                                });
                            if self
                                .smoke_frames
                                .is_some_and(|limit| self.frames + 1 >= limit)
                                && self.capture.is_some()
                                && let Ok(mode) = std::env::var("BOB_SMOKE_SPRINT_REVIEW")
                            {
                                self.fight_mode.smoke_review(&mode, Instant::now());
                            }
                            let review = self.fight_mode.review_summary();
                            let lyric_view = self.lyric_view.as_ref();
                            let quickplay = self.quickplay_wheel;
                            let wheel_page = self.wheel_page;
                            let boss = boss_status(&entities, snapshot.current);
                            // Inspect Story Mode: enchanted items light up,
                            // named ones show their name on a ribbon.
                            let story = self.inspect.and_then(|(_, at)| {
                                let item = snapshot.hand.item.as_ref()?;
                                let length =
                                    hand_anim::inspect_length(hand_anim::inspect_kind(item));
                                Some((
                                    item,
                                    (at.elapsed().as_secs_f32() / length.max(0.1)).min(1.0),
                                ))
                            });
                            models::set_glint_boost(
                                story
                                    .filter(|(i, _)| models::has_glint(i))
                                    .map_or(0.0, |(_, t)| (t * std::f32::consts::PI).sin().powi(2)),
                            );
                            let ribbon = story.and_then(|(item, t)| {
                                Some((crate::tooltip::custom_name(item)?.to_owned(), t))
                            });
                            let target = self
                                .settings
                                .mods
                                .on(mods::Mod::TargetHud)
                                .then_some(self.last_hit)
                                .flatten()
                                .and_then(|(id, at)| {
                                    let age = at.elapsed().as_secs_f32();
                                    let (_, e) = entities.iter().find(|(eid, _)| *eid == id)?;
                                    let entry = snapshot.tab.entries.get(&e.uuid)?;
                                    (age < hud::TARGET_SECONDS && e.health > 0.0).then(|| {
                                        hud::Target {
                                            uuid: e.uuid,
                                            name: entry
                                                .display
                                                .clone()
                                                .unwrap_or_else(|| entry.name.clone()),
                                            held: e.equipment[0].clone(),
                                            age,
                                        }
                                    })
                                })
                                // Smoke captures have nobody to hit: stand
                                // in with yourself.
                                .or_else(|| {
                                    (self.smoke_frames.is_some()
                                        && std::env::var_os("BOB_SMOKE_TARGET").is_some())
                                    .then(|| hud::Target {
                                        uuid: snapshot.own.as_ref().map_or(0, |(uuid, _)| *uuid),
                                        name: snapshot.username.clone(),
                                        held: snapshot
                                            .view
                                            .slots
                                            .get(
                                                snapshot.view.slots.len().saturating_sub(9)
                                                    + usize::from(snapshot.view.selected.min(8)),
                                            )
                                            .cloned()
                                            .flatten(),
                                        age: 1.0,
                                    })
                                });
                            let now = Instant::now();
                            let cooldowns = self.cooldowns.lines(now);
                            let stopwatch = self.stopwatch.read(now);
                            let playtime = self.started.elapsed().as_secs();
                            let popup = self
                                .popup
                                .as_ref()
                                .filter(|(_, at)| at.elapsed() < POPUP_LIFE)
                                .filter(|_| self.settings.mods.on(mods::Mod::RequestPopups))
                                // Not over the menu (the locker's player draws
                                // between the interface and the overlay).
                                .filter(|_| !self.menu.open)
                                .map(|(request, at)| (request.clone(), at.elapsed()));
                            let result = renderer.draw_ui(tick, |canvas, registry, skin| {
                                let frame = hud::Frame {
                                    ribbon: ribbon.clone(),
                                    target: target.as_ref(),
                                    active_mods: (!self.active_mods.is_empty())
                                        .then_some(&self.active_mods[..]),
                                    view: &snapshot.view,
                                    vitals: snapshot.vitals,
                                    game_mode: snapshot.game_mode,
                                    hardcore: snapshot.hardcore,
                                    experience: snapshot.experience,
                                    mouse,
                                    tick,
                                    scoreboard: &snapshot.scoreboard,
                                    tab: &snapshot.tab,
                                    own_name: &snapshot.username,
                                    hide_name: settings.toggles.nick_hider,
                                    tab_held,
                                    heads: snapshot.encrypted,
                                    skin,
                                    sidebar_numbers: settings.toggles.scoreboard_numbers,
                                    crosshair: settings.toggles.crosshair,
                                    boss: boss.clone(),
                                    boss_bar: settings.mods.get(mods::Mod::BossBar),
                                    title_size: settings.mods.get(mods::Mod::TitleScale),
                                    scoreboard_look: settings.mods.get(mods::Mod::ScoreboardLook),
                                    tab_ping_numbers: settings.mods.on(mods::Mod::TabPing),
                                    item_info: settings.mods.on(mods::Mod::ItemInfo),
                                };
                                if overlay {
                                    hud.draw(canvas, registry, &frame);
                                }
                                if let Some((left, right)) = &debug_text {
                                    debug::draw(canvas, left, right);
                                }
                                if let Some((timer, cap)) = lagometer {
                                    debug::lagometer(canvas, timer, cap);
                                }
                                // The mods would sit under the debug text.
                                if overlay
                                    && debug_text.is_none()
                                    && ((!snapshot.view.open && snapshot.vitals.health > 0.0)
                                        || menu.editing)
                                {
                                    let mods = hud_mods::ModFrame {
                                        settings,
                                        keys,
                                        buttons,
                                        cps: [sample.left, sample.right],
                                        fps: sample.fps,
                                        frame_ms,
                                        armor: &snapshot.armor,
                                        potions: &snapshot.potions,
                                        position: snapshot.current,
                                        yaw,
                                        ping,
                                        clock,
                                        inventory: player_slots,
                                        held,
                                        food: snapshot.vitals.food,
                                        saturation: snapshot.vitals.saturation,
                                        server: &server,
                                        pack: &pack,
                                        memory,
                                        time_of_day: snapshot.time_of_day,
                                        combo: snapshot.combo,
                                        bridge: bridge_card,
                                        lyrics: lyric_view,
                                        cooldowns: &cooldowns,
                                        stopwatch,
                                        playtime,
                                    };
                                    *rects = hud_mods::draw(
                                        canvas,
                                        registry,
                                        &mods,
                                        menu.editing || menu.selected_hud().is_some(),
                                        menu.dragging().or(menu.selected_hud()),
                                    );
                                    if let Some(view) = lyric_view {
                                        lyrics::draw_overlay(canvas, view);
                                    }
                                    if let Some(aim) = quickplay {
                                        let choices: Vec<radial::Choice<'_>> = radial::QUICKPLAY
                                            .iter()
                                            .map(|(name, _)| radial::Choice { name, icon: None })
                                            .collect();
                                        radial::draw(
                                            canvas,
                                            aim,
                                            &choices,
                                            wheel_page,
                                            "Quickplay",
                                        );
                                    }
                                    if let Some((request, age)) = &popup {
                                        radial::request_popup(canvas, request, *age);
                                    }
                                }
                                if overlay {
                                    chat.draw(canvas, tick, mouse);
                                    hud.draw_after_chat(canvas, &frame);
                                }
                                if snapshot.view.open && snapshot.vitals.health > 0.0 {
                                    hud::inventory(
                                        canvas,
                                        registry,
                                        &snapshot.view,
                                        mouse,
                                        settings.toggles.advanced_tooltips,
                                    );
                                }
                                if menu.visible() {
                                    menu.draw(canvas, settings, mouse, rects);
                                }
                                pause.draw(canvas, settings, mouse);
                                if let Some(picker) = picker {
                                    let key =
                                        bindings::name(settings.bindings.key(Bind::EmoteQuickPlay))
                                            .unwrap_or("?");
                                    picker.draw(canvas, mouse, key);
                                }
                                if let Some(review) = review {
                                    pause.draw_review(canvas, settings, review);
                                }
                            });
                            if let Err(error) = result {
                                self.fail(event_loop, error);
                                return;
                            }
                        }
                    }
                    if self.connection.active() {
                        let screen = &self.connection;
                        let target = self.server.as_ref().map_or_else(String::new, |s| {
                            if s.port == 25565 {
                                s.host.clone()
                            } else {
                                format!("{}:{}", s.host, s.port)
                            }
                        });
                        if let Err(error) = renderer
                            .draw_ui(tick, |canvas, _, _| screen.draw(canvas, mouse, &target))
                        {
                            self.fail(event_loop, error);
                            return;
                        }
                    } else if self.network.is_none()
                        && let Some(launcher) = &mut self.launcher
                    {
                        let status = self
                            .updater
                            .as_ref()
                            .map_or(updater::Status::Off, updater::Updater::status);
                        let settings = &self.settings;
                        if let Err(error) = renderer.draw_ui(tick, |canvas, _registry, skin| {
                            launcher.draw(canvas, skin, settings, &status, mouse);
                        }) {
                            self.fail(event_loop, error);
                            return;
                        }
                    }
                    // Captures also wait for artwork still decoding.
                    let last = self
                        .smoke_frames
                        .is_some_and(|limit| self.frames + 1 >= limit)
                        && (self.network.is_none() || renderer.world_ready())
                        && renderer.art_ready();
                    if last && self.capture.is_some() {
                        eprintln!(
                            "LYRICS_FIGHT_CAPTURE alpha={:.3} quiet_blocked={} last_activity_ms={:?}",
                            self.fight_mode.alpha(Instant::now()),
                            fight_mode::blocked(),
                            self.fight.0.map(|t| t.elapsed().as_millis())
                        );
                    }
                    if last && self.capture.is_some() {
                        eprintln!(
                            "SPRINT_REVIEW_LAYOUT app={} settings={} ring_bytes={} enabled={}",
                            std::mem::size_of::<App>(),
                            std::mem::size_of::<settings::Settings>(),
                            std::mem::size_of::<fight_mode::review::Review>(),
                            self.settings.toggles.sprint_review
                        );
                        if let Some(review) = self.fight_mode.review_summary() {
                            eprintln!(
                                "SPRINT_REVIEW_CAPTURE attacks={} matched={} mean_ms={:?} bins={:?} truncated={}",
                                review.attacks,
                                review.matched,
                                review.mean_ms,
                                review.bins,
                                review.truncated
                            );
                        } else {
                            eprintln!("SPRINT_REVIEW_CAPTURE hidden");
                        }
                    }
                    let capture = match (last, self.smoke_seq) {
                        (true, Some((done, count, fps))) if done + 1 < count => {
                            // A sequence: this frame's picture, then the next
                            // moment, and one more frame before the run ends.
                            self.smoke_seq = Some((done + 1, count, fps));
                            if let Some((_, at)) = self.smoke_emote.as_mut() {
                                *at += 1.0 / fps;
                            }
                            if let Some(at) = self.smoke_inspect.as_mut() {
                                *at += 1.0 / fps;
                            }
                            self.smoke_frames = self.smoke_frames.map(|limit| limit + 1);
                            self.capture.as_ref().map(|base| seq_path(base, done))
                        }
                        (true, Some((done, _, _))) => {
                            self.capture.take().map(|base| seq_path(&base, done))
                        }
                        (true, None) => self.capture.take(),
                        _ => None,
                    };
                    if self
                        .smoke_frames
                        .is_some_and(|limit| self.frames + 120 >= limit)
                        && (self.network.is_none() || renderer.world_ready())
                        && std::mem::take(&mut self.smoke_screenshot)
                    {
                        renderer.screenshot = true;
                    }
                    let offscreen = renderer.offscreen_frames;
                    let readback = capture.is_some() || renderer.screenshot;
                    match renderer.render(capture.as_deref(), self.smoke_frames.is_some()) {
                        Ok(true) => {
                            self.auto_in_flight.frame(Instant::now());
                            if vsync && !readback && renderer.offscreen_frames == offscreen {
                                let age = self.pacer.presented(pacing::Frame {
                                    planned: self.planned.take().filter(|_| self.jit),
                                    sampled: frame_started,
                                    waited: renderer.acquire_wait,
                                    acquired: renderer.acquired_at,
                                    presented: renderer.presented_at,
                                });
                                if let Some(age) = age
                                    && self.smoke_frames.is_some()
                                    && (self.network.is_none() || renderer.world_ready())
                                {
                                    self.input_ages.record(age);
                                }
                                if self.jit {
                                    self.next_frame = self.pacer.next_start(Instant::now());
                                }
                            }
                            if let Some(shot) = renderer.shot.take() {
                                let done = self.screenshots.0.clone();
                                match (shot, &self.screenshot_dir) {
                                    (Ok(pixels), Some(dir)) => {
                                        screenshot::save(pixels, dir.clone(), done);
                                    }
                                    (Ok(_), None) => {
                                        let _ = done.send(Err("no home folder".into()));
                                    }
                                    (Err(error), _) => {
                                        let _ = done.send(Err(error));
                                    }
                                }
                            }
                            if (self.network.is_none() || renderer.world_ready())
                                && renderer.art_ready()
                            {
                                if self.frames == 0 {
                                    if self.network.is_some() {
                                        startup::mark("world_ready");
                                    } else if self.launcher.is_some() {
                                        startup::mark("launcher_ready");
                                    }
                                }
                                self.frames += 1;
                                if renderer.offscreen_frames == offscreen {
                                    self.metrics.presented(self.started.elapsed());
                                }
                                self.frame_time.record(
                                    frame_started
                                        .elapsed()
                                        .saturating_sub(renderer.acquire_wait + renderer.gpu_time),
                                );
                                if self.bench && capture.is_none() {
                                    let now = Instant::now();
                                    let gpu = renderer.gpu_time;
                                    self.bench_gpu.record(gpu);
                                    self.bench_cpu
                                        .record(frame_started.elapsed().saturating_sub(gpu));
                                    let draws = renderer.take_draws();
                                    if let Some(last) = self.bench_last.replace(now) {
                                        self.bench_wall.record(now - last);
                                        if let Some(bench) = &mut self.trace_bench {
                                            let allocations = bench.main_thread_allocations();
                                            bench.frame(&trace_bench::Frame {
                                                interval: now - last,
                                                cpu: frame_started.elapsed().saturating_sub(gpu),
                                                gpu,
                                                draws,
                                                allocations,
                                            });
                                        }
                                    }
                                }
                                if self.smoke_frames.is_some() && capture.is_none() {
                                    self.frame_stats.record(frame_started.elapsed());
                                    // Pacing counts only frames the display took:
                                    // macOS throttles a covered window.
                                    let now = Instant::now();
                                    let shown = renderer.offscreen_frames == offscreen;
                                    let last = self.last_present.take();
                                    if shown {
                                        if let Some(last) = last {
                                            self.frame_intervals.record(now - last);
                                        }
                                        self.last_present = Some(now);
                                    }
                                }
                            }
                        }
                        Ok(false) => {}
                        Err(error) => {
                            self.fail(event_loop, error);
                            return;
                        }
                    }
                }
                if self.trace_bench.as_ref().is_some_and(|bench| bench.ended)
                    && let Some(bench) = self.trace_bench.take()
                {
                    for line in bench.report() {
                        eprintln!("{line}");
                    }
                    eprintln!("BOBTRACE_DONE frames={}", self.frames);
                    event_loop.exit();
                    return;
                }
                if self.smoke_frames.is_some_and(|limit| self.frames >= limit) {
                    let mode = if self.network.is_some() {
                        "WORLD_METAL"
                    } else {
                        "METAL"
                    };
                    self.frame_stats.report("FRAME_SUBMIT_US");
                    self.frame_intervals.report("FRAME_INTERVAL_US");
                    if let Some(renderer) = &self.renderer {
                        renderer.report_presents();
                    }
                    self.input_ages.report("FRAME_INPUT_AGE_US");
                    eprintln!(
                        "PACING jit={} misses={} budget_us={}",
                        self.jit,
                        self.pacer.misses,
                        self.pacer.budget().as_micros()
                    );
                    if self.bench {
                        self.bench_cpu.report("BENCH_CPU_US");
                        self.bench_gpu.report("BENCH_GPU_US");
                        self.bench_wall.report("BENCH_FRAME_US");
                        eprintln!("BENCH_FPS mean={:.0}", self.bench_wall.mean_rate());
                    }
                    eprintln!(
                        "{mode}_SMOKE_PASS frames={} elapsed_ms={} columns={} offscreen_frames={}",
                        self.frames,
                        self.started.elapsed().as_millis(),
                        self.renderer.as_ref().map_or(0, Renderer::column_count),
                        self.renderer.as_ref().map_or(0, |r| r.offscreen_frames)
                    );
                    event_loop.exit();
                }
            }
            _ => {}
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        event: DeviceEvent,
    ) {
        let raw = self.raw_mouse.as_ref().is_some_and(|raw| raw.events() > 0);
        if self.captured
            && !raw
            && let DeviceEvent::MouseMotion { delta } = event
            && delta.0.is_finite()
            && delta.1.is_finite()
        {
            self.mouse.0 += delta.0;
            self.mouse.1 += delta.1;
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.pack_reload.is_some() {
            self.finish_pack_reload();
        }
        if self.closing {
            // The game is running; finish installing the update, then go.
            if self.updating() {
                event_loop.set_control_flow(ControlFlow::WaitUntil(
                    Instant::now() + Duration::from_millis(500),
                ));
            } else {
                event_loop.exit();
            }
            return;
        }
        match (self.settings.toggles.raw_input, self.raw_mouse.is_some()) {
            (true, false) => {
                let raw = horizon_threads::raw_mouse::RawMouse::new();
                eprintln!("RAW_MOUSE on mice={}", raw.mice());
                self.raw_mouse = Some(raw);
            }
            (false, true) => {
                self.raw_mouse = None;
                eprintln!("RAW_MOUSE off");
            }
            _ => {}
        }
        // Upload rebuilt columns within a frame-sized budget, and when pacing
        // just in time only in the idle time before the next frame starts.
        let started = Instant::now();
        let paced = self.schedule() == pacing::Schedule::Vsync && self.pacer.has_phase();
        let upload = pacing::upload_budget(started, self.next_frame, self.jit, paced);
        while started.elapsed() < upload {
            let update = self
                .network
                .as_ref()
                .and_then(|network| network.meshes.try_recv().ok());
            let Some(update) = update else {
                break;
            };
            self.meshes_applied += 1;
            if let Some(bench) = &mut self.trace_bench
                && update.mesh.is_some()
            {
                bench.mesh(update.latency);
            }
            if let Some(renderer) = &mut self.renderer
                && let Err(error) = renderer.apply_mesh(update)
            {
                self.fail(event_loop, error);
                return;
            }
        }
        if self.display_checked.elapsed() >= Duration::from_secs(1)
            && let Some(renderer) = &self.renderer
        {
            self.display_checked = Instant::now();
            // Mice GameController finds after launch (or plugged in later).
            if let Some(raw) = &mut self.raw_mouse {
                let before = raw.mice();
                raw.refresh();
                if raw.mice() != before {
                    eprintln!("RAW_MOUSE mice={}", raw.mice());
                }
            }
            let period = frame_period(&renderer.window);
            if period != self.frame_period {
                eprintln!("DISPLAY_REFRESH frame_period_us={}", period.as_micros());
                self.frame_period = period;
                self.pacer.set_period(refresh_period(&renderer.window));
            }
        }
        // Vanilla takes ingame focus once the world loads.
        let positioned = self
            .network
            .as_ref()
            .and_then(|network| network.shared.lock().ok().map(|shared| shared.positioned))
            .unwrap_or(false);
        if positioned && self.focused && !self.auto_captured && self.smoke_frames.is_none() {
            self.auto_captured = true;
            self.capture_cursor();
        }
        if positioned
            && let Some(pitch) = self.smoke_pitch.take()
            && let Some(network) = &self.network
            && let Ok(mut shared) = network.shared.lock()
        {
            shared.pitch = pitch;
        }
        if positioned && std::mem::take(&mut self.smoke_pause) {
            self.pause.open();
        }
        if positioned && std::mem::take(&mut self.smoke_settings) {
            self.pause.open_settings();
        }
        if positioned && std::mem::take(&mut self.smoke_sounds) {
            self.pause.open_sounds();
        }
        if positioned && std::mem::take(&mut self.smoke_skin) {
            self.pause.open_skin();
        }
        if positioned && std::mem::take(&mut self.smoke_controls) {
            self.pause.open_controls();
        }
        if positioned && std::mem::take(&mut self.smoke_chat_settings) {
            self.pause.open_chat_settings();
        }
        if positioned && std::mem::take(&mut self.smoke_stats) {
            self.pause.open_stats();
            self.request_stats();
        }
        if positioned && std::mem::take(&mut self.smoke_video_settings) {
            self.pause.open_video_settings();
            if self.smoke_video_bottom
                && let Some(renderer) = &self.renderer
            {
                self.pause.scroll(renderer.layout, (0.0, 0.0), -100);
            }
        }
        if positioned && std::mem::take(&mut self.smoke_packs) {
            self.pause.open_packs(&self.settings);
        }
        if positioned && std::mem::take(&mut self.smoke_pack_reload) {
            self.settings.resource_packs = packs::directory()
                .map(|folder| horizon_assets_189::packs::discover(&folder))
                .unwrap_or_default()
                .into_iter()
                .map(|pack| pack.name)
                .collect();
            self.reload_packs();
        }
        // Clear Glass changes the glass textures: reload resources.
        let glass = self.settings.mods.get(mods::Mod::ClearGlass);
        if glass != self.clear_glass {
            // The first frame with the default needs no reload.
            let reload = !(self.clear_glass == u8::MAX && glass == 0);
            self.clear_glass = glass;
            terrain::CLEAR_GLASS.store(glass, std::sync::atomic::Ordering::Relaxed);
            if reload {
                self.reload_packs();
            }
        }
        if positioned && std::mem::take(&mut self.smoke_menu) {
            self.menu.toggle();
            if let Some(tab) = self.smoke_menu_tab {
                self.menu.category = menu::Category::ALL
                    .get(tab)
                    .copied()
                    .unwrap_or(menu::Category::Gameplay);
            }
            if let Some(index) = self.smoke_menu_focus {
                self.menu.smoke_focus(index);
            }
            if self.smoke_mod_settings {
                self.menu.selected = Some(menu::Entry::Hud(settings::HudKind::Fps));
            }
            // BOB_SMOKE_SHEET=<mod id> opens that poster's sheet (captures).
            if let Ok(id) = std::env::var("BOB_SMOKE_SHEET") {
                self.menu.smoke_focus_id(&id, &self.settings);
            }
            // BOB_SMOKE_LOCKER=<tab> opens the cosmetics locker (captures).
            if let Some(tab) = std::env::var("BOB_SMOKE_LOCKER")
                .ok()
                .and_then(|v| v.parse().ok())
            {
                self.menu.smoke_locker(tab);
            }
        }
        if positioned && std::mem::take(&mut self.smoke_hud_editor) {
            self.menu.editing = true;
        }
        if positioned && std::mem::take(&mut self.smoke_inventory) {
            if let Some(network) = &self.network
                && let Ok(mut state) = network.shared.lock()
            {
                state
                    .input
                    .actions
                    .push_back(gameplay::Action::OpenInventory);
            }
            if let Some(renderer) = &self.renderer {
                let layout = renderer.layout;
                let (left, top) = (
                    ((layout.width as i32 - 176) / 2) as f64,
                    ((layout.height as i32 - 166) / 2) as f64,
                );
                self.cursor = ((left + 16.0) * layout.factor, (top + 150.0) * layout.factor);
            }
            eprintln!("SMOKE_INVENTORY_OPENED");
        }
        if positioned && let Some(text) = self.smoke_chat.take() {
            self.open_chat("");
            for c in text.chars() {
                self.chat_key(KeyCode::KeyA, Some(&c.to_string()));
            }
            self.chat_key(KeyCode::Enter, None);
            self.open_chat("/");
            eprintln!("SMOKE_CHAT_SENT chars={}", text.chars().count());
        }
        if self.watchdog.is_some() {
            let tick = self
                .network
                .as_ref()
                .and_then(|n| n.shared.lock().ok().map(|s| s.moves_sent))
                .unwrap_or(0);
            let steps = self
                .watchdog
                .as_mut()
                .map(|w| w.due(tick))
                .unwrap_or_default();
            for step in steps {
                match step {
                    watchdog::Step::Key(key, pressed) => {
                        self.key_input(event_loop, key, pressed, false, None);
                    }
                    watchdog::Step::Click(button, pressed) => {
                        self.mouse_input(event_loop, button, pressed);
                    }
                    watchdog::Step::Capture => {
                        self.capture_cursor();
                        // A smoke window may not hold focus to lock the
                        // pointer; the game still treats it as captured.
                        self.captured = true;
                        self.publish_keys();
                    }
                    watchdog::Step::Done => {
                        if let Some(review) = &self.fight_mode.review
                            && let Ok(review) = review.lock()
                        {
                            let (down, up, attacks) = review.counts();
                            eprintln!(
                                "WATCHDOG_REVIEW forward_down={down} forward_up={up} attacks={attacks}"
                            );
                        }
                        eprintln!("WATCHDOG_SCRIPT_DONE ticks={tick}");
                        event_loop.exit();
                        return;
                    }
                }
            }
        }
        if let Some(error) = self
            .network
            .as_ref()
            .and_then(|network| network.errors.try_recv().ok())
        {
            self.disconnected(event_loop, error);
            return;
        }
        if self
            .smoke_frames
            .is_some_and(|limit| self.started.elapsed() > Duration::from_secs(limit / 20 + 30))
        {
            self.fail(
                event_loop,
                "Metal smoke timed out before presenting the requested frames",
            );
            return;
        }
        let now = Instant::now();
        if now >= self.next_frame {
            if let Some(renderer) = &self.renderer {
                renderer.window.request_redraw();
                self.planned = Some(self.next_frame);
            }
            self.next_frame = now + self.redraw_period();
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_frame));
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.release_cursor();
        self.network.take();
        if self.fight_mode.settings_pending.get() {
            fight_mode::wait();
            self.save_settings();
        }
    }
}

/// The display `window` is on, as `BOB_DISPLAY` carries it: its desktop
/// origin in physical pixels, "x,y".
fn display_of(window: &Window) -> Option<String> {
    let origin = window.current_monitor()?.position();
    Some(format!("{},{}", origin.x, origin.y))
}

/// Where a new window goes so it opens centred on the display `BOB_DISPLAY`
/// names (the launcher's, for the game; the game's, for the launcher it
/// reopens), or on the main display when there is none.
fn display_origin(
    event_loop: &ActiveEventLoop,
    window_size: &[u32; 2],
) -> Option<winit::dpi::PhysicalPosition<i32>> {
    let wanted = std::env::var("BOB_DISPLAY").ok().and_then(|value| {
        let (x, y) = value.split_once(',')?;
        Some((x.trim().parse::<i32>().ok()?, y.trim().parse::<i32>().ok()?))
    });
    let monitor = wanted
        .and_then(|(x, y)| {
            event_loop
                .available_monitors()
                .find(|m| m.position().x == x && m.position().y == y)
        })
        .or_else(|| event_loop.primary_monitor())?;
    let scale = monitor.scale_factor();
    let (origin, size) = (monitor.position(), monitor.size());
    let width = (f64::from(window_size[0]) * scale).round() as i32;
    let height = (f64::from(window_size[1]) * scale).round() as i32;
    let x = origin.x + ((size.width as i32 - width) / 2).max(0);
    let y = origin.y + ((size.height as i32 - height) / 2).max(0);
    Some(winit::dpi::PhysicalPosition::new(x, y))
}

/// 96% of the window's display refresh period (16 ms at 60 Hz, 8 ms at
/// 120 Hz), or 16 ms when the display does not report a rate. Redrawing back
/// to back instead starves CoreAnimation of its drawables on the main thread.
fn frame_period(window: &Window) -> Duration {
    let millihertz = window
        .current_monitor()
        .and_then(|monitor| monitor.refresh_rate_millihertz())
        .filter(|&rate| (20_000..=500_000).contains(&rate));
    millihertz.map_or(Duration::from_millis(16), |rate| {
        Duration::from_micros(960_000_000 / u64::from(rate))
    })
}

/// The display's exact refresh period (16.67 ms when it reports none).
fn refresh_period(window: &Window) -> Duration {
    window
        .current_monitor()
        .and_then(|monitor| monitor.refresh_rate_millihertz())
        .filter(|&rate| (20_000..=500_000).contains(&rate))
        .map_or(Duration::from_micros(16_667), |rate| {
            Duration::from_nanos(1_000_000_000_000 / u64::from(rate))
        })
}

fn main() -> Result<(), Box<dyn Error>> {
    startup::mark("start");
    lyrics::prewarm();
    // Parse every cosmetic and emote off the main thread at launch, so the
    // first emote or locker open does not stall a frame on 1 MB of JSON.
    let _ = std::thread::Builder::new()
        .name("bob-cosmetics".into())
        .spawn(|| {
            cosmetics::models();
            startup::mark("cosmetics");
        });
    if !cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        return Err("This client targets macOS Apple Silicon".into());
    }
    let mut options = options::Options::parse(std::env::args().skip(1))?;
    if options.help {
        println!("{}", options::HELP);
        return Ok(());
    }
    if let Some(bundle) = options.stage_app.as_deref() {
        updater::stage_bundle(&std::env::current_exe()?, bundle)?;
        return Ok(());
    }
    if options.install {
        let source = match options.update_source.as_deref() {
            Some(url) => Some(
                updater::Source::parse(&serde_json::json!({ "repository": url }).to_string())
                    .ok_or("--update-source must be a plain https git URL")?,
            ),
            None => None,
        };
        let bundle = updater::install(source.as_ref())?;
        println!("INSTALLED {}", bundle.display());
        return Ok(());
    }
    // Metal Performance HUD: Metal reads `MTL_HUD_ENABLED` when it starts, so
    // the game starts over in place (same process) with it set.
    if !options.bench
        && options.smoke_frames.is_none()
        && std::env::var_os("MTL_HUD_ENABLED").is_none()
        && settings::Settings::load(settings::default_path())
            .toggles
            .metal_hud
    {
        use std::os::unix::process::CommandExt;
        let error = std::process::Command::new(std::env::current_exe()?)
            .args(std::env::args_os().skip(1))
            .env("MTL_HUD_ENABLED", "1")
            .exec();
        eprintln!("METAL_HUD_RESTART_FAILED {error}");
    }
    let _benchmark_activity = options.bench.then(|| {
        let guard = horizon_threads::activity::benchmark_activity();
        eprintln!("BENCH_ACTIVITY_READY scoped=true");
        guard
    });
    let preview = options.smoke_launcher;
    let smoke_connection = options.smoke_connection;
    // The connection screens are reached from the launcher, so their
    // preview starts as it would.
    let launcher_mode = options.launcher() || preview || smoke_connection.is_some();
    let from_launcher = options.started_by_launcher();
    let watchdog = options.watchdog;
    let smoke_page = options.smoke_page;
    if launcher_mode {
        let home = std::env::var_os("HOME").ok_or("No home directory")?;
        let jar = std::path::PathBuf::from(home)
            .join("Library/Application Support/minecraft/versions/1.8.9/1.8.9.jar");
        if !jar.is_file() {
            alert(
                "Bob Client needs your copy of Minecraft 1.8.9. Open the Minecraft Launcher, \
                 play 1.8.9 once so it downloads, then open Bob Client again.",
            );
            return Ok(());
        }
        options.assets = Some(jar);
    }
    let server = match options.authenticate()? {
        options::Startup::Complete => return Ok(()),
        options::Startup::Window(server) => server,
    };
    scheduling::apply("render-input", scheduling::Class::Interactive);
    let smoke_frames = options.smoke_frames;
    let mut app = App {
        renderer: None,
        applied_window_size: None,
        keyboard: Keyboard::default(),
        captured: false,
        focused: false,
        occluded: false,
        raw_mouse: None,
        frame_timer: Box::default(),
        last_frame: None,
        display_checked: Instant::now(),
        auto_captured: false,
        mouse: (0.0, 0.0),
        skip_motion: false,
        cursor: (0.0, 0.0),
        menu_open: false,
        sensitivity: options.sensitivity,
        view_distance: options.view_distance,
        frames: 0,
        frame_stats: Default::default(),
        frame_intervals: Default::default(),
        pacer: pacing::Pacer::new(Duration::from_micros(16_667)),
        auto_in_flight: Box::default(),
        jit: !options.no_jit_pacing,
        input_ages: Default::default(),
        planned: None,
        last_present: None,
        smoke_frames,
        smoke_limited: options.smoke_fps_limit.is_some(),
        started: Instant::now(),
        next_frame: Instant::now(),
        frame_period: Duration::from_millis(16),
        failure: None,
        assets: options.assets,
        capture: options.capture,
        bridge: bridge::Trainer::default(),
        smoke_bridge: options.smoke_bridge,
        music: None,
        lyric_display: lyrics::Display::default(),
        lyric_view: None,
        lyrics_hidden: false,
        fight: (None, 0, 0.0),
        fight_mode: Default::default(),
        smoke_lyrics: options.smoke_lyrics.map(|_| std::time::Instant::now()),
        smoke_emote: options.smoke_emote.clone(),
        smoke_inspect: options.smoke_inspect,
        smoke_seq: std::env::var("BOB_SMOKE_SEQ").ok().and_then(|v| {
            let (count, fps) = v.split_once(':')?;
            Some((0, count.parse().ok()?, fps.parse::<f32>().ok()?.max(1.0)))
        }),
        emote_picker: std::env::var("BOB_SMOKE_EMOTE_PICKER")
            .or_else(|_| std::env::var("BOB_SMOKE_WHEEL").map(|_| String::new()))
            .ok()
            .map(|query| {
                let mut picker = emote_picker::Picker::new();
                picker.show(&query);
                picker
            }),
        wheel_page: std::env::var("BOB_SMOKE_QUICKPLAY")
            .ok()
            .and_then(|v| v.split(',').nth(2)?.parse().ok())
            .unwrap_or(0),
        emote_camera: None,
        victory: None,
        mood_target: None,
        mood: ([0.0; 3], 0.0, None),
        wins: 0,
        victory_now: None,
        stage_beat: None,
        emote_music: None,
        chest_window: false,
        chest_action: false,
        cosmetics_sync: cosmetics_sync::Sync::new(),
        connection: {
            let mut screen =
                connection::Screen::new(server.is_some() || smoke_connection.is_some());
            screen.back = launcher_mode || from_launcher;
            if smoke_connection == Some(true) {
                screen.lost("Connection refused: connect".into());
            }
            screen
        },
        server,
        network: None,
        chat: chat::Chat::default(),
        hud: hud::Hud::default(),
        modifiers: ModifiersState::empty(),
        clipboard: None,
        gui_scale: options.gui_scale,
        wheel: wheel::Wheel::default(),
        smoke_chat: options.smoke_chat,
        tab_held: false,
        smoke_tab: options.smoke_tab,
        smoke_inventory: options.smoke_inventory,
        smoke_menu: options.smoke_menu,
        smoke_menu_tab: options.smoke_menu_tab,
        smoke_menu_focus: options.smoke_menu_focus,
        smoke_burning: options.smoke_burning,
        smoke_mod_settings: options.smoke_mod_settings,
        smoke_video_bottom: options.smoke_video_bottom,
        smoke_hud_editor: options.smoke_hud_editor,
        smoke_armor_hud: options.smoke_armor_hud,
        smoke_settings: options.smoke_settings,
        smoke_sounds: options.smoke_sounds,
        smoke_skin: options.smoke_skin,
        smoke_controls: options.smoke_controls,
        smoke_chat_settings: options.smoke_chat_settings,
        smoke_video_settings: options.smoke_video_settings,
        smoke_stats: options.smoke_stats,
        smoke_packs: options.smoke_packs,
        smoke_pack_reload: options.smoke_pack_reload,
        smoke_pause: options.smoke_pause,
        smoke_pitch: options.smoke_pitch,
        bench: options.bench,
        frame_time: Default::default(),
        bench_gpu: Default::default(),
        bench_cpu: Default::default(),
        bench_wall: Default::default(),
        bench_last: None,
        trace_bench: options.bench_trace.then(trace_bench::TraceBench::new),
        watchdog: watchdog.then(watchdog::Watchdog::new),
        container_pointer: container_input::Pointer::default(),
        particles: particles::Particles::default(),
        particle_tick: 0,
        player_epoch: 0,
        world_epoch: 0,
        view_bobbing: options.view_bobbing,
        view: view::View {
            hide_gui: options.smoke_hide_gui,
            perspective: options.smoke_perspective,
            debug: options.smoke_debug,
            lagometer: options.smoke_lagometer,
            hitboxes: options.smoke_hitboxes,
            chunk_borders: options.smoke_chunk_borders,
        },
        pack_override: options.resource_packs.clone(),
        pack_reload: None,
        audio: audio::Audio::silent(),
        screenshot_dir: options
            .smoke_screenshot
            .clone()
            .or_else(screenshot::directory),
        screenshots: std::sync::mpsc::channel(),
        smoke_screenshot: options.smoke_screenshot.is_some(),
        camera_rays: Default::default(),
        meshes_applied: 0,
        cpu_name: None,
        rebuilds: (Instant::now(), 0, 0),
        fov: options.fov,
        metrics: pvp_metrics::Metrics::default(),
        settings: {
            // Validation runs use the defaults and never touch the file.
            let mut settings = settings::Settings::load(
                smoke_frames
                    .is_none()
                    .then(settings::default_path)
                    .flatten(),
            );
            // Validation runs may turn mods on: BOB_SMOKE_MODS=id=value,...
            if smoke_frames.is_some()
                && let Ok(list) = std::env::var("BOB_SMOKE_MODS")
            {
                for pair in list.split(',') {
                    if let Some((id, value)) = pair.split_once('=')
                        && let Some(i) = mods::OPTIONS.iter().position(|s| s.id == id)
                        && let Ok(value) = value.parse::<u8>()
                    {
                        settings.mods.values[i] = value % mods::OPTIONS[i].choices.len() as u8;
                    }
                }
            }
            if smoke_frames.is_some()
                && let Ok(mode) = std::env::var("BOB_SMOKE_SPRINT_REVIEW")
            {
                settings.toggles.sprint_review = matches!(
                    mode.as_str(),
                    "on" | "complete" | "active" | "unmatched" | "partial"
                );
            }
            if options.smoke_armor_hud {
                for kind in settings::HudKind::ALL {
                    settings.hud_mut(kind).enabled = kind == settings::HudKind::Armor;
                }
            }
            if options.smoke_bob {
                settings.menu_preset = settings::MenuPreset::Bob;
            }
            if options.smoke_hud_looks {
                use settings::HudKind;
                for (kind, text, fill, background, opacity, corners) in [
                    (HudKind::Fps, 2, 1, true, 90, 1),
                    (HudKind::Ping, 3, 0, false, 66, 0),
                    (HudKind::Cps, 4, 3, true, 60, 2),
                ] {
                    let hud = settings.hud_mut(kind);
                    (hud.enabled, hud.scale) = (true, 1.5);
                    (hud.text, hud.fill, hud.background) = (text, fill, background);
                    (hud.opacity, hud.corners) = (opacity, corners);
                }
            }
            if options.smoke_vanilla_menu {
                settings.toggles.vanilla_menu = true;
            }
            if let Some(gamma) = options.smoke_gamma {
                settings.video.gamma = gamma;
            }
            if let Some(limit) = options.smoke_fps_limit {
                settings.toggles.fps_limit = limit;
            }
            if let Some(levels) = options.smoke_mipmaps {
                settings.video.mipmaps = levels;
            }
            if options.fast_graphics {
                settings.video.fancy_graphics = false;
            }
            if let Some(percent) = options.render_scale {
                settings.video.render_scale = percent;
            }
            if let Some(scene) = options.smoke_scene {
                settings.toggles.launcher_scene = scene;
            }
            if let Some(theme) = options.smoke_hud_theme {
                settings.toggles.hud_theme = theme;
            }
            if options.raw_input {
                settings.toggles.raw_input = true;
            }
            if options.own_nametag {
                settings.toggles.own_nametag = true;
            }
            if options.tnt_timer {
                settings.toggles.tnt_timer = true;
            }
            if options.smoke_bridge {
                settings.toggles.bridge_trainer = 3;
            }
            if let Some(style) = options.smoke_lyrics {
                settings.lyrics.style = style;
            }
            if let Some(preset) = options.smoke_lyrics_preset {
                settings.lyrics.extras[0] = preset;
            }
            if let Some(placement) = options.smoke_lyrics_art {
                settings.lyrics.extras[3] = placement;
            }
            if let Some(sky) = options.smoke_lyrics_sky {
                settings.lyrics.extras[13] = sky;
            }
            for (slot, &value) in settings
                .cosmetics
                .values
                .iter_mut()
                .zip(&options.smoke_cosmetics)
            {
                *slot = value;
            }
            if let Some(palette) = options.smoke_lyrics_palette {
                settings.lyrics.extras[2] = palette;
            }
            for &(index, value) in &options.smoke_lyrics_extras {
                settings.lyrics.extras[index] = value;
            }
            if options.low_fire {
                settings.toggles.low_fire = true;
            }
            // Captures: BOB_SMOKE_MODS=id=value,... sets mods by their ids,
            // BOB_SMOKE_HUDS=key,... switches HUD cards on.
            if let Ok(list) = std::env::var("BOB_SMOKE_MODS") {
                for pair in list.split(',') {
                    if let Some((id, value)) = pair.split_once('=')
                        && let Some(i) = mods::OPTIONS.iter().position(|o| o.id == id)
                        && let Ok(value) = value.parse::<u8>()
                    {
                        let n = mods::OPTIONS[i].choices.len() as u8;
                        settings.mods.values[i] = value.min(n - 1);
                    }
                }
            }
            // BOB_SMOKE_WAYPOINT=SERVER@X,Y,Z adds a waypoint there.
            if let Ok(spec) = std::env::var("BOB_SMOKE_WAYPOINT")
                && let Some((server, at)) = spec.split_once('@')
            {
                let at: Vec<i32> = at
                    .split(',')
                    .filter_map(|n| n.trim().parse().ok())
                    .collect();
                if let [x, y, z] = at[..] {
                    waypoints::add(&mut settings.waypoints, server, [x, y, z]);
                }
            }
            if let Ok(list) = std::env::var("BOB_SMOKE_HUDS") {
                for key in list.split(',') {
                    if let Some(&kind) = settings::HudKind::ALL.iter().find(|k| k.key() == key) {
                        settings.hud_mut(kind).enabled = true;
                    }
                }
            }
            if options.max_fps {
                settings.video.max_fps = true;
            }
            if options.keep_chunks {
                settings.toggles.keep_chunks = true;
            }
            if options.pvp_hud {
                settings.hud_mut(settings::HudKind::Fps).enabled = true;
                settings.hud_mut(settings::HudKind::Cps).enabled = true;
            }
            settings
        },
        menu: menu::Menu::default(),
        pause: {
            let mut pause = pause::Pause::default();
            pause.leave_to_launcher = launcher_mode || from_launcher;
            pause
        },
        launcher: launcher_mode.then(|| {
            Box::new(if preview {
                launcher::Launcher::preview(launcher::Page::ALL[smoke_page])
            } else {
                launcher::Launcher::new()
            })
        }),
        updater: (launcher_mode && !preview).then(updater::Updater::start),
        arena: launcher_mode.then(|| Box::new(arena::Arena::new())),
        from_launcher,
        closing: false,
        selector: Default::default(),
        no_entities: Default::default(),
        hud_rects: Vec::new(),
        zoom: 1.0,
        zoom_at: Instant::now(),
        sprint_latched: false,
        sneak_latched: false,
        freelook: None,
        stopwatch: {
            let mut watch = timers::Stopwatch::default();
            if std::env::var_os("BOB_SMOKE_HUDS").is_some() {
                watch.press(Instant::now());
            }
            watch
        },
        cooldowns: {
            let mut cooldowns = timers::Cooldowns::default();
            if std::env::var_os("BOB_SMOKE_HUDS").is_some() {
                cooldowns.hear(
                    "You must wait 9 seconds before throwing another pearl",
                    Instant::now(),
                );
            }
            cooldowns
        },
        // BOB_SMOKE_MARKER=X,Y,Z pings a block from the start (captures).
        markers: std::env::var("BOB_SMOKE_MARKER")
            .ok()
            .and_then(|v| {
                let mut it = v.split(',').map(|n| n.trim().parse::<i32>());
                let at = [it.next()?.ok()?, it.next()?.ok()?, it.next()?.ok()?];
                Some(vec![waypoints::Marker {
                    at,
                    by: "NativeModels".into(),
                    placed: Instant::now() + Duration::from_secs(30),
                }])
            })
            .unwrap_or_default(),
        // BOB_SMOKE_POPUP=<chat line> shows its request popup (captures).
        popup: std::env::var("BOB_SMOKE_POPUP")
            .ok()
            .and_then(|line| hypixel::request(&line))
            .map(|r| (r, Instant::now())),
        gg_said: None,
        // BOB_SMOKE_QUICKPLAY=X,Y[,PAGE] opens Quickplay aimed there
        // (captures).
        quickplay_wheel: std::env::var("BOB_SMOKE_QUICKPLAY").ok().and_then(|v| {
            let mut parts = v.split(',');
            Some([parts.next()?.parse().ok()?, parts.next()?.parse().ok()?])
        }),
        using_swing: None,
        inspect: None,
        thrown: None,
        kill_target: None,
        pending_kill: None,
        kill_streak: (0, None),
        pending_streak: None,
        active_mods: Vec::new(),
        last_hit: None,
        ink: None,
        fullbright: false,
        // Synced on the first frame.
        clear_glass: u8::MAX,
    };
    if launcher_mode || from_launcher {
        // The app's own settings, not command-line defaults.
        app.apply_video();
    }
    if watchdog {
        watchdog::enable_everything(&mut app.settings, &mut app.view);
        eprintln!("WATCHDOG_WINDOWS {}", watchdog::closed());
    }
    EventLoop::new()?.run_app(&mut app)?;
    if let Some(error) = app.failure {
        if launcher_mode || from_launcher {
            alert(&format!("Bob Client stopped: {error}"));
        }
        return Err(error.into());
    }
    Ok(())
}

/// Start the game for `address` and write the launcher's `handoff` line to
/// its stdin. Its log goes to `game.log` beside the settings; nothing it
/// logs carries a token.
fn spawn_game(address: &str, handoff: &str, display: Option<&str>) -> std::io::Result<()> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let log = updater::support_dir().and_then(|dir| {
        std::fs::create_dir_all(&dir).ok()?;
        std::fs::File::create(dir.join("game.log")).ok()
    });
    let mut command = Command::new(updater::program()?);
    if let Some(display) = display {
        command.env("BOB_DISPLAY", display);
    }
    let mut child = command
        .arg("--play")
        .arg(address)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(log.map_or_else(Stdio::null, Stdio::from))
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        writeln!(stdin, "{handoff}")?;
    }
    Ok(())
}

/// Open the launcher again after the game, from the program on disk (so an
/// update installed meanwhile is the one that opens).
fn reopen_launcher(display: Option<&str>) {
    use std::process::{Command, Stdio};
    if let Ok(program) = updater::program() {
        let mut command = Command::new(program);
        if let Some(display) = display {
            command.env("BOB_DISPLAY", display);
        }
        let _ = command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

/// The local player as an entity for the inventory model: its skin,
/// armour and held item, standing at the origin.
/// The local player in the world for third person: the ticked body with
/// this frame's skin, equipment, swing and look.
fn own_body(
    snapshot: &Snapshot,
    pose: PositionLook,
    skin_parts: u8,
) -> Option<(i32, horizon_world_189::entities::Entity)> {
    let mut body = snapshot.own_body.clone()?;
    if let Some((uuid, _)) = &snapshot.own {
        body.uuid = *uuid;
    }
    // The renderer requests our profile separately; keep this per-frame
    // geometry snapshot free of copy-on-write profile allocations.
    body.skin_parts = skin_parts;
    let [helmet, chest, legs, boots] = snapshot.armor.clone();
    body.equipment = [snapshot.hand.item.clone(), boots, legs, chest, helmet];
    body.swing = snapshot.swing;
    body.hurt_time = snapshot.hand.hurt;
    body.health = snapshot.vitals.health;
    body.death_time = snapshot.hand.dead.map_or(0, |ticks| ticks.min(20) as u8);
    if snapshot.vitals.effects & (1 << 14) != 0 {
        body.flags |= 0x20;
    }
    // The head follows the live look, as the camera does.
    body.head_yaw = pose.yaw;
    body.previous_head_yaw = pose.yaw;
    body.pitch = pose.pitch;
    body.previous_pitch = pose.pitch;
    Some((snapshot.entity_id, body))
}

fn own_model(snapshot: &Snapshot, skin_parts: u8) -> Option<horizon_world_189::entities::Entity> {
    let uuid = snapshot.own.as_ref().map_or(0, |(uuid, _)| *uuid);
    let mut tracked = horizon_world_189::entities::Entities::default();
    tracked.apply(horizon_protocol_47::entities::EntityPacket::SpawnPlayer {
        id: 0,
        uuid,
        position: [0; 3],
        yaw: 0,
        pitch: 0,
        held_item: 0,
        metadata: vec![],
    });
    let mut entity = tracked.get(0)?.clone();
    entity.skin_parts = skin_parts;
    // Held item, then boots, leggings, chestplate and helmet.
    let [helmet, chest, legs, boots] = snapshot.armor.clone();
    entity.equipment = [snapshot.hand.item.clone(), boots, legs, chest, helmet];
    Some(entity)
}

/// A native alert, for the app opened from Finder where errors have no
/// terminal. The message is passed as an argument, never as script text.
fn alert(message: &str) {
    let _ = std::process::Command::new("/usr/bin/osascript")
        .args([
            "-e",
            "on run argv",
            "-e",
            "display alert \"Bob Client\" message (item 1 of argv)",
            "-e",
            "end run",
            "--",
            message,
        ])
        .status();
}

/// F3's CPU line: the core count and `machdep.cpu.brand_string`.
fn cpu_name() -> String {
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let brand = std::process::Command::new("/usr/sbin/sysctl")
        .args(["-n", "machdep.cpu.brand_string"])
        .output()
        .ok()
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .filter(|brand| !brand.is_empty())
        .unwrap_or_else(|| "Apple".into());
    format!("{cores}x {brand}")
}

/// Return a native resize request only when needed. Fullscreen preserves the
/// desired settings and invalidates the request cache for the next windowed frame.
fn window_size_request(
    applied: &mut Option<[u32; 2]>,
    video: &settings::Video,
    bench: bool,
    smoke: bool,
) -> Option<[u32; 2]> {
    if bench || smoke {
        return None;
    }
    if video.fullscreen {
        *applied = None;
        None
    } else if *applied != Some(video.window_size) {
        *applied = Some(video.window_size);
        Some(video.window_size)
    } else {
        None
    }
}

/// Resource packs use the existing native pause page and its real reload path.
fn open_menu_packs(click: menu::Click, pause: &mut pause::Pause, settings: &settings::Settings) {
    if click == menu::Click::ResourcePacks {
        pause.open_packs(settings);
    }
}

/// Kill Effects' target: the player nearest the crosshair within seven
/// blocks and 30 degrees, by their feet.
/// NAME.png -> NAME-007.png for frame 7 of a capture sequence.
fn seq_path(base: &std::path::Path, index: u32) -> std::path::PathBuf {
    let stem = base
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("capture");
    base.with_file_name(format!("{stem}-{index:03}.png"))
}

fn kill_target(
    eye: [f64; 3],
    yaw: f32,
    pitch: f32,
    entities: &[(i32, horizon_world_189::entities::Entity)],
) -> Option<[f64; 3]> {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    let look = [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ];
    entities
        .iter()
        .filter(|(_, e)| matches!(e.kind, horizon_world_189::entities::Kind::Player { .. }))
        .filter_map(|(_, e)| {
            let to = [
                e.position[0] - eye[0],
                e.position[1] + 1.0 - eye[1],
                e.position[2] - eye[2],
            ];
            let d = to.iter().map(|v| v * v).sum::<f64>().sqrt();
            if !(0.8..7.0).contains(&d) {
                return None;
            }
            let cos = (to[0] * look[0] + to[1] * look[1] + to[2] * look[2]) / d;
            (cos > 30f64.to_radians().cos()).then_some((cos, e.position))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, at)| at)
}

#[cfg(test)]
mod menu_integration_tests {
    use super::*;

    #[test]
    fn victory_cam_starts_on_a_win_title_and_circles_half_round() {
        assert!(victory_title("\u{a7}6\u{a7}lVICTORY!"));
        assert!(victory_title("victory"));
        assert!(!victory_title("\u{a7}cGAME OVER!"));
        assert!(!victory_title("You were VICTORYless"));
        let (start, pitch) = victory_orbit(30.0, 0.0);
        assert_eq!(start, 90.0);
        assert!(pitch > 10.0);
        let (end, _) = victory_orbit(30.0, VICTORY_SECONDS);
        assert!((end - start - 140.0).abs() < 1e-3);
    }

    #[test]
    fn window_size_requests_change_once_and_restore_after_fullscreen() {
        let mut applied = None;
        let mut video = settings::Video::default();
        assert_eq!(
            window_size_request(&mut applied, &video, false, false),
            Some([960, 600])
        );
        assert_eq!(
            window_size_request(&mut applied, &video, false, false),
            None
        );
        video.gamma = 0.75;
        assert_eq!(
            window_size_request(&mut applied, &video, false, false),
            None
        );
        video.window_size = [1280, 720];
        assert_eq!(
            window_size_request(&mut applied, &video, false, false),
            Some([1280, 720])
        );
        video.fullscreen = true;
        assert_eq!(
            window_size_request(&mut applied, &video, false, false),
            None
        );
        assert_eq!(applied, None);
        video.window_size = [1920, 1080];
        assert_eq!(
            window_size_request(&mut applied, &video, false, false),
            None
        );
        video.fullscreen = false;
        assert_eq!(
            window_size_request(&mut applied, &video, false, false),
            Some([1920, 1080])
        );
        assert_eq!(
            window_size_request(&mut applied, &video, false, false),
            None
        );
    }

    #[test]
    fn benchmarks_and_smoke_captures_never_request_a_resize() {
        let mut video = settings::Video {
            window_size: [1920, 1080],
            ..Default::default()
        };
        for (bench, smoke) in [(true, false), (false, true), (true, true)] {
            let mut applied = Some([960, 600]);
            assert_eq!(
                window_size_request(&mut applied, &video, bench, smoke),
                None
            );
            assert_eq!(applied, Some([960, 600]));
            video.fullscreen = true;
            assert_eq!(
                window_size_request(&mut applied, &video, bench, smoke),
                None
            );
            assert_eq!(applied, Some([960, 600]));
            video.fullscreen = false;
        }
    }

    #[test]
    fn only_the_packs_action_opens_the_native_pack_page() {
        let mut pause = pause::Pause::default();
        let mut settings = settings::Settings::default();
        settings.resource_packs = vec!["selected.zip".into()];
        let original = settings.clone();
        for click in [
            menu::Click::OpenSettings,
            menu::Click::Back,
            menu::Click::Changed,
            menu::Click::Nothing,
            menu::Click::Close,
            menu::Click::EditHud,
        ] {
            open_menu_packs(click, &mut pause, &settings);
            assert!(!pause.active());
        }
        open_menu_packs(menu::Click::ResourcePacks, &mut pause, &settings);
        assert!(pause.active());
        assert_eq!(settings, original);
    }
}
