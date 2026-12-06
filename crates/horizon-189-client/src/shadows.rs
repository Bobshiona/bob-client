//! Entity shadows as `Render.renderShadow` draws them: `misc/shadow` laid on
//! the tops of the full blocks under an entity, fading with height above them,
//! with the light there, and out to nothing 16 blocks from the camera.
use horizon_world_189::World;
use horizon_world_189::entities::{Entity, Kind};

/// One shadow vertex, camera-relative.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ShadowVertex {
    pub position: [f32; 3],
    pub uv: [f32; 2],
    pub alpha: f32,
}

/// `Render.shadowSize` and `shadowOpaque` for what this entity is, as
/// `RenderManager` builds its renderers; `None` for no shadow.
pub fn shadow_size(entity: &Entity) -> Option<(f32, f32)> {
    let size = match entity.kind {
        Kind::Player { .. } => 0.5,
        // RenderSlime and RenderMagmaCube: 0.25 per size.
        Kind::Mob(55 | 62) => 0.25 * f32::from(entity.variant.max(1)),
        Kind::Mob(52 | 64) => 1.0,
        Kind::Mob(53) => 3.0,
        Kind::Mob(59 | 90 | 91 | 92 | 94 | 96) => 0.7,
        Kind::Mob(60 | 67 | 93 | 101) => 0.3,
        Kind::Mob(65) => 0.25,
        Kind::Mob(98) => 0.4,
        Kind::Mob(100) => 0.75,
        Kind::Mob(_) => 0.5,
        // Items and experience orbs: 0.15 at 0.75.
        Kind::Object(2) | Kind::Orb => return Some((0.15, 0.75)),
        // Boats, minecarts, primed TNT, ender crystals, falling blocks.
        Kind::Object(1 | 10 | 50 | 51 | 70) => 0.5,
        // Armor stands, projectiles, frames, knots and the rest.
        Kind::Object(_) | Kind::Painting => return None,
    };
    // EntityLiving children: half size (players are not EntityLiving).
    let size = if entity.child && matches!(entity.kind, Kind::Mob(_)) {
        size * 0.5
    } else {
        size
    };
    Some((size, 1.0))
}

/// `WorldProvider.lightBrightnessTable` (the overworld's, no ambient).
fn light_brightness(level: u8) -> f32 {
    let f = 1.0 - f32::from(level.min(15)) / 15.0;
    (1.0 - f) / (f * 3.0 + 1.0)
}

/// `Block.isFullCube` for the block under a shadow, for what this client
/// tracks: full blocks, plus glass, leaves, ice and slime, which are full
/// cubes without being opaque. Barriers draw nothing.
fn takes_shadow(id: u16) -> bool {
    id != 166
        && (horizon_world_189::blocks::block(id).full_block()
            || matches!(id, 18 | 20 | 79 | 95 | 161 | 165))
}

/// `Render.func_180549_a` for one block position: the shadow quad on the
/// top of the block below `at`, or `None` where it would be invisible.
/// `feet` is the entity's interpolated position, `alpha` its shadow
/// opacity after distance, `brightness` the light at `at`.
fn block_quad(
    feet: [f64; 3],
    size: f32,
    alpha: f32,
    at: [i32; 3],
    brightness: f32,
    camera: [f64; 3],
) -> Option<[ShadowVertex; 6]> {
    let height = feet[1] - f64::from(at[1]);
    let a = ((f64::from(alpha) - height / 2.0) * 0.5 * f64::from(brightness)).min(1.0);
    if a < 0.0 {
        return None;
    }
    let size = f64::from(size);
    let (x0, x1) = (f64::from(at[0]), f64::from(at[0]) + 1.0);
    let (z0, z1) = (f64::from(at[2]), f64::from(at[2]) + 1.0);
    let y = f64::from(at[1]) + 0.015_625;
    let u = |x: f64| ((feet[0] - x) / 2.0 / size + 0.5) as f32;
    let v = |z: f64| ((feet[2] - z) / 2.0 / size + 0.5) as f32;
    let corner = |x: f64, z: f64| ShadowVertex {
        position: [
            (x - camera[0]) as f32,
            (y - camera[1]) as f32,
            (z - camera[2]) as f32,
        ],
        uv: [u(x), v(z)],
        alpha: a as f32,
    };
    let quad = [
        corner(x0, z0),
        corner(x0, z1),
        corner(x1, z1),
        corner(x1, z0),
    ];
    Some([quad[0], quad[1], quad[2], quad[0], quad[2], quad[3]])
}

/// This frame's shadow quads for `entities` (those drawn), relative to
/// `camera`.
pub fn vertices<'a>(
    world: &World,
    entities: impl Iterator<Item = &'a Entity>,
    partial: f32,
    camera: [f64; 3],
    light: impl Fn([i32; 3]) -> u8,
    out: &mut Vec<ShadowVertex>,
) {
    for entity in entities {
        if entity.invisible() {
            continue;
        }
        let Some((size, opaque)) = shadow_size(entity) else {
            continue;
        };
        let feet: [f64; 3] = std::array::from_fn(|axis| {
            entity.previous[axis]
                + (entity.position[axis] - entity.previous[axis]) * f64::from(partial)
        });
        // Render.doRenderShadowAndFire: squared distance, gone at 16 blocks.
        let distance: f64 = (0..3).map(|axis| (feet[axis] - camera[axis]).powi(2)).sum();
        let alpha = ((1.0 - distance / 256.0) as f32) * opaque;
        if alpha <= 0.0 {
            continue;
        }
        let s = f64::from(size);
        let floor = |v: f64| v.floor() as i32;
        for x in floor(feet[0] - s)..=floor(feet[0] + s) {
            for y in floor(feet[1] - s)..=floor(feet[1]) {
                for z in floor(feet[2] - s)..=floor(feet[2] + s) {
                    let below = world.block(x, y - 1, z).unwrap_or_default().block_id();
                    if !takes_shadow(below) {
                        continue;
                    }
                    let level = light([x, y, z]);
                    if level <= 3 {
                        continue;
                    }
                    let brightness = light_brightness(level);
                    if let Some(quad) = block_quad(feet, size, alpha, [x, y, z], brightness, camera)
                    {
                        out.extend_from_slice(&quad);
                    }
                }
            }
        }
    }
}

