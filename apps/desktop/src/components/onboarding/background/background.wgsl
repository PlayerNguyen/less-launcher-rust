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

fn terrain_top(column: f32, base: f32, amplitude: f32, seed: f32) -> f32 {
    return base - ridge(column, seed) * amplitude;
}

fn terrain_mask(
    uv: vec2<f32>,
    aspect: f32,
    cell: f32,
    base: f32,
    amplitude: f32,
    seed: f32,
) -> vec4<f32> {
    let column = floor((uv.x * aspect) / cell);
    let top = terrain_top(column, base, amplitude, seed);
    let inside = step(top, uv.y);
    let cap = inside * step(uv.y, top + cell);
    let shade = hash21(vec2<f32>(column, seed + 3.0));
    let row = floor((uv.y - top) / cell);
    let face = hash21(
        vec2<f32>(column * 1.7, row * 2.3) + vec2<f32>(seed, seed + 9.0),
    );
    return vec4<f32>(inside, cap, shade, face);
}

fn tree_mask(
    q: vec2<f32>,
    cell: f32,
    base: f32,
    amplitude: f32,
    seed: f32,
) -> vec4<f32> {
    let column = floor(q.x / cell);
    let block_x = q.x / cell;
    var trunk = 0.0;
    var leaf = 0.0;
    var leaf_shade = 0.0;
    var lit = 0.0;
    for (var i: i32 = -1; i <= 1; i = i + 1) {
        let root = column + f32(i);
        let rnd = hash21(vec2<f32>(root, seed + 17.0));
        let present = step(0.66, rnd);
        let height = 4.0 + floor(hash21(vec2<f32>(root, seed + 31.0)) * 3.0);
        let ground = terrain_top(root, base, amplitude, seed);
        let top = ground - height * cell;
        let dx = block_x - (root + 0.5);
        let row = floor((q.y - top) / cell);
        let in_canopy = step(0.0, row) * step(row, 2.0);
        let half = select(1.55, 0.55, row < 0.5);
        let canopy = present * in_canopy * step(abs(dx), half);
        let trunk_part = present * step(abs(dx), 0.26)
            * step(top + 2.0 * cell, q.y)
            * step(q.y, ground + 0.25 * cell);
        if (canopy > leaf) {
            leaf = canopy;
        }
        if (trunk_part > trunk) {
            trunk = trunk_part;
        }
        let block_shade = hash21(
            vec2<f32>(floor(block_x * 2.0), floor((q.y - top) / (cell * 0.5)))
                + vec2<f32>(root, seed + 5.0),
        );
        leaf_shade = max(leaf_shade, block_shade * canopy);
        lit = max(lit, step(0.0, dx) * canopy);
    }
    return vec4<f32>(trunk, leaf, leaf_shade, lit);
}

