// Vertex shader
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>
};

struct VertexData {
    @location(0) position: vec3<f32>,
    @location(1) color: vec4<f32>
}

@vertex
fn vs_main(
    @builtin(vertex_index) in_vertex_index: u32,
    data: VertexData
) -> VertexOutput {
    var out: VertexOutput;

    out.clip_position = vec4<f32>(data.position, 1.0);
    out.color = data.color;

    return out;
}

// Fragment shader
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return in.color;
}
