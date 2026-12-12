//! Reduced device/surface boundary following Horizon's gfx/device.rs ownership
//! pattern. This path needs no modern registry or prepared asset tables.
use crate::{
    network::MeshUpdate,
    scene::{SKY, Scene},
    terrain::Registry,
};
use horizon_protocol_47::play::PositionLook;
use std::{error::Error, path::PathBuf, sync::Arc};
use winit::{dpi::PhysicalSize, window::Window};

pub struct Renderer {
    pub window: Arc<Window>,
    instance: wgpu::Instance,
    surface: Arc<wgpu::Surface<'static>>,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    /// The surface can present Immediate (asked once per surface, not each
    /// frame).
    immediate: bool,
    drawable: bool,
    scene: Option<Scene>,
    pub registry: Option<Arc<Registry>>,
    world_view: bool,
    view_distance: u8,
    pose: PositionLook,
    entity_vertices: Vec<crate::terrain::Vertex>,
    /// Entity culling's per-entity results (`entity_cull`).
    entity_cull: Box<crate::entity_cull::Cache>,
    /// See-through and depth-tested label vertices, reused between frames.
    label_vertices: [Vec<crate::terrain::Vertex>; 5],
    ui: Option<crate::ui::Pass>,
    glass: crate::glass::GlassPass,
    pub layout: crate::ui::Layout,
    gui_scale: u32,
    fov: f32,
    /// Name tags: off while F1 hides the GUI (`Minecraft.isGuiEnabled`).
    pub names: bool,
    /// F5: the local player's model, drawn with the others.
    pub own_body: Option<(i32, horizon_world_189::entities::Entity)>,
    /// Own Nametag: F5's model gets a name tag too.
    pub own_nametag: bool,
    /// TNT Timer: the fuse to count down from over primed TNT, in ticks.
    pub tnt_fuse: Option<u32>,
    /// Lyrics hung in the sky (the Sky and Clouds styles).
    pub lyric: Option<crate::lyrics::WorldLine>,
    /// Nick Hider: your name tag reads `nick::ALIAS`.
    pub hide_name: bool,
    /// F3's `E:`: entities in view this frame.
    pub entities_drawn: usize,
    /// F3+B.
    pub hitboxes: bool,
    /// Chunk Borders (F3+G).
    pub chunk_borders: bool,
    /// Emote Stage under the local player: seconds danced, beat phase and
    /// the player's feet.
    pub stage: Option<(f32, f32, [f64; 3])>,
    /// Waypoints and markers to draw this frame.
    pub beacons: Vec<crate::waypoints::Beacon>,
    /// Levelhead, Tier Tagger and Team View lines, and the Nametags look.
    pub tags: crate::models::Tags,
    /// F2: read this frame back into `shot`.
    pub screenshot: bool,
    pub shot: Option<Result<crate::screenshot::Pixels, String>>,
    offscreen: Option<wgpu::Texture>,
    pub offscreen_frames: u64,
    /// `--bench`: wait for each frame's GPU work and keep its duration.
    pub bench: bool,
    pub gpu_time: std::time::Duration,
    /// `--bench`: submissions not yet waited for, oldest first. The bench
    /// throttles on these as the window's drawables throttle the game.
    in_flight: std::collections::VecDeque<wgpu::SubmissionIndex>,
    /// Max FPS: two frames in flight when uncapped.
    max_fps: bool,
    /// Time this frame spent waiting for the display to hand back a
    /// drawable: pacing, not work.
    pub acquire_wait: std::time::Duration,
    /// When the last acquire returned: a vsync, if it blocked.
    pub acquired_at: std::time::Instant,
    /// When the last drawable was handed to the display, before housekeeping.
    pub presented_at: std::time::Instant,
    skin_loader: crate::skins::Loader,
    skins: crate::skins::Bindings,
    skin_images: std::collections::HashMap<u128, crate::skins::Loaded, horizon_world_189::Keys>,
    /// Render scale (percent): the world draws at this share of the drawable's
    /// size (`world_config`) and is stretched over it; the interface stays sharp.
    render_scale: u8,
    mipmaps: u8,
    world_config: wgpu::SurfaceConfiguration,
    upscale: crate::upscale::Upscale,
    motion_blur: crate::motion_blur::MotionBlur,
    /// Motion Blur's strength, 0 off (`motion_blur::STRENGTHS`).
    pub motion_blur_level: u8,
    /// Full-resolution depth for the inventory's player model when the world's
    /// depth is scaled.
    interface_depth: Option<wgpu::Texture>,
    /// Uncapped and frame-limited presentation (`mailbox`): frames go to
    /// the offscreen target and a presenter thread shows the newest at each
    /// refresh. Wanted whenever frames aren't vsync-paced, where drawables
    /// accept copies.
    mailbox: Option<crate::mailbox::Mailbox>,
    mailbox_wanted: bool,
    copy_present: bool,
    /// The display's refresh period, for the presenter.
    pub display_period: std::time::Duration,
    /// The locker stage's window in interface pixels: its player is cut
    /// to it.
    model_clip: Option<[f32; 4]>,
}

