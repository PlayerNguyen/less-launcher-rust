// Procedural Minecraft-inspired shader-pack backdrop for the onboarding brand panel.
// Rune prepends the element-shader prelude (u_rune, rune_param, rune_linear_to_srgb, ...).

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q = q + vec2<f32>(dot(q, q + vec2<f32>(45.32, 45.32)));
    return fract(q.x * q.y);
}

fn ridge(column: f32, seed: f32) -> f32 {
    let coarse = hash21(vec2<f32>(floor(column / 3.0), seed));
    let fine = hash21(vec2<f32>(column, seed + 5.0));
    return coarse * 0.72 + fine * 0.28;
}

fn cloud_layer(
    q: vec2<f32>,
    time: f32,
    cell: vec2<f32>,
    speed: f32,
    offset: f32,
    row_min: f32,
    row_max: f32,
) -> vec2<f32> {
    let shifted = vec2<f32>(q.x + time * speed, q.y) / cell + vec2<f32>(offset, 0.0);
    let id = floor(shifted);
    let in_band = step(row_min, id.y) * step(id.y, row_max);
    let cluster = hash21(floor(id / vec2<f32>(4.0, 1.0)) + vec2<f32>(offset, 0.0));
    let fine = hash21(id + vec2<f32>(11.0, 3.0));
    let present = step(0.60, cluster * 0.76 + fine * 0.24);
    let bottom = step(0.62, fract(shifted.y));
    return vec2<f32>(in_band * present, bottom);
}

fn terrain_mask(
    uv: vec2<f32>,
    aspect: f32,
    cell: f32,
    base: f32,
    amplitude: f32,
    seed: f32,
) -> vec3<f32> {
    let column = floor((uv.x * aspect) / cell);
    let top = base - ridge(column, seed) * amplitude;
    let inside = step(top, uv.y);
    let cap = inside * step(uv.y, top + cell);
    let shade = hash21(vec2<f32>(column, seed + 3.0));
    return vec3<f32>(inside, cap, shade);
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let sky_top = u_rune.params[0].rgb;
    let sky_horizon = u_rune.params[1].rgb;
    let glow = u_rune.params[2].rgb;
    let terrain_far = u_rune.params[3].rgb;
    let terrain_mid = u_rune.params[4].rgb;
    let terrain_near = u_rune.params[5].rgb;
    let cloud = u_rune.params[6];
    let cloud_shade = u_rune.params[7];
    let rim = u_rune.params[8].rgb;
    let sparkle = u_rune.params[9];

    let aspect = max(u_rune.size.x / max(u_rune.size.y, 1.0), 0.05);
    let uv = in.uv;
    let q = vec2<f32>(uv.x * aspect, uv.y);
    let time = u_rune.time;

    // Sky gradient with a bright blocky horizon.
    var col = mix(sky_top, sky_horizon, smoothstep(0.05, 0.72, uv.y));

    // Square Minecraft-style sun with a soft shader-pack halo.
    let sun_pos = vec2<f32>(aspect * 0.76, 0.24);
    let dist = length(q - sun_pos);
    let pulse = 0.94 + 0.06 * sin(time * 0.7);
    let halo = clamp(1.0 - dist / 0.42, 0.0, 1.0);
    col = mix(col, glow, halo * halo * 0.30 * pulse);
    let core = clamp(1.0 - dist / 0.24, 0.0, 1.0);
    col = col + glow * core * core * 0.07 * pulse;
    let band = max(1.0 - abs(uv.y - 0.66) * 4.2, 0.0);
    col = mix(col, glow, band * band * 0.12);
    let ds = abs(q - sun_pos);
    let sun_edge = max(ds.x, ds.y);
    col = mix(col, glow, step(sun_edge, 0.056) * 0.22);
    let sun_core = mix(glow, vec3<f32>(1.0, 1.0, 1.0), 0.30);
    col = mix(col, sun_core, step(sun_edge, 0.038) * 0.92);

    // Blocky pixel stars in the upper sky (transparent in light themes).
    let star_cell = 0.052;
    let star_id = floor(q / star_cell);
    let star_local = fract(q / star_cell);
    let star_rnd = hash21(star_id + vec2<f32>(7.0, 13.0));
    let star_box = step(star_local.x, 0.22) * step(star_local.y, 0.22);
    let star = step(0.94, star_rnd) * star_box * step(uv.y, 0.46);
    col = mix(col, sparkle.rgb, star * sparkle.a);

    // Two slowly drifting flat cloud decks made from wide blocky cells.
    let a = cloud_layer(q, time, vec2<f32>(0.105, 0.030), 0.004, 0.0, 4.0, 9.0);
    let b = cloud_layer(q, time, vec2<f32>(0.150, 0.036), 0.006, 2.3, 3.0, 8.0);
    let cloud_cover = clamp(a.x * 0.70 + b.x * 0.50, 0.0, 1.0);
    let shade_amt = clamp(a.x * a.y + b.x * b.y * 0.7, 0.0, 1.0);
    let cloud_tint = mix(cloud.rgb, cloud_shade.rgb, shade_amt * 0.7);
    col = mix(col, cloud_tint, cloud_cover * cloud.a);

    // Stepped voxel terrain silhouettes, each with a bright block cap.
    let far = terrain_mask(uv, aspect, 0.032, 0.82, 0.16, 3.0);
    let far_tint = terrain_far * (0.94 + far.z * 0.12);
    col = mix(col, mix(far_tint, rim, far.y * 0.65), far.x);

    let mid = terrain_mask(uv, aspect, 0.038, 0.92, 0.17, 11.0);
    let mid_shaded = mix(terrain_mid, terrain_near, smoothstep(0.78, 1.0, uv.y) * 0.50);
    let mid_tint = mid_shaded * (0.93 + mid.z * 0.14);
    col = mix(col, mix(mid_tint, rim, mid.y * 0.58), mid.x);

    let near = terrain_mask(uv, aspect, 0.045, 1.04, 0.19, 23.0);
    let near_shaded = mix(terrain_near, terrain_near * 0.62, smoothstep(0.86, 1.0, uv.y));
    let near_tint = near_shaded * (0.94 + near.z * 0.12);
    col = mix(col, mix(near_tint, rim, near.y * 0.50), near.x);

    // Shader-pack vignette and output conversion from linear palette colours.
    let vig = smoothstep(
        0.42,
        1.08,
        length((uv - vec2<f32>(0.44, 0.44)) * vec2<f32>(1.10, 1.22)),
    );
    col = col * (1.0 - vig * 0.30);

    let srgb = rune_linear_to_srgb(clamp(col, vec3<f32>(0.0, 0.0, 0.0), vec3<f32>(1.0, 1.0, 1.0)));
    return rune_from_srgb(vec4<f32>(srgb, 1.0));
}
