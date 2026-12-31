struct VertexOutput {
    @builtin(position) position: vec4f,
    @location(0) color: vec3f,
}

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    let positions = array(vec2f(0.0, 0.78), vec2f(-0.48, -0.68), vec2f(0.48, -0.68));
    let colors = array(vec3f(1.0, 0.09, 0.18), vec3f(0.015, 0.93, 0.76), vec3f(0.19, 0.035, 1.0));
    return VertexOutput(vec4f(positions[index], 0.0, 1.0), colors[index]);
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4f {
    return vec4f(in.color, 1.0);
}