impl Renderer {
    pub async fn new(
        window: Arc<Window>,
        assets: Option<PathBuf>,
        packs: Vec<PathBuf>,
        world_view: bool,
        view_distance: u8,
        gui_scale: u32,
        fov: f32,
    ) -> Result<Self, Box<dyn Error>> {
        crate::head_items::clear();
        crate::framed_art::clear();
        // The registry is CPU-only and can be assembled while Metal starts.
        let registry = assets
            .map(|jar| {
                std::thread::Builder::new()
                    .name("Legacy assets".into())
                    .spawn(move || {
                        let result = Registry::open_with_packs(&jar, &packs)
                            .map(Arc::new)
                            .map_err(|error| error.to_string());
                        if result.is_ok() {
                            crate::startup::mark("decoded_assets");
                        }
                        result
                    })
            })
            .transpose()?;
        let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
        // Enforce Metal explicitly. Environment backend overrides cannot select
        // an alternative API for this executable.
        descriptor.backends = wgpu::Backends::METAL;
        let instance = wgpu::Instance::new(descriptor);
        let surface = instance.create_surface(window.clone())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                power_preference: wgpu::PowerPreference::LowPower,
                force_fallback_adapter: false,
                ..Default::default()
            })
            .await?;
        let info = adapter.get_info();
        if info.backend != wgpu::Backend::Metal {
            return Err("Metal adapter required".into());
        }
        eprintln!(
            "gpu={} backend={:?} protocol={}",
            info.name,
            info.backend,
            horizon_protocol_47::VERSION
        );
        let terrain_features = crate::terrain_bindings::requested_features(&adapter);
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("Horizon 1.8.9 Metal"),
                required_features: terrain_features,
                // The legacy terrain atlas is one array layer per sprite
                // (361 in 1.8.9); Metal devices allow 2048.
                required_limits: wgpu::Limits {
                    max_texture_array_layers: adapter.limits().max_texture_array_layers,
                    max_binding_array_elements_per_shader_stage: if terrain_features.is_empty() {
                        0
                    } else {
                        crate::terrain_bindings::MAX_PAGES
                    },
                    ..Default::default()
                },
                ..Default::default()
            })
            .await?;
        crate::startup::mark("gpu_device");
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("Surface has no supported configuration")?;
        let capabilities = surface.get_capabilities(&adapter);
        if capabilities.usages.contains(wgpu::TextureUsages::COPY_SRC) {
            config.usage |= wgpu::TextureUsages::COPY_SRC;
        }
        let copy_present = capabilities.usages.contains(wgpu::TextureUsages::COPY_DST);
        if copy_present {
            config.usage |= wgpu::TextureUsages::COPY_DST;
        }
        let immediate = capabilities
            .present_modes
            .contains(&wgpu::PresentMode::Immediate);
        config.present_mode = wgpu::PresentMode::Fifo;
        config.desired_maximum_frame_latency = frame_latency(config.present_mode, false);
        Self::add_interface_view(&mut config);
        let registry = registry
            .map(|worker| {
                worker
                    .join()
                    .map_err(|_| "Legacy asset worker stopped".to_owned())?
            })
            .transpose()?;
        let world_config = config.clone();
        let scene = registry
            .as_ref()
            .map(|registry| {
                Scene::from_registry(
                    &device,
                    &queue,
                    &world_config,
                    registry,
                    !world_view,
                    view_distance,
                )
            })
            .transpose()?;
        let ui = Self::interface(
            &device,
            &queue,
            &config,
            registry.as_deref(),
            scene.as_ref(),
        );
        crate::startup::mark("textures");
        let glass = crate::glass::GlassPass::new(&device, config.format);
        let upscale = crate::upscale::Upscale::new(&device, config.format);
        let motion_blur = crate::motion_blur::MotionBlur::new(&device, config.format);
        let surface = Arc::new(surface);
        let mut renderer = Self {
            window,
            instance,
            surface,
            adapter,
            device,
            queue,
            config,
            immediate,
            drawable: false,
            scene,
            registry,
            world_view,
            view_distance,
            pose: PositionLook::default(),
            entity_vertices: Vec::new(),
            entity_cull: Box::default(),
            label_vertices: Default::default(),
            ui,
            glass,
            layout: crate::ui::Layout::new((size.width, size.height), 1.0, gui_scale),
            gui_scale,
            fov,
            offscreen: None,
            offscreen_frames: 0,
            names: true,
            own_nametag: false,
            tnt_fuse: None,
            lyric: None,
            hide_name: false,
            own_body: None,
            entities_drawn: 0,
            hitboxes: false,
            chunk_borders: false,
            stage: None,
            beacons: Vec::new(),
            tags: crate::models::Tags::default(),
            screenshot: false,
            shot: None,
            bench: false,
            gpu_time: std::time::Duration::ZERO,
            in_flight: std::collections::VecDeque::new(),
            max_fps: false,
            acquire_wait: std::time::Duration::ZERO,
            acquired_at: std::time::Instant::now(),
            presented_at: std::time::Instant::now(),
            skin_loader: crate::skins::Loader::new()?,
            skins: Default::default(),
            skin_images: Default::default(),
            render_scale: crate::upscale::MAX_PERCENT,
            mipmaps: 4,
            world_config,
            upscale,
            motion_blur,
            motion_blur_level: 0,
            interface_depth: None,
            mailbox: None,
            mailbox_wanted: false,
            copy_present,
            display_period: std::time::Duration::from_micros(16_667),
            model_clip: None,
        };
        renderer.resize(size);
        Ok(renderer)
    }

    /// `GuiInventory.drawEntityOnScreen`: `entity` (the local player)
    /// at interface point `at`, thirty interface pixels to a block, turned
    /// toward the mouse; `None` hides it.
    pub fn set_inventory_model(
        &mut self,
        entity: Option<&horizon_world_189::entities::Entity>,
        at: (f32, f32),
        mouse: (f32, f32),
    ) -> Result<(), Box<dyn Error>> {
        self.model_clip = None;
        let Some(scene) = &mut self.scene else {
            return Ok(());
        };
        let mut vertices = Vec::new();
        let mut clip = glam::Mat4::IDENTITY;
        if let Some(entity) = entity {
            let (look_x, look_y) = (at.0 - mouse.0, at.1 - 50.0 - mouse.1);
            let mut posed = entity.clone();
            let turn = (look_x / 40.0).atan();
            posed.body_yaw = turn * 20.0;
            posed.previous_body_yaw = posed.body_yaw;
            posed.yaw = turn * 40.0;
            posed.head_yaw = posed.yaw;
            posed.previous_head_yaw = posed.yaw;
            posed.pitch = -(look_y / 40.0).atan() * 20.0;
            posed.previous_pitch = posed.pitch;
            let mut glint = Vec::new();
            crate::models::entities(
                &mut vertices,
                &[(0, posed)],
                1.0,
                [0; 3],
                self.registry.as_deref(),
                Some(&self.skins),
                PositionLook::default(),
                &mut glint,
                crate::models::millis(),
                None,
                &|_| true,
            );
            clip = crate::models::inventory_model_matrix(
                at,
                look_y,
                (self.layout.width, self.layout.height),
            );
        }
        scene.set_inventory_model(&self.device, &self.queue, &vertices, clip)
    }

    /// The cosmetics locker's stage: `entity` standing at interface point
    /// `feet`, `block` interface pixels to a block, turned `spin` degrees
    /// from facing the viewer. It draws where the inventory's model does.
    pub fn set_stage_model(
        &mut self,
        entity: &horizon_world_189::entities::Entity,
        stage: crate::locker::Stage,
        preview: Option<(&'static crate::cosmetics::Model, f32)>,
    ) -> Result<(), Box<dyn Error>> {
        let crate::locker::Stage {
            feet,
            block,
            spin,
            window,
        } = stage;
        self.model_clip = Some(window);
        let Some(scene) = &mut self.scene else {
            return Ok(());
        };
        let mut posed = entity.clone();
        posed.body_yaw = spin;
        posed.previous_body_yaw = spin;
        posed.yaw = spin;
        posed.head_yaw = spin;
        posed.previous_head_yaw = spin;
        posed.pitch = 0.0;
        posed.previous_pitch = 0.0;
        let mut vertices = Vec::new();
        let mut glint = Vec::new();
        crate::cosmetics::with_preview(preview, || {
            crate::models::entities(
                &mut vertices,
                &[(0, posed)],
                1.0,
                [0; 3],
                self.registry.as_deref(),
                Some(&self.skins),
                PositionLook::default(),
                &mut glint,
                crate::models::millis(),
                None,
                &|_| true,
            )
        });
        let clip =
            crate::models::stage_model_matrix(feet, block, (self.layout.width, self.layout.height));
        scene.set_inventory_model(&self.device, &self.queue, &vertices, clip)
    }

    /// `mipmapLevels`, 0 to 4; kept for a scene built later.
    pub fn set_mipmaps(&mut self, levels: u8) {
        self.mipmaps = levels;
        if let Some(scene) = &mut self.scene {
            scene.set_mipmaps(levels);
        }
    }

    pub fn set_view_distance(&mut self, chunks: u8) {
        self.view_distance = chunks;
        if let Some(scene) = &mut self.scene {
            scene.set_view_distance(&self.queue, &self.world_config, chunks);
        }
    }

    /// Vanilla `guiScale`; the interface layout follows at once.
    pub fn set_gui_scale(&mut self, scale: u32) {
        if self.gui_scale != scale {
            self.gui_scale = scale;
            self.resize(self.window.inner_size());
        }
    }

    /// The world camera's vertical FOV (the zoom mod narrows it).
    pub fn set_fov(&mut self, fov: f32) {
        if fov.is_finite() && (fov - self.fov).abs() > 1e-4 {
            self.fov = fov.clamp(1.0, 170.0);
            if let Some(scene) = &mut self.scene {
                scene.set_camera(&self.queue, &self.world_config, self.pose, self.fov);
            }
        }
    }

    /// The world's target: the drawable's configuration at the render scale.
    fn sync_world(&mut self) {
        let (width, height) =
            crate::upscale::world_size((self.config.width, self.config.height), self.render_scale);
        self.world_config.clone_from(&self.config);
        self.world_config.width = width;
        self.world_config.height = height;
    }

    /// Render scale in percent (`upscale::percent` steps); returns whether it
    /// changed.
    pub fn set_render_scale(&mut self, percent: u8) -> bool {
        let percent = crate::upscale::percent(f64::from(percent));
        if percent == self.render_scale {
            return false;
        }
        self.render_scale = percent;
        eprintln!("RENDER_SCALE percent={percent}");
        self.resize(self.window.inner_size());
        true
    }

    /// Vsync on (FIFO), or immediate presentation for uncapped frame rates;
    /// `max_fps` lets uncapped frames overlap CPU and GPU.
    pub fn set_vsync(&mut self, vsync: bool, max_fps: bool) -> bool {
        self.max_fps = max_fps;
        // Unpaced frames go through the mailbox, whose presenter waits for
        // vsync on its own thread; Max FPS then only sets how many frames
        // the game keeps in flight, so switching it never reconfigures.
        let mailbox = !vsync && !self.bench && self.copy_present;
        let (mode, latency) = if mailbox {
            (wgpu::PresentMode::Fifo, 1)
        } else {
            let mode = present_mode(vsync, self.immediate);
            (mode, frame_latency(mode, max_fps))
        };
        let switched = mailbox != self.mailbox_wanted;
        self.mailbox_wanted = mailbox;
        if switched
            || self.config.present_mode != mode
            || self.config.desired_maximum_frame_latency != latency
        {
            self.config.present_mode = mode;
            self.config.desired_maximum_frame_latency = latency;
            if !mailbox {
                // Back to drawing into drawables: the presenter lets go.
                self.mailbox = None;
            }
            if self.drawable {
                self.configure_surface();
            }
            eprintln!("present_mode={mode:?} frame_latency={latency} mailbox={mailbox}");
            return true;
        }
        false
    }

    /// Reconfigure the surface, holding the presenter off it meanwhile.
    fn configure_surface(&mut self) {
        if let Some(mailbox) = &self.mailbox {
            mailbox.pause();
        }
        self.surface.configure(&self.device, &self.config);
        if let Some(mailbox) = &self.mailbox {
            mailbox.resume();
        }
    }

    /// Frames the game keeps in flight without drawables to throttle it.
    fn frames_in_flight(&self) -> usize {
        if self.bench {
            self.config.desired_maximum_frame_latency.max(1) as usize
        } else if self.max_fps {
            2
        } else {
            1
        }
    }

    /// Smoke runs: the presenter's intervals, when it ran.
    pub fn report_presents(&self) {
        if let Some(mailbox) = &self.mailbox {
            mailbox.report();
        }
    }

    /// The interface draws in gamma space through a non-sRGB view.
    fn add_interface_view(config: &mut wgpu::SurfaceConfiguration) {
        let plain = config.format.remove_srgb_suffix();
        config.view_formats = if plain == config.format {
            Vec::new()
        } else {
            vec![plain]
        };
    }

    fn interface(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        config: &wgpu::SurfaceConfiguration,
        registry: Option<&Registry>,
        scene: Option<&Scene>,
    ) -> Option<crate::ui::Pass> {
        Some(crate::ui::Pass::new(
            device,
            queue,
            config.format.remove_srgb_suffix(),
            &registry?.gui,
            scene?.entity_texture(),
        ))
    }

    /// Build and upload this frame's interface.
    pub fn draw_ui(
        &mut self,
        tick: f64,
        draw: impl FnOnce(&mut crate::ui::Canvas<'_>, &Registry, &dyn Fn(u128) -> Option<u32>),
    ) -> Result<(), Box<dyn Error>> {
        let (Some(registry), Some(pass), Some(scene)) =
            (self.registry.clone(), self.ui.as_mut(), self.scene.as_ref())
        else {
            return Ok(());
        };
        let mut canvas =
            crate::ui::Canvas::new(&registry.gui, self.layout, tick as u64, &pass.pages);
        let skins = &self.skins;
        let skin = |uuid: u128| skins.get(&uuid).map(|binding| binding.skin);
        draw(&mut canvas, &registry, &skin);
        let (glass, split) = canvas.take_glass();
        let (vertices, inverted, missing) = canvas.finish();
        pass.upload(
            &self.device,
            &self.queue,
            self.layout,
            scene.entity_layers(),
            &inverted,
            &vertices,
            split,
        )?;
        self.glass.upload(
            &self.device,
            &self.queue,
            self.layout.factor,
            (self.config.width, self.config.height),
            [&glass[0], &glass[1]],
        )?;
        pass.load_pages(&self.queue, &registry.gui, &missing);
        pass.upload_glyphs(&self.queue);
        pass.upload_icons(&self.queue);
        pass.upload_art(&self.device, &self.queue);
        Ok(())
    }

    /// Upload one rebuilt column from the mesher thread.
    pub fn apply_mesh(&mut self, update: MeshUpdate) -> Result<(), Box<dyn Error>> {
        let scene = self.scene.as_mut().ok_or("World update requires a scene")?;
        let origin_changed = update.origin != scene.origin();
        scene.apply(&self.device, &self.queue, update)?;
        if origin_changed {
            scene.set_camera(&self.queue, &self.world_config, self.pose, self.fov);
        }
        Ok(())
    }

    /// This frame's rain and snow, after `set_pose`.
    pub fn set_weather(&mut self, vertices: &[crate::weather::WeatherVertex]) {
        if let Some(scene) = &mut self.scene {
            scene.set_weather(&self.device, &self.queue, &self.world_config, vertices);
        }
    }

    /// This frame's sky, after `set_pose`.
    pub fn set_shadows(&mut self, vertices: &[crate::shadows::ShadowVertex]) {
        if let Some(scene) = &mut self.scene {
            scene.set_shadows(&self.device, &self.queue, &self.world_config, vertices);
        }
    }

    pub fn set_clouds(&mut self, frame: Option<crate::clouds::Frame>) {
        if let Some(scene) = &mut self.scene {
            scene.set_clouds(&self.queue, &self.world_config, frame);
        }
    }

    pub fn set_sky(&mut self, state: crate::sky::State) {
        if let Some(scene) = &mut self.scene {
            scene.set_sky(&self.queue, &self.world_config, state);
        }
    }

    pub fn mesh_view(&self) -> Option<crate::mesh_priority::View> {
        let scene = self.scene.as_ref()?;
        crate::mesh_priority::View::new(scene.origin(), scene.planes(&self.world_config))
    }

    /// Per-frame eye position, interpolated between simulation ticks.
    pub fn set_pose(&mut self, pose: PositionLook) {
        self.pose = pose;
        if let Some(scene) = &mut self.scene {
            scene.set_camera(&self.queue, &self.world_config, pose, self.fov);
        }
    }

    /// F3: the drawable's size, the GPU's name, sections drawn and the
    /// render distance.
    pub fn debug_facts(&self) -> ((u32, u32), String, u32, u8) {
        (
            (self.config.width, self.config.height),
            self.adapter.get_info().name,
            self.scene
                .as_ref()
                .map_or(0, |scene| scene.drawn_sections(&self.world_config)),
            self.view_distance,
        )
    }

    /// Rebuild moving-entity geometry at this frame's partial tick.
    pub fn set_entities(
        &mut self,
        entities: &[(i32, horizon_world_189::entities::Entity)],
        partial: f32,
        board: &crate::scoreboard::Scoreboard,
        own_name: &str,
        own: Option<&(u128, Arc<horizon_protocol_47::player_list::Profile>)>,
        angler: Option<&crate::models::Angler>,
        cracks: &[([i32; 3], horizon_world_189::BlockState, u8)],
        extra: &[crate::terrain::Vertex],
        heads: &[crate::models::Head],
        banners: &[crate::models::PatternedBanner],
        outline: Option<([f64; 3], [f64; 3], crate::outline::Style)>,
    ) -> Result<(), Box<dyn Error>> {
        let Some(scene) = &mut self.scene else {
            return Ok(());
        };
        crate::head_items::begin_frame();
        let own_uuid = own.map(|(uuid, _)| *uuid);
        // The loader's active set is exactly the entities' UUIDs and our own:
        // one hash probe per skin instead of a scan of every entity.
        crate::head_items::with_profiles(|profiles| {
            self.skin_loader.retain(
                entities
                    .iter()
                    .map(|(_, e)| e.uuid)
                    .chain(profiles.iter().map(|(uuid, _)| *uuid))
                    .chain(own_uuid)
                    .chain(heads.iter().map(|head| head.uuid))
                    .chain(
                        entities
                            .iter()
                            .flat_map(|(_, e)| e.equipment_heads.iter().flatten().map(|o| o.uuid)),
                    ),
            );
        });
        self.skins
            .retain(|uuid, _| self.skin_loader.is_active(*uuid));
        self.skin_images
            .retain(|uuid, _| self.skins.contains_key(uuid));
        crate::skin3d::retain(|uuid| self.skin_images.contains_key(&uuid));
        for (_, entity) in entities {
            if let Some(profile) = &entity.profile {
                self.skin_loader.request(entity.uuid, profile);
            }
        }
        if let Some((uuid, profile)) = own {
            self.skin_loader.request(*uuid, profile);
        }
        // Heads after players, so players keep their skins when layers run out.
        for head in heads {
            self.skin_loader.request(head.uuid, &head.profile);
        }
        for (_, entity) in entities {
            for owner in entity.equipment_heads.iter().flatten() {
                self.skin_loader.request(owner.uuid, &owner.profile);
            }
        }
        crate::head_items::with_profiles(|profiles| {
            for (uuid, profile) in profiles {
                self.skin_loader.request(*uuid, profile);
            }
        });
        while let Some(result) = self.skin_loader.poll_result() {
            match result {
                Ok(loaded) => {
                    if !self.skin_loader.is_active(loaded.uuid) {
                        continue;
                    }
                    let Some(layer) = self.skins.get(&loaded.uuid).map(|b| b.skin).or_else(|| {
                        (scene.skin_base..scene.skin_base + 256)
                            .step_by(2)
                            .find(|layer| self.skins.values().all(|b| b.skin != *layer))
                    }) else {
                        continue;
                    };
                    if scene.upload_skin(&self.queue, layer, &loaded) {
                        self.skins.insert(
                            loaded.uuid,
                            crate::skins::Binding {
                                skin: layer,
                                cape: loaded.cape.as_ref().map(|_| layer + 1),
                                slim: loaded.slim,
                            },
                        );
                        eprintln!(
                            "SKIN_LOADED cape={} slim={}",
                            loaded.cape.is_some(),
                            loaded.slim
                        );
                        crate::skin3d::store(
                            loaded.uuid,
                            loaded.skin.width,
                            loaded.skin.height,
                            &loaded.skin.rgba,
                            loaded.slim,
                        );
                        self.skin_images.insert(loaded.uuid, loaded);
                        crate::head_items::bindings_changed();
                    }
                }
                Err((_, error)) => {
                    eprintln!("SKIN_LOAD_FAILED {error}");
                }
            }
        }
        crate::head_items::sync(&self.skins);
        crate::framed_art::sync(scene, &self.queue, entities);
        let mut vertices = std::mem::take(&mut self.entity_vertices);
        vertices.clear();
        let [mut crack, mut glint, mut through, mut tested, mut lines] =
            std::mem::take(&mut self.label_vertices);
        crack.clear();
        glint.clear();
        if let Some(registry) = &self.registry {
            let origin = scene.origin();
            for &(at, state, stage) in cracks {
                let Some(layer) = registry.sprite(crate::terrain::DESTROY_STAGES[stage as usize])
                else {
                    continue;
                };
                let centre = glam::Vec3::new(
                    (i64::from(at[0]) - origin[0]) as f32 + 0.5,
                    (i64::from(at[1]) - origin[1]) as f32 + 0.5,
                    (i64::from(at[2]) - origin[2]) as f32 + 0.5,
                );
                let start = crack.len();
                registry.block_model(&mut crack, state, glam::Mat4::from_translation(centre), 1.0);
                for vertex in &mut crack[start..] {
                    vertex.layer = layer;
                    vertex.color = [1.0; 3];
                }
            }
        }
        scene.next_banner_frame();
        let images = self
            .registry
            .as_ref()
            .and_then(|r| r.banner_images.as_ref());
        for banner in banners {
            match scene.banner_layer(&self.queue, &banner.layers, images) {
                Some(layer) => crate::models::patterned_banner(&mut vertices, banner, layer),
                None => crate::models::banner(
                    &mut vertices,
                    banner.at,
                    banner.standing,
                    banner.meta,
                    banner.layers.first().map_or(15, |&(_, colour)| colour),
                    banner.light,
                ),
            }
        }
        // Unicode pages the name tags need, resident before the labels draw.
        let mut pages = Vec::new();
        if self.names {
            for (_, entity) in entities {
                if let Some(name) = &entity.custom_name {
                    crate::models::label_pages(name, &mut pages);
                }
                if let Some(profile) = &entity.profile {
                    crate::models::label_pages(&profile.name, &mut pages);
                    if let Some((_, team)) = board.team_of(&profile.name) {
                        crate::models::label_pages(&team.prefix, &mut pages);
                        crate::models::label_pages(&team.suffix, &mut pages);
                    }
                }
            }
            if let Some((_, below)) = board.slot(2) {
                crate::models::label_pages(&below.display, &mut pages);
            }
            for line in self.tags.above.values() {
                crate::models::label_pages(line, &mut pages);
            }
            for beacon in &self.beacons {
                crate::models::label_pages(&beacon.label, &mut pages);
            }
        }
        let resident: Vec<(u8, u32)> = match &self.registry {
            Some(registry) => pages
                .into_iter()
                .filter_map(|page| {
                    let png = registry.gui.page_png(page);
                    scene
                        .unicode_layer(&self.queue, page, png)
                        .map(|layer| (page, layer))
                })
                .collect(),
            None => Vec::new(),
        };
        let planes = scene.planes(&self.world_config);
        let origin = scene.origin();
        scene.refresh_walk(&planes);
        let walk = scene.walk();
        let in_view = |entity: &horizon_world_189::entities::Entity| {
            crate::scene::entity_reached(walk, entity)
                && crate::scene::entity_in_view(&planes, entity, partial, origin)
        };
        // F5's own model draws with the others; it gets a name tag only
        // with Own Nametag.
        let with_own;
        let drawn = match &self.own_body {
            Some(own) => {
                with_own = entities
                    .iter()
                    .cloned()
                    .chain(std::iter::once(own.clone()))
                    .collect::<Vec<_>>();
                &with_own[..]
            }
            None => entities,
        };
        // Entity culling: models behind walls are skipped; their name tags
        // still draw (through walls, as vanilla's do).
        let now = std::time::Instant::now();
        let eye = scene.eye_world();
        let mut hidden = std::collections::HashSet::new();
        if entity_culling() {
            let scene: &Scene = scene;
            for (id, entity) in drawn {
                if !in_view(entity) || never_culled(entity) {
                    continue;
                }
                let feet: [f64; 3] = std::array::from_fn(|axis| {
                    let previous = entity.previous[axis];
                    previous + (entity.position[axis] - previous) * f64::from(partial)
                });
                let near = (0..3).map(|a| (feet[a] - eye[a]).powi(2)).sum::<f64>() < 4.0;
                if !near
                    && self.entity_cull.hidden(*id, now, eye, feet, |low, high| {
                        scene.sight_blocked(low, high)
                    })
                {
                    hidden.insert(std::ptr::from_ref(entity) as usize);
                }
            }
            if self.entity_cull.len() > 4 * drawn.len() + 64 {
                let alive: std::collections::HashSet<i32> =
                    drawn.iter().map(|(id, _)| *id).collect();
                self.entity_cull.retain(|id| alive.contains(&id));
            }
        }
        let model_in_view = |entity: &horizon_world_189::entities::Entity| {
            in_view(entity) && !hidden.contains(&(std::ptr::from_ref(entity) as usize))
        };
        self.entities_drawn = drawn.iter().filter(|(_, e)| model_in_view(e)).count();
        crate::models::entities(
            &mut vertices,
            drawn,
            partial,
            scene.origin(),
            self.registry.as_deref(),
            Some(&self.skins),
            self.pose,
            &mut glint,
            crate::models::millis(),
            angler,
            &model_in_view,
        );
        vertices.extend_from_slice(extra);
        for head in heads {
            let skin = self
                .skins
                .get(&head.uuid)
                .map_or(crate::models::Texture::Steve as u32, |binding| binding.skin);
            crate::models::player_head(&mut vertices, head, skin);
        }
        through.clear();
        tested.clear();
        lines.clear();
        crate::models::fishing_lines(&mut lines, drawn, partial, scene.origin(), angler);
        if self.names
            && let Some(registry) = &self.registry
        {
            let font = crate::models::LabelFont {
                widths: &registry.glyphs,
                sizes: registry.gui.glyph_sizes(),
                pages: &resident,
            };
            crate::models::nametags(
                &mut through,
                &mut tested,
                if self.own_nametag { drawn } else { entities },
                partial,
                scene.origin(),
                self.pose,
                &font,
                board,
                own_name,
                self.hide_name.then_some(crate::nick::ALIAS),
                self.tnt_fuse,
                &in_view,
                &self.tags,
            );
            for beacon in &self.beacons {
                crate::models::beacon(&mut through, beacon, scene.origin(), self.pose, &font);
            }
            if let Some(line) = &self.lyric {
                crate::models::sky_lyric(&mut tested, line, self.pose, scene.origin(), &font);
            }
            if let Some((_, body)) = &self.own_body {
                crate::models::hologram(
                    &mut tested,
                    body,
                    partial,
                    scene.origin(),
                    self.pose,
                    &font,
                );
            }
        }
        let origin = scene.origin();
        let local = |p: [f64; 3]| {
            glam::Vec3::from_array(std::array::from_fn(|axis| {
                (p[axis] - origin[axis] as f64) as f32
            }))
        };
        let eye = local(self.pose.position);
        // One point's world size a block away, at the vertical FOV.
        let points = self.config.height as f32 / self.window.scale_factor() as f32;
        let pixel = 2.0 * (self.fov.to_radians() * 0.5).tan() / points.max(1.0);
        if self.hitboxes {
            for (_, entity) in drawn.iter().filter(|(_, e)| !e.invisible() && in_view(e)) {
                let Some(size) = entity.dimensions() else {
                    continue;
                };
                let feet: [f64; 3] = std::array::from_fn(|axis| {
                    entity.previous[axis]
                        + (entity.position[axis] - entity.previous[axis]) * f64::from(partial)
                });
                crate::outline::hitbox(
                    &mut tested,
                    local(feet),
                    size,
                    debug_eye_height(entity, size.1),
                    debug_look(entity, partial),
                    eye,
                    pixel,
                );
            }
        }
        if self.chunk_borders {
            crate::outline::chunk_borders(&mut tested, self.pose.position, origin, eye, pixel);
        }
        if let Some((seconds, phase, feet)) = self.stage {
            crate::outline::stage(&mut tested, local(feet), seconds, phase);
        }
        if let Some((min, max, style)) = outline {
            crate::outline::outline(&mut tested, local(min), local(max), eye, pixel, style);
        }
        let result = scene
            .set_entities(&self.device, &self.queue, &vertices)
            .and_then(|()| {
                scene.set_labels(
                    &self.device,
                    &self.queue,
                    [&crack, &glint, &through, &tested, &lines],
                )
            });
        self.entity_vertices = vertices;
        self.label_vertices = [crack, glint, through, tested, lines];
        result
    }

    /// The mesh origin entity positions are drawn relative to.
    pub fn origin(&self) -> Option<[i64; 3]> {
        self.scene.as_ref().map(Scene::origin)
    }

    /// A loaded skin's layer and model.
    pub fn skin_of(&self, uuid: u128) -> Option<(u32, bool)> {
        self.skins
            .get(&uuid)
            .map(|binding| (binding.skin, binding.slim))
    }

    /// `hurtCameraEffect` and view bobbing for the world camera.
    pub fn set_camera_effects(&mut self, effects: glam::Mat4) {
        if let Some(scene) = &mut self.scene {
            scene.set_effects(effects);
        }
    }

    /// Hit Color for entities' hurt overlay.
    pub fn set_hit_colour(&mut self, rgb: [f32; 3]) {
        if let Some(scene) = &mut self.scene {
            scene.set_hit_colour(rgb);
        }
    }

    /// Rebuild the first-person hand.
    /// `fire`: the first-person fire overlay this frame, its tick and Low
    /// Fire's drop, or `None` when not burning.
    pub fn set_hand(
        &mut self,
        frame: Option<&crate::hand::Frame<'_>>,
        fire: Option<(u64, f32)>,
    ) -> Result<(), Box<dyn Error>> {
        let (Some(scene), Some(registry)) = (&mut self.scene, &self.registry) else {
            return Ok(());
        };
        let (mut vertices, mut glint, mut flames) = (Vec::new(), Vec::new(), Vec::new());
        if let Some(frame) = frame {
            crate::hand::draw(&mut vertices, &mut glint, frame, registry);
        }
        if let (Some((tick, drop)), Some(sprite)) = (fire, registry.fire) {
            crate::hand::fire_overlay(&mut flames, sprite, tick, drop);
        }
        scene.set_hand(
            &self.device,
            &self.queue,
            &self.world_config,
            &vertices,
            &glint,
            &flames,
            // RenderItem blends the translucent block layer: stained glass
            // (95), ice (79) and slime (165).
            frame
                .and_then(|f| f.state.item.as_ref())
                .is_some_and(|item| matches!(item.id, 79 | 95 | 165)),
        )
    }

    /// Swap in a registry built over a new pack stack: textures rewrite in
    /// place and the interface atlas rebuilds. Meshes keep the old block
    /// models and colour maps until the next world. False when the new
    /// stack's sprite lists don't line up with the loaded ones.
    pub fn reload_resources(&mut self, registry: Arc<Registry>) -> bool {
        let Some(scene) = &mut self.scene else {
            return false;
        };
        if !scene.reload_textures(
            &self.device,
            &self.queue,
            self.world_config.format,
            &registry,
        ) {
            return false;
        }
        self.ui = Self::interface(
            &self.device,
            &self.queue,
            &self.config,
            Some(&registry),
            self.scene.as_ref(),
        );
        self.registry = Some(registry);
        true
    }

    pub fn clear_world(&mut self) {
        self.entity_vertices.clear();
        for list in &mut self.label_vertices {
            list.clear();
        }
        self.pose = PositionLook::default();
        self.skins.clear();
        crate::head_items::clear();
        crate::framed_art::clear();
        self.skin_images.clear();
        self.skin_loader.reset();
        if let Some(scene) = &mut self.scene {
            scene.clear_world();
            scene.set_camera(&self.queue, &self.world_config, self.pose, self.fov);
        }
    }

    /// World draw calls since the last call.
    pub fn take_draws(&self) -> u32 {
        self.scene.as_ref().map_or(0, Scene::take_draws)
    }

    /// Whether every piece of artwork drawn so far has been uploaded.
    pub fn art_ready(&self) -> bool {
        self.ui.as_ref().is_none_or(crate::ui::Pass::art_ready)
    }

    pub fn world_ready(&self) -> bool {
        self.scene.as_ref().is_some_and(Scene::has_geometry)
    }

    pub fn column_count(&self) -> usize {
        self.scene.as_ref().map_or(0, Scene::column_count)
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        let max = self.device.limits().max_texture_dimension_2d;
        self.offscreen = None;
        self.drawable = (1..=max).contains(&size.width) && (1..=max).contains(&size.height);
        if self.drawable {
            self.config.width = size.width;
            self.config.height = size.height;
            self.layout = crate::ui::Layout::new(
                (size.width, size.height),
                self.window.scale_factor(),
                self.gui_scale,
            );
            self.configure_surface();
            self.sync_world();
            if let Some(scene) = &mut self.scene {
                scene.resize(&self.device, &self.queue, &self.world_config);
            }
            eprintln!(
                "drawable={}x{} backing_scale={}",
                size.width,
                size.height,
                self.window.scale_factor()
            );
        }
    }

    /// Read the presented frame back as tightly packed RGBA.
    fn read_frame(
        &self,
        texture: &wgpu::Texture,
    ) -> Result<crate::screenshot::Pixels, Box<dyn Error>> {
        if !self.config.usage.contains(wgpu::TextureUsages::COPY_SRC) {
            return Err("Surface does not allow frame capture".into());
        }
        let (width, height) = (self.config.width, self.config.height);
        let row = (width * 4).div_ceil(256) * 256;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Frame capture"),
            size: u64::from(row) * u64::from(height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Frame capture"),
            });
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(height),
                },
            },
            texture.size(),
        );
        self.queue.submit([encoder.finish()]);
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        self.device.poll(wgpu::PollType::wait_indefinitely())?;
        let data = slice.get_mapped_range()?;
        let bgra = matches!(
            self.config.format,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for line in data.chunks(row as usize).take(height as usize) {
            for pixel in line[..(width * 4) as usize].as_chunks::<4>().0 {
                let [a, b, c, d] = *pixel;
                rgba.extend_from_slice(&if bgra { [c, b, a, d] } else { [a, b, c, d] });
            }
        }
        drop(data);
        buffer.unmap();
        Ok(crate::screenshot::Pixels {
            width,
            height,
            rgba,
        })
    }

    /// Read the presented frame back and write it as an sRGB PNG.
    fn capture(
        &self,
        texture: &wgpu::Texture,
        path: &std::path::Path,
    ) -> Result<(), Box<dyn Error>> {
        let pixels = self.read_frame(texture)?;
        crate::screenshot::write_png(path, &pixels, false)?;
        eprintln!(
            "FRAME_CAPTURED path={} size={}x{}",
            path.display(),
            pixels.width,
            pixels.height
        );
        Ok(())
    }

    pub fn render(
        &mut self,
        capture: Option<&std::path::Path>,
        smoke: bool,
    ) -> Result<bool, Box<dyn Error>> {
        if !self.drawable {
            return Ok(false);
        }
        // `--bench` renders offscreen so the compositor's pacing never
        // enters the GPU timing.
        if self.mailbox_wanted && self.mailbox.is_none() && self.drawable {
            self.mailbox = Some(crate::mailbox::Mailbox::start(
                self.surface.clone(),
                self.device.clone(),
                self.queue.clone(),
                self.display_period,
            ));
        }
        if let Some(mailbox) = &self.mailbox {
            mailbox.set_period(self.display_period);
            if mailbox.take_stale() {
                self.resize(self.window.inner_size());
                return Ok(false);
            }
        }
        let mailbox = self.mailbox.is_some();
        let waited = std::time::Instant::now();
        let acquired = if self.bench || mailbox {
            wgpu::CurrentSurfaceTexture::Occluded
        } else {
            self.surface.get_current_texture()
        };
        self.acquire_wait = waited.elapsed();
        self.acquired_at = std::time::Instant::now();
        let (frame, reconfigure) = match acquired {
            wgpu::CurrentSurfaceTexture::Success(frame) => (Some(frame), false),
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => (Some(frame), true),
            wgpu::CurrentSurfaceTexture::Occluded if smoke || mailbox => (None, false),
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(false);
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.resize(self.window.inner_size());
                return Ok(false);
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                let previous_format = self.config.format;
                // The frame limit's present mode carries over: a lost surface
                // must not silently fall back to vsync.
                let vsync = self.config.present_mode != wgpu::PresentMode::Immediate;
                self.mailbox = None;
                self.surface = Arc::new(self.instance.create_surface(self.window.clone())?);
                self.config = self
                    .surface
                    .get_default_config(&self.adapter, self.config.width, self.config.height)
                    .ok_or("Recreated surface has no supported configuration")?;
                let capabilities = self.surface.get_capabilities(&self.adapter);
                if capabilities.usages.contains(wgpu::TextureUsages::COPY_SRC) {
                    self.config.usage |= wgpu::TextureUsages::COPY_SRC;
                }
                self.copy_present = capabilities.usages.contains(wgpu::TextureUsages::COPY_DST);
                if self.copy_present {
                    self.config.usage |= wgpu::TextureUsages::COPY_DST;
                }
                self.immediate = capabilities
                    .present_modes
                    .contains(&wgpu::PresentMode::Immediate);
                self.config.present_mode = present_mode(vsync, self.immediate);
                self.config.desired_maximum_frame_latency =
                    frame_latency(self.config.present_mode, self.max_fps);
                Self::add_interface_view(&mut self.config);
                if self.config.format != previous_format
                    && let Some(registry) = self.registry.clone()
                {
                    // Pipelines depend on the surface format; column buffers
                    // and the camera carry over to the rebuilt scene.
                    self.sync_world();
                    self.upscale = crate::upscale::Upscale::new(&self.device, self.config.format);
                    self.motion_blur =
                        crate::motion_blur::MotionBlur::new(&self.device, self.config.format);
                    let mut scene = Scene::from_registry(
                        &self.device,
                        &self.queue,
                        &self.world_config,
                        &registry,
                        !self.world_view,
                        self.view_distance,
                    )?;
                    if let Some(old) = self.scene.take() {
                        scene.adopt(old);
                    }
                    scene.set_camera(&self.queue, &self.world_config, self.pose, self.fov);
                    scene.set_mipmaps(self.mipmaps);
                    for (uuid, image) in &self.skin_images {
                        if let Some(binding) = self.skins.get(uuid) {
                            scene.upload_skin(&self.queue, binding.skin, image);
                        }
                    }
                    crate::framed_art::clear();
                    self.scene = Some(scene);
                    self.ui = Self::interface(
                        &self.device,
                        &self.queue,
                        &self.config,
                        self.registry.as_deref(),
                        self.scene.as_ref(),
                    );
                    self.glass = crate::glass::GlassPass::new(&self.device, self.config.format);
                }
                self.resize(self.window.inner_size());
                return Ok(false);
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err("Surface validation failed".into());
            }
        };
        let texture = if let Some(frame) = &frame {
            &frame.texture
        } else {
            if !mailbox {
                if self.offscreen_frames == 0 {
                    eprintln!("SMOKE_OFFSCREEN_ACTIVE surface_occluded={}", !self.bench);
                }
                self.offscreen_frames += 1;
            }
            self.offscreen.get_or_insert_with(|| {
                self.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("Occluded smoke target"),
                    size: wgpu::Extent3d {
                        width: self.config.width,
                        height: self.config.height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: self.config.format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                    view_formats: &self.config.view_formats,
                })
            });
            self.offscreen
                .as_ref()
                .expect("smoke target was initialized")
        };
        if let Some(scene) = &mut self.scene {
            scene.prepare(&self.device, &self.queue, &self.world_config);
            // Texture animations step with 20 Hz client ticks.
            scene.animate(&self.queue, crate::models::millis() / 50);
        }
        // Below 100% the world (and its labels and the hand) draws into the
        // scaled target, which is then stretched over the drawable.
        // Motion Blur samples the world, so it always takes the target.
        let blur = self.motion_blur_level > 0 && self.scene.is_some();
        let scaled = blur
            || (self.world_config.width, self.world_config.height)
                != (self.config.width, self.config.height);
        let world_texture = self
            .upscale
            .target(
                &self.device,
                &self.config,
                scaled.then_some((self.world_config.width, self.world_config.height)),
            )
            .map(|target| target.texture.clone());
        let world_texture = world_texture.as_ref().unwrap_or(texture);
        let view = world_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let native = self
            .scene
            .as_mut()
            .map(|scene| scene.encode_native(&self.device, &self.queue, &self.world_config, &view))
            .transpose()?
            .flatten();
        let mut encoder = if let Some(native) = native {
            native.render(|pass| {
                if let Some(scene) = &self.scene {
                    scene.draw(pass);
                }
            })
        } else {
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Native frame"),
                });
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Native surface clear"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: {
                                let [r, g, b] = self.scene.as_ref().map_or(
                                    [SKY[0] as f32, SKY[1] as f32, SKY[2] as f32],
                                    Scene::fog_colour,
                                );
                                wgpu::LoadOp::Clear(wgpu::Color {
                                    r: f64::from(r),
                                    g: f64::from(g),
                                    b: f64::from(b),
                                    a: 1.0,
                                })
                            },
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: self.scene.as_ref().map(|scene| {
                        wgpu::RenderPassDepthStencilAttachment {
                            view: &scene.depth,
                            depth_ops: Some(wgpu::Operations {
                                // Reversed-Z: far is zero.
                                load: { wgpu::LoadOp::Clear(0.0) },
                                store: wgpu::StoreOp::Store,
                            }),
                            stencil_ops: None,
                        }
                    }),
                    ..Default::default()
                });
                if let Some(scene) = &self.scene {
                    scene.draw(&mut pass);
                }
            }
            encoder
        };
        let plain = world_texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.config.format.remove_srgb_suffix()),
            ..Default::default()
        });
        if let Some(scene) = self.scene.as_ref().filter(|scene| scene.has_labels()) {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Name labels"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &plain,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &scene.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        // Nothing reads the world's depth after the labels (the
                        // hand and inventory passes clear it): skip writing a
                        // full-resolution depth buffer back to memory.
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            scene.draw_labels(&mut pass);
        }
        // Each pass loads and stores the whole frame: skip empty ones.
        if let Some(scene) = self.scene.as_ref().filter(|s| s.has_hand()) {
            // renderHand: depth cleared so the hand never enters walls.
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("First-person hand"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &scene.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            scene.draw_hand(&mut pass);
        }
        if blur {
            self.motion_blur.apply(
                &self.device,
                &mut encoder,
                world_texture,
                (self.world_config.width, self.world_config.height),
                self.motion_blur_level,
            );
        } else {
            self.motion_blur.reset();
        }
        // The interface and glass draw on the drawable itself, at full size.
        let (view, plain) = if scaled {
            let full = texture.create_view(&wgpu::TextureViewDescriptor::default());
            self.upscale.draw(&mut encoder, &full);
            let full_plain = texture.create_view(&wgpu::TextureViewDescriptor {
                format: Some(self.config.format.remove_srgb_suffix()),
                ..Default::default()
            });
            (full, full_plain)
        } else {
            (view, plain)
        };
        if scaled
            && self.scene.as_ref().is_some_and(Scene::has_inventory_model)
            && self.interface_depth.as_ref().is_none_or(|depth| {
                (depth.width(), depth.height()) != (self.config.width, self.config.height)
            })
        {
            self.interface_depth = Some(self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Interface model depth"),
                size: wgpu::Extent3d {
                    width: self.config.width,
                    height: self.config.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            }));
        }
        let interface_depth = self
            .interface_depth
            .as_ref()
            .filter(|_| scaled)
            .map(|depth| depth.create_view(&wgpu::TextureViewDescriptor::default()));
        // Glass under the interface, the interface, then glass under the
        // overlay (which frosts the interface too) and the overlay.
        let copyable = texture.usage().contains(wgpu::TextureUsages::COPY_SRC);
        for part in 0..2 {
            if part == 1
                && let Some(scene) = self.scene.as_ref().filter(|s| s.has_inventory_model())
            {
                // Between the inventory's background and its items.
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Inventory player model"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: interface_depth.as_ref().unwrap_or(&scene.depth),
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(0.0),
                            store: wgpu::StoreOp::Discard,
                        }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                });
                if let Some([x0, y0, x1, y1]) = self.model_clip {
                    let f = self.layout.factor as f32;
                    let (w, h) = (self.config.width, self.config.height);
                    let x = ((x0 * f).max(0.0) as u32).min(w);
                    let y = ((y0 * f).max(0.0) as u32).min(h);
                    let right = ((x1 * f).max(0.0) as u32).min(w);
                    let bottom = ((y1 * f).max(0.0) as u32).min(h);
                    pass.set_scissor_rect(x, y, right.saturating_sub(x), bottom.saturating_sub(y));
                }
                scene.draw_inventory_model(&mut pass);
            }
            self.glass
                .encode(&mut encoder, part, texture, copyable, &view);
            if let Some(ui) = self.ui.as_ref().filter(|ui| ui.has_part(part)) {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Legacy interface"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &plain,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    ..Default::default()
                });
                ui.draw_part(&mut pass, part);
            }
        }
        let upload = self.scene.as_mut().and_then(Scene::take_upload);
        let submitted = self
            .queue
            .submit(upload.into_iter().chain(std::iter::once(encoder.finish())));
        if let Some(scene) = &mut self.scene {
            scene.recall();
        }
        if self.bench || mailbox {
            // The layer has latency + 1 drawables: one on screen and the rest
            // being drawn. Offscreen, wait the same way, for the frame
            // `latency` submissions back, so the bench paces as the window
            // does. The wait is the time the GPU held the CPU back. The
            // mailbox's frames wait for their own predecessors the same way.
            self.in_flight.push_back(submitted);
            let waited = std::time::Instant::now();
            let latency = self.frames_in_flight();
            while self.in_flight.len() >= latency {
                let oldest = self.in_flight.pop_front().expect("queue is nonempty");
                self.device.poll(wgpu::PollType::Wait {
                    submission_index: Some(oldest),
                    timeout: None,
                })?;
            }
            self.gpu_time = waited.elapsed();
        }
        // Read-backs copy the drawable, so they come before presenting it.
        if let Some(path) = capture {
            self.capture(texture, path)?;
        }
        if std::mem::take(&mut self.screenshot) {
            self.shot = Some(self.read_frame(texture).map_err(|e| e.to_string()));
        }
        // Present straight after submitting: housekeeping that the frame
        // doesn't need waits until it is on its way.
        if let Some(frame) = frame {
            self.window.pre_present_notify();
            self.queue.present(frame);
            self.presented_at = std::time::Instant::now();
        } else if let Some(mailbox) = &self.mailbox {
            mailbox.publish(texture);
            self.presented_at = std::time::Instant::now();
        }
        if !self.bench {
            // Completes the staging belt's chunk returns without waiting.
            let _ = self.device.poll(wgpu::PollType::Poll);
        }
        if reconfigure {
            self.resize(self.window.inner_size());
        }
        Ok(true)
    }
}

