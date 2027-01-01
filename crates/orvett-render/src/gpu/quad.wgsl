@group(0) @binding(0) var<uniform> vp: mat4x4f;
@group(1) @binding(0) var image: texture_2d<f32>;
@group(1) @binding(1) var filtering: sampler;

struct Output {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) tint: vec4f,
    @location(2) @interpolate(flat) rect: vec4f,
}

@vertex
fn vs_main(@location(0) local: vec2f, @location(1) uv: vec2f,
           @location(2) axes: vec4f, @location(3) center: vec2f,
           @location(4) tint: vec4f, @location(5) rect: vec4f) -> Output {
    let world = center + axes.xy * local.x + axes.zw * local.y;
    return Output(vp * vec4f(world, 0.0, 1.0), mix(rect.xy, rect.zw, uv), tint, rect);
}

@fragment
fn fs_main(in: Output) -> @location(0) vec4f {
    let inset = 0.5 / vec2f(textureDimensions(image));
    return textureSample(image, filtering, clamp(in.uv, in.rect.xy + inset, in.rect.zw - inset)) * in.tint;
}
