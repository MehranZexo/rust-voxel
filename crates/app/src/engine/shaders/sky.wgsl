struct SkyUniform {
    inverse_view_proj: mat4x4<f32>,
    eye: vec4<f32>,
    params: vec4<f32>,
};

@group(0) @binding(0) var<uniform> sky: SkyUniform;

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    return vec4<f32>(positions[index], 0.999, 1.0);
}

fn hash_cell(cell: vec2<f32>) -> f32 {
    return fract(sin(dot(cell, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

@fragment
fn fs_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let width = max(sky.params.z, 1.0);
    let height = max(sky.params.y, 1.0);
    let ndc = vec2<f32>(position.x / width * 2.0 - 1.0, 1.0 - position.y / height * 2.0);
    let far_point = sky.inverse_view_proj * vec4<f32>(ndc, 1.0, 1.0);
    let ray = normalize(far_point.xyz / max(abs(far_point.w), 0.00001) - sky.eye.xyz);

    let time = sky.params.x;
    let sun_dir = normalize(vec3<f32>(cos(time) * 0.62, sin(time), sin(time) * 0.48));
    let sun_height = sun_dir.y;
    let daylight = smoothstep(-0.22, 0.12, sun_height);
    let sky_height = clamp(ray.y * 0.5 + 0.5, 0.0, 1.0);

    let night_horizon = vec3<f32>(0.045, 0.065, 0.12);
    let day_horizon = vec3<f32>(0.64, 0.80, 0.97);
    let night_zenith = vec3<f32>(0.008, 0.015, 0.045);
    let day_zenith = vec3<f32>(0.10, 0.31, 0.69);
    let horizon = mix(night_horizon, day_horizon, daylight);
    let zenith = mix(night_zenith, day_zenith, daylight);
    var color = mix(horizon, zenith, sky_height);

    let sun_dot = dot(ray, sun_dir);
    let sun_glow = exp(-(1.0 - sun_dot) * 90.0) * daylight;
    let sun_disc = smoothstep(0.99955, 0.99982, sun_dot) * daylight;
    color = mix(color, vec3<f32>(1.0, 0.57, 0.27), sun_glow * 0.48);
    color = mix(color, vec3<f32>(1.0, 0.91, 0.69), sun_disc);

    let moon_dir = -sun_dir;
    let moon_dot = dot(ray, moon_dir);
    let moon_glow = exp(-(1.0 - moon_dot) * 105.0) * (1.0 - daylight);
    let moon_disc = smoothstep(0.99962, 0.99986, moon_dot) * (1.0 - daylight);
    color = mix(color, vec3<f32>(0.30, 0.39, 0.58), moon_glow * 0.42);
    color = mix(color, vec3<f32>(0.76, 0.84, 1.0), moon_disc);

    // Stars are sampled from world-space directions, so camera turns do not move them.
    let longitude = atan2(ray.z, ray.x);
    let latitude = asin(clamp(ray.y, -1.0, 1.0));
    let cell = floor(vec2<f32>(longitude * 240.0, latitude * 120.0));
    let star_hash = hash_cell(cell);
    let twinkle = 0.84 + 0.16 * sin(time * 0.8 + star_hash * 40.0);
    let stars = step(0.9968, star_hash) * (1.0 - daylight) * smoothstep(-0.03, 0.48, ray.y);
    color += vec3<f32>(0.62, 0.74, 1.0) * stars * twinkle;

    return vec4<f32>(color, 1.0);
}