/// Frames the GPU may be drawing while the display shows another: the layer
/// keeps this many + 1 drawables.
///
/// Uncapped (Immediate) with Max FPS: two. With one, the CPU sits idle
/// through each frame's submit latency and GPU time, and the GPU through the
/// next frame's CPU time; with two the CPU prepares the next frame while the
/// GPU draws this one, so a frame costs the slower of the two instead of
/// their sum. Off by default: the overlap raises per-frame CPU time (both
/// share the chip's power), which the bench's CPU p99 gate counts.
///
/// Otherwise one, Metal's minimum. Under vsync and frame limits (Fifo) the
/// just-in-time pacer starts each frame shortly before the refresh it is
/// shown at and relies on the second drawable being free; a third would let
/// frames queue a whole refresh behind the display.
fn frame_latency(mode: wgpu::PresentMode, max_fps: bool) -> u32 {
    if mode == wgpu::PresentMode::Immediate && max_fps {
        2
    } else {
        1
    }
}

/// Vsync presents Fifo. Otherwise Immediate where the surface offers it
/// (Metal turns display sync off); Fifo, which every surface supports,
/// where it doesn't. Metal has no Mailbox.
fn present_mode(vsync: bool, immediate: bool) -> wgpu::PresentMode {
    if vsync || !immediate {
        wgpu::PresentMode::Fifo
    } else {
        wgpu::PresentMode::Immediate
    }
}

