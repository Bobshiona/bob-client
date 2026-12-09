//! Motion Blur: the world target keeps a share of the frames before it. The
//! last result is kept in a history texture; each frame lays it over the new
//! world at `strength`, then copies the blend back into the history. The
//! interface draws afterwards and stays sharp. While it is on the world
//! always draws into the render-scale target, even at 100%.

const SHADER: &str = r#"
@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var filtering: sampler;

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vertex_main(@builtin(vertex_index) index: u32) -> Out {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var out: Out;
    out.position = vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
    out.uv = vec2<f32>(corner.x, 1.0 - corner.y);
    return out;
}

// Over the new frame: the history at the strength, as alpha.
@fragment
fn blend_main(in: Out) -> @location(0) vec4<f32> {
    let past = textureSampleLevel(source, filtering, in.uv, 0.0).rgb;
    return vec4<f32>(past, ALPHA);
}

// Into the history: the blended frame as it is.
@fragment
fn keep_main(in: Out) -> @location(0) vec4<f32> {
    return vec4<f32>(textureSampleLevel(source, filtering, in.uv, 0.0).rgb, 1.0);
}
"#;

/// How much of the past each strength keeps.
pub const STRENGTHS: [f32; 4] = [0.0, 0.35, 0.55, 0.72];

struct History {
    texture: wgpu::Texture,
    size: (u32, u32),
    bindings: wgpu::BindGroup,
    /// The history holds a frame: the first after (re)making it only keeps.
    filled: bool,
}

pub struct MotionBlur {
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    format: wgpu::TextureFormat,
    /// One blend pipeline per strength (the alpha is baked in).
    blend: Vec<wgpu::RenderPipeline>,
    keep: wgpu::RenderPipeline,
    history: Option<History>,
}

impl MotionBlur {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Motion blur bindings"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Motion blur"),
            bind_group_layouts: &[Some(&layout)],
            ..Default::default()
        });
        let pipeline = |alpha: Option<f32>| {
            let source = SHADER.replace("ALPHA", &format!("{:.4}", alpha.unwrap_or(1.0)));
            let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Motion blur"),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            });
            let blend = alpha.map(|_| wgpu::BlendState::ALPHA_BLENDING);
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Motion blur"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vertex_main"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(if alpha.is_some() {
                        "blend_main"
                    } else {
                        "keep_main"
                    }),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let blend = STRENGTHS.iter().map(|&s| pipeline(Some(s))).collect();
        let keep = pipeline(None);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Motion blur"),
            ..Default::default()
        });
        Self {
            layout,
            sampler,
            format,
            blend,
            keep,
            history: None,
        }
    }

    /// Forget the history (a new world, a resize or the mod switched off).
    pub fn reset(&mut self) {
        self.history = None;
    }

    fn bind(&self, device: &wgpu::Device, view: &wgpu::TextureView) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Motion blur"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        })
    }

    /// Blend the history over the world in `target` (a texture the size of
    /// `size` that can be sampled), then keep the result.
    pub fn apply(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::Texture,
        size: (u32, u32),
        level: u8,
    ) {
        let level = usize::from(level).min(STRENGTHS.len() - 1);
        if level == 0 {
            self.history = None;
            return;
        }
        if self.history.as_ref().is_none_or(|h| h.size != size) {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Motion blur history"),
                size: wgpu::Extent3d {
                    width: size.0,
                    height: size.1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            let bindings = self.bind(device, &view);
            self.history = Some(History {
                texture,
                size,
                bindings,
                filled: false,
            });
        }
        let target_view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let target_bindings = self.bind(device, &target_view);
        let Some(history) = &mut self.history else {
            return;
        };
        if history.filled {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Motion blur blend"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.blend[level]);
            pass.set_bind_group(0, &history.bindings, &[]);
            pass.draw(0..3, 0..1);
        }
        let history_view = history
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Motion blur keep"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &history_view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.keep);
        pass.set_bind_group(0, &target_bindings, &[]);
        pass.draw(0..3, 0..1);
        history.filled = true;
    }
}
