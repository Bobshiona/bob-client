// Entity shadows (shadows.rs): camera-relative quads on the blocks under
// entities, textured with misc/shadow, blended and depth-tested.
struct Shadows {
    matrix: mat4x4<f32>,
}
@group(0) @binding(0) var<uniform> shadows: Shadows;
@group(0) @binding(1) var shadow_texture: texture_2d<f32>;
@group(0) @binding(2) var shadow_sampler: sampler;

struct ShadowOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) alpha: f32,
}

@vertex
fn shadow_vertex(
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) alpha: f32,
) -> ShadowOut {
    var out: ShadowOut;
    out.position = shadows.matrix * vec4<f32>(position, 1.0);
    out.uv = uv;
    out.alpha = alpha;
    return out;
}

@fragment
fn shadow_fragment(in: ShadowOut) -> @location(0) vec4<f32> {
    let texel = textureSample(shadow_texture, shadow_sampler, in.uv);
    let c = vec4<f32>(texel.rgb, texel.a * in.alpha);
    // The entity pass's alphaFunc(GL_GREATER, 0.1).
    if c.a <= 0.1 {
        discard;
    }
    return c;
}