#[cfg(test)]
mod present_tests {
    use super::present_mode;
    use wgpu::PresentMode;

    #[test]
    fn vsync_is_fifo_and_unsynced_frames_present_immediately_where_supported() {
        assert_eq!(present_mode(true, true), PresentMode::Fifo);
        assert_eq!(present_mode(true, false), PresentMode::Fifo);
        assert_eq!(present_mode(false, true), PresentMode::Immediate);
        assert_eq!(present_mode(false, false), PresentMode::Fifo);
        // Uncapped frames overlap CPU and GPU; paced frames never queue.
        assert_eq!(super::frame_latency(PresentMode::Immediate, true), 2);
        assert_eq!(super::frame_latency(PresentMode::Immediate, false), 1);
        assert_eq!(super::frame_latency(PresentMode::Fifo, true), 1);
        // A recreated surface keeps the mode it had: Immediate stays
        // Immediate, and vsync stays Fifo.
        let carried = |mode: PresentMode| present_mode(mode != PresentMode::Immediate, true);
        assert_eq!(carried(PresentMode::Immediate), PresentMode::Immediate);
        assert_eq!(carried(PresentMode::Fifo), PresentMode::Fifo);
    }
}

/// `getEyeHeight` for F3+B's red box, from each class's override in the
/// jar (`Entity`'s default is 0.85 of the height). `None` for entities that
/// aren't living.
fn debug_eye_height(entity: &horizon_world_189::entities::Entity, height: f32) -> Option<f32> {
    use horizon_world_189::entities::Kind;
    // EntityZombie and EntityVillager subtract 0.81 in double precision.
    let child = |eyes: f32| {
        if entity.child {
            (f64::from(eyes) - 0.81) as f32
        } else {
            eyes
        }
    };
    Some(match entity.kind {
        Kind::Player { .. } => {
            if entity.sneaking() {
                1.62 - 0.08
            } else {
                1.62
            }
        }
        // Skeletons; wither skeletons fall back to the default.
        Kind::Mob(51) if entity.variant != 1 => 1.74,
        Kind::Mob(52) => 0.65,
        Kind::Mob(53) => 10.440001,
        Kind::Mob(54 | 57) => child(1.74),
        Kind::Mob(55 | 62) => 0.625 * height,
        Kind::Mob(56) => 2.6,
        Kind::Mob(58) => 2.55,
        Kind::Mob(59) => 0.45,
        Kind::Mob(60 | 67) => 0.1,
        Kind::Mob(65) => height / 2.0,
        Kind::Mob(66) => 1.62,
        Kind::Mob(68 | 94) => height * 0.5,
        Kind::Mob(91) => 0.95 * height,
        Kind::Mob(92 | 93 | 96 | 100) => height,
        Kind::Mob(95) => height * 0.8,
        Kind::Mob(97) => 1.7,
        Kind::Mob(120) => child(1.62),
        Kind::Mob(_) => height * 0.85,
        // EntityArmorStand: half the height when small.
        Kind::Object(78) if entity.stand_flags & 0x01 != 0 => height * 0.5,
        Kind::Object(78) => height * 0.9,
        _ => return None,
    })
}

