//! Fast clouds as `RenderGlobal.renderCloudsFast` draws them: one square
//! 512 blocks across at cloud height (128, plus 0.33), centred on the viewer,
//! textured with `environment/clouds` at eight blocks a texel, drifting 0.03
//! blocks a tick along x, in `World.getCloudColour` at alpha 0.8, blended,
//! both faces, under the terrain's fog. Drawn only in the overworld at render
//! distances of 4 and up (`GameSettings.shouldRenderClouds`).
use glam::Mat4;

/// `WorldProvider.getCloudHeight`.
const CLOUD_HEIGHT: f64 = 128.0;

/// `World.getCloudColour` for the default white `cloudColour`, in vanilla's
/// (gamma) colour space.
pub fn colour(celestial: f32, rain: f32, thunder: f32) -> [f32; 3] {
    let light = ((celestial * std::f32::consts::PI * 2.0).cos() * 2.0 + 0.5).clamp(0.0, 1.0);
    let mut c = [1.0f32; 3];
    let toward_grey = |c: [f32; 3], strength: f32, grey: f32| {
        let luma = (c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11) * grey;
        let keep = 1.0 - strength * 0.95;
        c.map(|v| v * keep + luma * (1.0 - keep))
    };
    if rain > 0.0 {
        c = toward_grey(c, rain, 0.6);
    }
    c[0] *= light * 0.9 + 0.1;
    c[1] *= light * 0.9 + 0.1;
    c[2] *= light * 0.85 + 0.15;
    if thunder > 0.0 {
        c = toward_grey(c, thunder, 0.2);
    }
    c
}

/// One frame's clouds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// Linear colour.
    pub colour: [f32; 3],
    /// The plane's height above the camera.
    pub height: f32,
    /// Texture offset, 0 to 1 on each axis.
    pub offset: [f32; 2],
}

/// Where this frame's clouds sit for a camera at `camera` after `ticks`
/// client ticks (fractional): `renderCloudsFast`'s placement, with the
/// position wrapped every 2048 blocks as it does.
pub fn frame(colour: [f32; 3], camera: [f64; 3], ticks: f64) -> Frame {
    let wrap = |v: f64| ((v - (v / 2048.0).floor() * 2048.0) / 2048.0) as f32;
    Frame {
        colour: crate::sky::linear(colour),
        height: (CLOUD_HEIGHT + 0.33 - camera[1]) as f32,
        offset: [wrap(camera[0] + ticks * 0.03), wrap(camera[2])],
    }
}

/// The GPU side: the clouds image (repeating), a uniform and a blended
/// pipeline drawing one square from the vertex index.
pub struct Pass {
    pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    bindings: wgpu::BindGroup,
    shown: bool,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniform {
    matrix: [f32; 16],
    colour: [f32; 4],
    place: [f32; 4],
    fog: [f32; 4],
}

impl Pass {
    /// `None` without the clouds image (`width`, `height`, RGBA).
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
            label: Some("Clouds"),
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
            label: Some("Clouds sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            ..Default::default()
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Clouds resources"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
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
            label: Some("Clouds uniform"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Clouds resources"),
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
            label: Some("Clouds shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("clouds.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Clouds layout"),
            bind_group_layouts: &[Some(&layout)],
            ..Default::default()
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Fast clouds"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("cloud_vertex"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            // GlStateManager.disableCull: seen from above and below.
            primitive: wgpu::PrimitiveState::default(),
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
                entry_point: Some("cloud_fragment"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    // blendFunc(770, 771, 1, 0)
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::COLOR,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        Some(Self {
            pipeline,
            uniform,
            bindings,
            shown: false,
        })
    }

    /// This frame's clouds, or `None` to draw none. `matrix` is the
    /// projection times the view's rotation; `fog` is the linear fog colour
    /// and `fog_end` the render distance in blocks.
    pub fn update(
        &mut self,
        queue: &wgpu::Queue,
        frame: Option<Frame>,
        matrix: Mat4,
        fog: [f32; 3],
        fog_end: f32,
    ) {
        self.shown = frame.is_some();
        let Some(frame) = frame else {
            return;
        };
        let [r, g, b] = frame.colour;
        let uniform = Uniform {
            matrix: matrix.to_cols_array(),
            colour: [r, g, b, 0.8],
            place: [frame.height, frame.offset[0], frame.offset[1], fog_end],
            fog: [fog[0], fog[1], fog[2], fog_end * 0.75],
        };
        queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&uniform));
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) -> u32 {
        if !self.shown {
            return 0;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bindings, &[]);
        pass.draw(0..6, 0..1);
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloud_colour_follows_get_cloud_colour() {
        // Noon: white. Midnight: light 0, so (0.1, 0.1, 0.15).
        assert_eq!(colour(0.0, 0.0, 0.0), [1.0, 1.0, 1.0]);
        let night = colour(0.5, 0.0, 0.0);
        assert!((night[0] - 0.1).abs() < 1e-5 && (night[2] - 0.15).abs() < 1e-5);
        // Full rain at noon: 0.05 white plus 0.95 of 0.6 grey.
        let rain = colour(0.0, 1.0, 0.0);
        assert!((rain[0] - (0.05 + 0.95 * 0.6)).abs() < 1e-5);
        // Thunder darkens further.
        assert!(colour(0.0, 1.0, 1.0)[0] < rain[0]);
    }

    #[test]
    fn cloud_placement_wraps_and_drifts_like_render_clouds_fast() {
        let at = frame([1.0; 3], [0.0, 64.0, 0.0], 0.0);
        assert!((at.height - 64.33).abs() < 1e-4);
        assert_eq!(at.offset, [0.0, 0.0]);
        // 0.03 blocks a tick: 100 ticks move three blocks along x only.
        let later = frame([1.0; 3], [0.0, 64.0, 0.0], 100.0);
        assert!((later.offset[0] - 3.0 / 2048.0).abs() < 1e-6 && later.offset[1] == 0.0);
        // Positions wrap every 2048 blocks, negatives included.
        let west = frame([1.0; 3], [-1.0, 64.0, 2049.0], 0.0);
        assert!((west.offset[0] - 2047.0 / 2048.0).abs() < 1e-6);
        assert!((west.offset[1] - 1.0 / 2048.0).abs() < 1e-6);
    }
}
