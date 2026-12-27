struct Camera {
    view_proj: mat4x4<f32>,
    eye: vec4<f32>,
    fog: vec4<f32>,
    fog_color: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;
@group(1) @binding(0) var tex: texture_2d_array<f32>;
@group(1) @binding(1) var samp: sampler;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) layer: u32,
    @location(3) shade: f32,
    @location(4) uv: vec2<f32>,
};

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) layer: u32,
    @location(2) shade: f32,
    @location(3) world_pos: vec3<f32>,
    @location(4) normal: vec3<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    var out: VsOut;
    out.clip = camera.view_proj * vec4<f32>(in.pos, 1.0);
    out.uv = in.uv;
    out.layer = in.layer;
    out.shade = in.shade;
    out.world_pos = in.pos;
    out.normal = in.normal;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let c = textureSample(tex, samp, in.uv, i32(in.layer));
    if in.layer == 12u && c.a < 0.1 {
        discard;
    }
    let sun_angle = atan2(camera.fog.z, camera.fog.w);
    let daylight = smoothstep(-0.22, 0.12, sin(sun_angle));
    let sun_dir = normalize(vec3<f32>(cos(sun_angle) * 0.62, sin(sun_angle), sin(sun_angle) * 0.48));
    let diffuse = max(dot(normalize(in.normal), sun_dir), 0.0);
    let ambient = mix(0.19, 0.48, daylight);
    let direct = diffuse * mix(0.12, 0.58, daylight);
    let warm_sun = vec3<f32>(1.0, 0.88, 0.70);
    let light_color = mix(vec3<f32>(0.56, 0.68, 1.0), warm_sun, daylight);
    let lit = c.rgb * in.shade * (vec3<f32>(ambient) + light_color * direct);

    let dist = length(in.world_pos - camera.eye.xyz);
    let fog_t = clamp((dist - camera.fog.x) / max(camera.fog.y - camera.fog.x, 0.001), 0.0, 1.0);
    let final_rgb = mix(lit, camera.fog_color.rgb, fog_t);

    let alpha = select(c.a, 0.52, in.layer == 8u);
    return vec4<f32>(final_rgb, alpha);
}

@vertex
fn vs_outline(@location(0) pos: vec3<f32>) -> @builtin(position) vec4<f32> {
    return camera.view_proj * vec4<f32>(pos, 1.0);
}

@fragment
fn fs_outline() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 1.0, 1.0, 1.0);
}