/// `Entity.getLook(partial)`: living entities look along their head yaw.
fn debug_look(entity: &horizon_world_189::entities::Entity, partial: f32) -> glam::Vec3 {
    use horizon_world_189::entities::Kind;
    let (yaw, pitch) = if matches!(entity.kind, Kind::Player { .. } | Kind::Mob(_)) {
        let lerp = |a: f32, b: f32| a + (b - a) * partial;
        (
            lerp(entity.previous_head_yaw, entity.head_yaw),
            lerp(entity.previous_pitch, entity.pitch),
        )
    } else {
        (entity.yaw, entity.pitch)
    };
    glam::Vec3::from_array(horizon_physics_189::raycast::look(yaw, pitch).map(|v| v as f32))
}

#[cfg(test)]
mod eye_tests {
    use super::debug_eye_height;
    use horizon_protocol_47::{entities::EntityPacket, nbt::Meta};
    use horizon_world_189::entities::Entities;

    #[test]
    fn hitbox_eye_heights_follow_each_get_eye_height() {
        let mut entities = Entities::default();
        let mob = |entities: &mut Entities, id, kind, metadata| {
            entities.apply(EntityPacket::SpawnMob {
                id,
                kind,
                position: [0; 3],
                yaw: 0,
                pitch: 0,
                head_yaw: 0,
                metadata,
            });
            let entity = entities.get(id).unwrap().clone();
            let height = entity.dimensions().map_or(0.0, |d| d.1);
            debug_eye_height(&entity, height)
        };
        assert_eq!(mob(&mut entities, 1, 54, vec![]), Some(1.74));
        assert_eq!(
            mob(&mut entities, 2, 54, vec![(12, Meta::Byte(1))]),
            Some(0.93)
        );
        assert_eq!(mob(&mut entities, 3, 58, vec![]), Some(2.55));
        assert_eq!(mob(&mut entities, 4, 52, vec![]), Some(0.65));
        assert_eq!(
            mob(&mut entities, 5, 51, vec![(13, Meta::Byte(1))]),
            Some(2.34 * 0.85)
        );
        assert_eq!(mob(&mut entities, 6, 50, vec![]), Some(1.7 * 0.85));
        assert_eq!(
            mob(&mut entities, 7, 120, vec![(12, Meta::Byte(-1))]),
            Some(0.81)
        );
        assert_eq!(mob(&mut entities, 8, 92, vec![]), Some(1.3));
        entities.apply(EntityPacket::SpawnObject {
            id: 9,
            kind: 78,
            position: [0; 3],
            pitch: 0,
            yaw: 0,
            data: 0,
            velocity: None,
        });
        let stand = entities.get(9).unwrap();
        assert_eq!(debug_eye_height(stand, 1.975), Some(1.975 * 0.9));
    }
}

/// Entity culling is on unless `BOB_ENTITY_CULL=0` (for measurement).
fn entity_culling() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("BOB_ENTITY_CULL").is_none_or(|v| v != "0"))
}

/// Large or special models drawn whatever the rays say: ghast, giant, slime,
/// magma cube, ender dragon, wither, iron golem, and fishing bobbers and
/// paintings (thin or wall-mounted).
fn never_culled(entity: &horizon_world_189::entities::Entity) -> bool {
    use horizon_world_189::entities::Kind;
    matches!(
        entity.kind,
        Kind::Mob(53 | 55 | 56 | 62 | 63 | 64 | 99) | Kind::Object(90) | Kind::Painting
    )
}
