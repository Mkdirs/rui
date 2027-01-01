// Vertex shader
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uvs: vec2<f32>
};

struct VertexData {
    @location(0) position: vec3<f32>,
    @location(1) color: vec4<f32>,
    @location(2) uvs: vec2<f32>
}

@vertex
fn vs_main(
    @builtin(vertex_index) in_vertex_index: u32,
    data: VertexData
) -> VertexOutput {
    var out: VertexOutput;

    out.clip_position = vec4<f32>(data.position, 1.0);
    out.color = data.color;
    out.uvs = data.uvs;

    return out;
}

@group(0) @binding(0)
var texture: texture_2d<f32>;
@group(0) @binding(1)
var s: sampler;

// Fragment shader
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    var tex = textureSample(texture, s, in.uvs);

    return in.color * tex;
}
