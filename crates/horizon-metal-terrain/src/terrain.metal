#include <metal_stdlib>
#include <metal_command_buffer>
using namespace metal;
struct Camera { float4x4 matrix; float4 eye; float4 fog; };
struct Cull { float4 planes[5]; uint4 count; };
struct Draw { float4 low; float4 high; uint4 args; uint4 page; };
struct Geometry { array<device const packed_uint3 *, 1024> pages [[id(0)]]; };
struct Icb { command_buffer commands [[id(0)]]; };
struct Material { texture2d_array<float> atlas [[id(0)]]; sampler filtering [[id(1)]]; };
// Vertex outputs are kept small (half colour, the eye distance rather than the
// eye-relative vector): their size bounds the tiler's cost on Apple GPUs. A
// quad's four corners share one colour (`terrain::append`), so the colour is
// flat: nothing to interpolate, identical pixels.
struct Out { float4 position [[position]]; float2 uv; uint layer [[flat]]; half3 color [[flat]]; float distance; };
// The sRGB transfer function of each byte value i / 255, as a table: three
// reads per vertex instead of three pow calls.
constant float SRGB_TO_LINEAR[256] = {
    0.0, 0.000303526984, 0.000607053967, 0.000910580951, 0.00121410793, 0.00151763492, 0.0018211619, 0.00212468888,
    0.00242821587, 0.00273174285, 0.00303526984, 0.00334653576, 0.00367650732, 0.00402471702, 0.00439144204, 0.00477695348,
    0.0051815167, 0.00560539162, 0.00604883302, 0.00651209079, 0.00699541019, 0.00749903204, 0.00802319299, 0.00856812562,
    0.0091340587, 0.00972121732, 0.010329823, 0.010960094, 0.0116122452, 0.0122864884, 0.0129830323, 0.013702083,
    0.0144438436, 0.0152085144, 0.0159962934, 0.0168073758, 0.0176419545, 0.0185002201, 0.019382361, 0.0202885631,
    0.0212190104, 0.0221738848, 0.0231533662, 0.0241576324, 0.0251868596, 0.0262412219, 0.0273208916, 0.0284260395,
    0.0295568344, 0.0307134437, 0.0318960331, 0.0331047666, 0.0343398068, 0.0356013149, 0.0368894504, 0.0382043716,
    0.0395462353, 0.0409151969, 0.0423114106, 0.0437350293, 0.0451862044, 0.0466650863, 0.0481718242, 0.049706566,
    0.0512694584, 0.052860647, 0.0544802764, 0.05612849, 0.0578054302, 0.0595112382, 0.0612460542, 0.0630100177,
    0.0648032667, 0.0666259386, 0.0684781698, 0.0703600957, 0.0722718507, 0.0742135684, 0.0761853815, 0.0781874218,
    0.0802198203, 0.0822827071, 0.0843762115, 0.086500462, 0.0886555863, 0.0908417112, 0.0930589628, 0.0953074666,
    0.0975873471, 0.0998987282, 0.102241733, 0.104616484, 0.107023103, 0.109461711, 0.111932428, 0.114435374,
    0.116970668, 0.119538428, 0.122138772, 0.124771818, 0.12743768, 0.130136477, 0.132868322, 0.13563333,
    0.138431615, 0.141263291, 0.144128471, 0.147027266, 0.14995979, 0.152926152, 0.155926464, 0.158960835,
    0.162029376, 0.165132195, 0.1682694, 0.171441101, 0.174647404, 0.177888416, 0.181164244, 0.184474995,
    0.187820772, 0.191201683, 0.19461783, 0.19806932, 0.201556254, 0.205078736, 0.20863687, 0.212230757,
    0.2158605, 0.2195262, 0.223227957, 0.226965874, 0.230740049, 0.234550582, 0.238397574, 0.242281122,
    0.246201327, 0.250158285, 0.254152094, 0.258182853, 0.262250658, 0.266355605, 0.270497791, 0.274677312,
    0.278894263, 0.28314874, 0.287440838, 0.29177065, 0.296138271, 0.300543794, 0.304987314, 0.309468923,
    0.313988713, 0.318546778, 0.323143209, 0.327778098, 0.332451536, 0.337163615, 0.341914425, 0.346704056,
    0.3515326, 0.356400144, 0.36130678, 0.366252596, 0.37123768, 0.376262123, 0.381326011, 0.386429434,
    0.391572478, 0.396755231, 0.40197778, 0.407240212, 0.412542613, 0.417885071, 0.42326767, 0.428690497,
    0.434153636, 0.439657174, 0.445201195, 0.450785783, 0.456411023, 0.462077, 0.467783796, 0.473531496,
    0.479320183, 0.48514994, 0.49102085, 0.496932995, 0.502886458, 0.508881321, 0.514917665, 0.520995573,
    0.527115126, 0.533276404, 0.539479489, 0.545724461, 0.552011402, 0.55834039, 0.564711506, 0.571124829,
    0.57758044, 0.584078418, 0.590618841, 0.597201788, 0.603827339, 0.610495571, 0.617206562, 0.623960392,
    0.630757136, 0.637596874, 0.644479682, 0.651405637, 0.658374817, 0.665387298, 0.672443157, 0.67954247,
    0.686685312, 0.693871761, 0.701101892, 0.70837578, 0.715693501, 0.723055129, 0.73046074, 0.737910409,
    0.74540421, 0.752942217, 0.760524505, 0.768151147, 0.775822218, 0.783537792, 0.79129794, 0.799102738,
    0.806952258, 0.814846572, 0.822785754, 0.830769877, 0.838799012, 0.846873232, 0.854992608, 0.863157213,
    0.871367119, 0.879622397, 0.887923118, 0.896269353, 0.904661174, 0.913098652, 0.921581856, 0.930110858,
    0.938685728, 0.947306537, 0.955973353, 0.964686248, 0.97344529, 0.98225055, 0.991102097, 1,
};
struct TerrainIn { uint3 words [[attribute(0)]]; float3 base [[attribute(1)]]; };
vertex Out terrain(TerrainIn in [[stage_in]], constant Camera &camera [[buffer(2)]]) {
    uint3 words = in.words;
    uint3 xyz = uint3(words.x & 2047u, words.y & 32767u, (words.x >> 11u) & 2047u);
    float3 position = float3(xyz) / 64.0 - 8.0 + in.base;
    Out out;
    out.position = camera.matrix * float4(position, 1.0);
    out.uv = float2(uint2((words.y >> 16u) & 4095u, (words.y >> 28u) | ((words.z & 255u) << 4u))) / 128.0;
    out.layer = (words.x >> 22u) | (((words.y >> 15u) & 1u) << 10u);
    out.color = half3(SRGB_TO_LINEAR[(words.z >> 8u) & 255u], SRGB_TO_LINEAR[(words.z >> 16u) & 255u], SRGB_TO_LINEAR[words.z >> 24u]);
    out.distance = length(position - camera.eye.xyz);
    return out;
}
float4 shade(Out in, float4 texel, constant Camera &camera) {
    float fog = clamp((in.distance - camera.fog.w) / max(camera.eye.w - camera.fog.w, 1.0), 0.0, 1.0);
    return float4(mix(texel.rgb * float3(in.color), camera.fog.rgb, fog), texel.a);
}
fragment float4 solid(Out in [[stage_in]], constant Material &material [[buffer(0)]], constant Camera &camera [[buffer(1)]]) {
    return shade(in, material.atlas.sample(material.filtering, in.uv, in.layer), camera);
}
fragment float4 cutout(Out in [[stage_in]], constant Material &material [[buffer(0)]], constant Camera &camera [[buffer(1)]]) {
    float4 texel = material.atlas.sample(material.filtering, in.uv, in.layer);
    if (texel.a < 0.1) discard_fragment();
    return shade(in, texel, camera);
}
kernel void cull_and_encode(uint index [[thread_position_in_grid]], constant Cull &cull [[buffer(0)]], device const Draw *draws [[buffer(1)]], device const uint *indices [[buffer(2)]], device Icb &output [[buffer(3)]], device const Geometry &geometry [[buffer(4)]], device const Camera *camera [[buffer(5)]], device const packed_float3 *bases [[buffer(6)]], device const Material *material [[buffer(8)]]) {
    if (index >= cull.count.x) return;
    Draw draw = draws[index];
    bool visible = true;
    for (uint p = 0; p < 5; ++p) {
        float3 corner = select(draw.low.xyz - 0.015625, draw.high.xyz + 0.015625, cull.planes[p].xyz >= 0.0);
        visible = visible && dot(cull.planes[p].xyz, corner) + cull.planes[p].w >= 0.0;
    }
    // Every slot is written each frame, so no separate reset pass is needed.
    render_command command(output.commands, index);
    if (!visible) {
        command.reset();
    } else {
        command.set_vertex_buffer(geometry.pages[draw.page.x], 0);
        command.set_vertex_buffer(bases, 1);
        command.set_vertex_buffer(camera, 2);
        command.set_fragment_buffer(material, 0);
        command.set_fragment_buffer(camera, 1);
        command.draw_indexed_primitives(primitive_type::triangle, draw.args.y, indices + draw.args.x, 1, as_type<int>(draw.args.z), draw.args.w);
    }
}
// Occlusion, run after the nearby solid terrain (the occluders) has been drawn.
// The depth pyramid holds, per texel, the farthest depth of every pixel under it
// (reversed Z: the smallest value); pixels outside the viewport count as far.
kernel void hiz_seed(uint2 gid [[thread_position_in_grid]], depth2d<float, access::read> depth [[texture(0)]], texture2d<float, access::write> level [[texture(1)]], constant uint4 &size [[buffer(0)]]) {
    if (gid.x >= size.z || gid.y >= size.w) return;
    float value = (gid.x < size.x && gid.y < size.y) ? depth.read(gid) : 0.0;
    level.write(float4(value), gid);
}
kernel void hiz_reduce(uint2 gid [[thread_position_in_grid]], texture2d<float, access::read> source [[texture(0)]], texture2d<float, access::write> target [[texture(1)]]) {
    if (gid.x >= target.get_width() || gid.y >= target.get_height()) return;
    uint2 edge = uint2(source.get_width(), source.get_height()) - 1u;
    uint2 at = min(gid * 2u, edge);
    // Rectangular mip chains reach one texel on one axis first. Duplicate
    // that edge instead of reading outside the source texture.
    float value = min(min(source.read(at).x, source.read(min(at + uint2(1u, 0u), edge)).x),
                      min(source.read(min(at + uint2(0u, 1u), edge)).x, source.read(min(at + uint2(1u, 1u), edge)).x));
    target.write(float4(value), gid);
}
struct Occlusion { uint4 range; float4 viewport; };
// A command stays unless its whole box, as projected with this frame's camera,
// lies behind the farthest occluder depth of every pyramid texel it touches. A box
// reaching the eye plane always stays. Commands already culled are reset again,
// which changes nothing.
kernel void occlude(uint index [[thread_position_in_grid]], constant Occlusion &occlusion [[buffer(0)]], device const Draw *draws [[buffer(1)]], device atomic_uint *culled [[buffer(2)]], device Icb &output [[buffer(3)]], constant Camera &camera [[buffer(4)]], texture2d<float, access::read> hiz [[texture(0)]]) {
    uint slot = occlusion.range.x + index;
    if (slot >= occlusion.range.y) return;
    Draw draw = draws[slot];
    float3 low = draw.low.xyz - 0.015625;
    float3 high = draw.high.xyz + 0.015625;
    float2 first = float2(INFINITY);
    float2 last = float2(-INFINITY);
    float nearest = 0.0;
    for (uint corner = 0; corner < 8u; ++corner) {
        float3 at = select(low, high, bool3((corner & 1u) != 0u, (corner & 2u) != 0u, (corner & 4u) != 0u));
        float4 clip = camera.matrix * float4(at, 1.0);
        if (clip.w <= 1.0e-4) return;
        float3 ndc = clip.xyz / clip.w;
        float2 pixel = float2((ndc.x * 0.5 + 0.5) * occlusion.viewport.x, (0.5 - ndc.y * 0.5) * occlusion.viewport.y);
        first = min(first, pixel);
        last = max(last, pixel);
        nearest = max(nearest, ndc.z);
    }
    // One pixel of slack on every side, clamped to the viewport.
    first = max(floor(first) - 1.0, float2(0.0));
    last = min(ceil(last) + 1.0, occlusion.viewport.xy - 1.0);
    if (any(last < first)) return;
    float extent = max(last.x - first.x, last.y - first.y) + 1.0;
    uint level = min(uint(ceil(log2(max(extent * 0.5, 1.0)))), uint(occlusion.viewport.z) - 1u);
    uint2 from = uint2(first) >> level;
    uint2 to = uint2(last) >> level;
    float farthest = 1.0;
    for (uint y = from.y; y <= to.y; ++y) {
        for (uint x = from.x; x <= to.x; ++x) {
            farthest = min(farthest, hiz.read(uint2(x, y), level).x);
        }
    }
    if (nearest < farthest * 0.9999 - 1.0e-7) {
        render_command command(output.commands, slot);
        command.reset();
        atomic_fetch_add_explicit(culled, 1u, memory_order_relaxed);
    }
}