fn overlay_trees(
    col: vec3<f32>,
    tree: vec4<f32>,
    layer: vec3<f32>,
    rim_col: vec3<f32>,
    night: f32,
    lit_x: f32,
) -> vec3<f32> {
    let trunk_col = layer * 0.55;
    let leaf_base = mix(layer, rim_col, 0.14);
    let leaf_col = leaf_base * (0.84 + tree.z * 0.24) * (0.92 + lit_x * 0.18);
    let leaf_lit = mix(leaf_col, rim_col, tree.w * (0.18 + night * 0.16));
    return mix(mix(col, trunk_col, tree.x), leaf_lit, tree.y);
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
    let night = clamp(u_rune.params[10].x, 0.0, 1.0);

    let aspect = max(u_rune.size.x / max(u_rune.size.y, 1.0), 0.05);
    let uv = in.uv;
    let q = vec2<f32>(uv.x * aspect, uv.y);
    let time = u_rune.time;
    let lit_x = smoothstep(0.05, 0.95, uv.x);

    // Sky gradient with layered horizon haze.
    var col = mix(sky_top, sky_horizon, smoothstep(0.02, 0.76, uv.y));
    let haze = smoothstep(0.50, 0.78, uv.y) * (1.0 - smoothstep(0.84, 1.0, uv.y));
    col = mix(col, sky_horizon, haze * mix(0.20, 0.10, night));

    // Sun by day, cooler moon by night, with a soft shader-pack halo and rays.
    let sun_pos = vec2<f32>(aspect * mix(0.76, 0.68, night), mix(0.24, 0.19, night));
    let dist = length(q - sun_pos);
    let pulse = 0.94 + 0.06 * sin(time * 0.7);
    let halo = clamp(1.0 - dist / mix(0.50, 0.44, night), 0.0, 1.0);
    let angle = atan2(q.y - sun_pos.y, q.x - sun_pos.x);
    let rays = 0.76 + 0.24 * sin(angle * 10.0 + time * 0.22) * sin(angle * 3.0 - time * 0.11);
    col = mix(col, glow, pow(halo, 2.2) * mix(0.34, 0.30, night) * pulse * rays);
    let core = clamp(1.0 - dist / mix(0.26, 0.21, night), 0.0, 1.0);
    col += glow * pow(core, 2.4) * mix(0.08, 0.14, night) * pulse;
    let band = max(1.0 - abs(uv.y - 0.66) * 4.2, 0.0);
    col = mix(col, glow, band * band * mix(0.10, 0.14, night));
    let ds = abs(q - sun_pos);
    let sun_edge = max(ds.x, ds.y);
    col = mix(col, glow, step(sun_edge, mix(0.056, 0.044, night)) * 0.22);
    let sun_core = mix(glow, vec3<f32>(1.0, 1.0, 1.0), mix(0.35, 0.55, night));
    col = mix(col, sun_core, step(sun_edge, mix(0.038, 0.030, night)) * mix(0.92, 0.86, night));

    // Blocky pixel stars twinkle brighter at night (transparent in light themes).
    let star_cell = 0.052;
    let star_id = floor(q / star_cell);
    let star_local = fract(q / star_cell);
    let star_rnd = hash21(star_id + vec2<f32>(7.0, 13.0));
    let star_box = step(star_local.x, 0.22) * step(star_local.y, 0.22);
    let star = step(0.94, star_rnd) * star_box * step(uv.y, 0.46);
    let twinkle = 0.55 + 0.45 * sin(time * 1.6 + star_rnd * 28.0);
    col = mix(col, sparkle.rgb, star * sparkle.a * twinkle * mix(0.35, 1.0, night));

    // Two slowly drifting flat cloud decks lit by the sun/moon.
    let a = cloud_layer(q, time, vec2<f32>(0.105, 0.030), 0.004, 0.0, 4.0, 9.0);
    let b = cloud_layer(q, time, vec2<f32>(0.150, 0.036), 0.006, 2.3, 3.0, 8.0);
    let cloud_cover = clamp(a.x * 0.70 + b.x * 0.50, 0.0, 1.0);
    let shade_amt = clamp(a.x * a.y + b.x * b.y * 0.7, 0.0, 1.0);
    let cloud_tint = mix(cloud.rgb, cloud_shade.rgb, shade_amt * 0.7);
    let cloud_lit = mix(cloud_tint, glow, cloud_cover * mix(0.12, 0.22, night) * pulse * lit_x);
    col = mix(col, cloud_lit, cloud_cover * cloud.a * mix(0.96, 0.82, night));

    // Far voxel ridge with atmospheric haze.
    let far = terrain_mask(uv, aspect, 0.030, 0.80, 0.20, 3.0);
    let far_tex = 0.90 + far.z * 0.14 + far.w * 0.06;
    let far_base = mix(terrain_far, sky_horizon, 0.24 * (1.0 - night * 0.45));
    let far_lit = far_base * far_tex * mix(0.92, 1.06, lit_x * 0.6);
    let far_cap = mix(terrain_far * 1.10, rim, 0.42 + night * 0.22);
    col = mix(col, mix(far_lit, far_cap, far.y * 0.60), far.x);

    // Mid ridge, lit block caps, face texture and rounded oak-style voxel trees.
    let mid = terrain_mask(uv, aspect, 0.038, 0.90, 0.22, 11.0);
    let mid_tex = 0.88 + mid.z * 0.16 + mid.w * 0.08;
    let mid_body = mix(terrain_mid, terrain_near, smoothstep(0.76, 1.0, uv.y) * 0.52);
    let mid_lit = mid_body * mid_tex * mix(0.86, 0.98, lit_x) * mix(1.02, 0.94, night);
    let mid_cap = mix(mid_body * 1.12, rim, 0.48 + night * 0.24) * (0.92 + 0.16 * lit_x);
    col = mix(col, mix(mid_lit, mid_cap, mid.y * 0.56), mid.x);
    let mid_tree = tree_mask(q, 0.038, 0.90, 0.22, 11.0);
    col = overlay_trees(col, mid_tree, terrain_mid, rim, night, lit_x);

    // Near ridge fills the foreground to the bottom edge with its own trees.
    let near = terrain_mask(uv, aspect, 0.046, 1.01, 0.20, 23.0);
    let near_tex = 0.88 + near.z * 0.14 + near.w * 0.09;
    let near_body = mix(terrain_near, terrain_near * 0.58, smoothstep(0.82, 1.0, uv.y));
    let near_lit = near_body * near_tex * mix(0.84, 0.98, lit_x) * mix(1.0, 0.92, night);
    let near_cap = mix(near_body * 1.14, rim, 0.42 + night * 0.24) * (0.90 + 0.18 * lit_x);
    col = mix(col, mix(near_lit, near_cap, near.y * 0.54), near.x);
    let near_tree = tree_mask(q, 0.046, 1.01, 0.20, 23.0);
    col = overlay_trees(col, near_tree, terrain_near, rim, night, lit_x);

    // Foreground ground strip anchors the scene.
    let front = terrain_mask(uv, aspect, 0.060, 1.10, 0.18, 37.0);
    let front_body = terrain_near * 0.50 * (0.90 + front.z * 0.14 + front.w * 0.08);
    let front_cap = mix(terrain_near * 0.66, rim, 0.34 + night * 0.20);
    col = mix(col, mix(front_body, front_cap, front.y * 0.45), front.x);

    // Shader-pack vignette and output conversion from linear palette colours.
    let vig = smoothstep(
        0.42,
        1.08,
        length((uv - vec2<f32>(0.44, 0.44)) * vec2<f32>(1.10, 1.22)),
    );
    col = col * (1.0 - vig * mix(0.26, 0.34, night));

    let srgb = rune_linear_to_srgb(clamp(col, vec3<f32>(0.0, 0.0, 0.0), vec3<f32>(1.0, 1.0, 1.0)));
    return rune_from_srgb(vec4<f32>(srgb, 1.0));
}
