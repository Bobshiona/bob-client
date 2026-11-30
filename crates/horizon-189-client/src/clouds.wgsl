// Fast clouds (clouds.rs): one 512-block square at cloud height around the
// camera, textured with environment/clouds, blended and depth-tested.
struct Clouds {
    // Projection times the view's rotation: the square is camera-relative.
    matrix: mat4x4<f32>,
    // rgb: linear cloud colour; w: the vertex alpha (0.8).
    colour: vec4<f32>,
    // x: the plane's height above the camera; yz: texture offset; w: fog end.
    place: vec4<f32>,
    // rgb: linear fog colour; w: fog start.
    fog: vec4<f32>,
}
@group(0) @binding(0) var<uniform> clouds: Clouds;
@group(0) @binding(1) var cloud_texture: texture_2d<f32>;
@group(0) @binding(2) var cloud_sampler: sampler;

struct CloudOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) relative: vec3<f32>,
}

@vertex
fn cloud_vertex(@builtin(vertex_index) index: u32) -> CloudOut {
    // renderCloudsFast covers x and z from -256 to 256 around the viewer.
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(1.0, -1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, 1.0),
    );
    let xz = corners[index] * 256.0;
    let p = vec3<f32>(xz.x, clouds.place.x, xz.y);
    var out: CloudOut;
    out.position = clouds.matrix * vec4<f32>(p, 1.0);
    // 4.8828125E-4 = 1/2048: one texel spans eight blocks.
    out.uv = xz / 2048.0 + clouds.place.yz;
    out.relative = p;
    return out;
}

@fragment
fn cloud_fragment(in: CloudOut) -> @location(0) vec4<f32> {
    let c = clouds.colour * textureSample(cloud_texture, cloud_sampler, in.uv);
    // alphaFunc(GL_GREATER, 0.1)
    if c.a <= 0.1 {
        discard;
    }
    // setupFog(0): the terrain's linear fog, which leaves alpha alone.
    let span = max(clouds.place.w - clouds.fog.w, 1.0);
    let f = clamp((length(in.relative) - clouds.fog.w) / span, 0.0, 1.0);
    return vec4<f32>(mix(c.rgb, clouds.fog.rgb, f), c.a);
}