/// The GPU side: the shadow image (clamped, as its .mcmeta asks), a uniform
/// and a blended pipeline; this frame's quads are written each frame.
pub struct Pass {
    pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    bindings: wgpu::BindGroup,
    vertices: wgpu::Buffer,
    capacity: u64,
    count: u32,
}

impl Pass {
    /// `None` without the shadow image (`width`, `height`, RGBA).
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        image: Option<&(u32, u32, Vec<u8>)>,
        format: wgpu::TextureFormat,
    ) -> Option<Self> {
        let (width, height, rgba) = image?;
        let size = wgpu::Extent3d {
            width: *width,
            height: *height,
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Entity shadow"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(*height),
            },
            size,
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Entity shadow sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Entity shadow resources"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Entity shadow uniform"),
            size: 64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Entity shadow resources"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Entity shadow shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shadows.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Entity shadow layout"),
            bind_group_layouts: &[Some(&layout)],
            ..Default::default()
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Entity shadows"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("shadow_vertex"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<ShadowVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0=>Float32x3, 1=>Float32x2, 2=>Float32],
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            // depthMask(false): blended over the ground, never hiding it.
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("shadow_fragment"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    // blendFunc(770, 771)
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::COLOR,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let capacity = 1024;
        let vertices = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Entity shadow quads"),
            size: capacity * std::mem::size_of::<ShadowVertex>() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Some(Self {
            pipeline,
            uniform,
            bindings,
            vertices,
            capacity,
            count: 0,
        })
    }

    /// This frame's quads; `matrix` is the projection times the view's
    /// rotation (the vertices are camera-relative).
    pub fn update(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        vertices: &[ShadowVertex],
        matrix: glam::Mat4,
    ) {
        self.count = vertices.len() as u32;
        if vertices.is_empty() {
            return;
        }
        if vertices.len() as u64 > self.capacity {
            self.capacity = (vertices.len() as u64).next_power_of_two();
            self.vertices = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Entity shadow quads"),
                size: self.capacity * std::mem::size_of::<ShadowVertex>() as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        queue.write_buffer(&self.vertices, 0, bytemuck::cast_slice(vertices));
        queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&matrix.to_cols_array()),
        );
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) -> u32 {
        if self.count == 0 {
            return 0;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bindings, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(0..self.count, 0..1);
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadow_quads_follow_render_shadow() {
        // An entity standing on a block (feet at the block top, y 64):
        // full opacity, light 15, so alpha 0.5; centred UVs at the entity.
        let quad =
            block_quad([10.5, 64.0, 20.5], 0.5, 1.0, [10, 64, 20], 1.0, [0.0; 3]).expect("visible");
        assert!((quad[0].alpha - 0.5).abs() < 1e-6);
        assert!((quad[0].position[1] - 64.015_625).abs() < 1e-4);
        // Block corner (10, 20): (10.5 - 10) / 2 / 0.5 + 0.5 = 1.0.
        assert_eq!(quad[0].uv, [1.0, 1.0]);
        // Corner (11, 21) is the opposite edge of the image.
        assert_eq!(quad[2].uv, [0.0, 0.0]);
        // Two blocks up, the shadow has faded out: 1 - 2/2 = 0.
        let high = block_quad([10.5, 66.5, 20.5], 0.5, 1.0, [10, 64, 20], 1.0, [0.0; 3]);
        assert!(high.is_none());
    }

    #[test]
    fn shadow_sizes_follow_render_manager() {
        let mut entities = horizon_world_189::entities::Entities::default();
        entities.apply(horizon_protocol_47::entities::EntityPacket::SpawnPlayer {
            id: 7,
            uuid: 0,
            position: [0, 0, 0],
            yaw: 0,
            pitch: 0,
            held_item: 0,
            metadata: vec![],
        });
        let mut entity = entities.get(7).expect("spawned").clone();
        assert_eq!(shadow_size(&entity), Some((0.5, 1.0)));
        entity.kind = Kind::Mob(92);
        assert_eq!(shadow_size(&entity), Some((0.7, 1.0)));
        entity.child = true;
        assert_eq!(shadow_size(&entity), Some((0.35, 1.0)));
        entity.kind = Kind::Object(2);
        assert_eq!(shadow_size(&entity), Some((0.15, 0.75)));
        entity.kind = Kind::Object(78);
        assert_eq!(shadow_size(&entity), None);
        entity.kind = Kind::Mob(55);
        entity.child = false;
        entity.variant = 4;
        assert_eq!(shadow_size(&entity), Some((1.0, 1.0)));
        // Light 15 is full brightness; 0 is none.
        assert_eq!(light_brightness(15), 1.0);
        assert_eq!(light_brightness(0), 0.0);
    }
}
