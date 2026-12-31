//! Rune-primitive fallback scene for headless snapshots and platforms without GPU shaders.

use std::f32::consts::PI;

use less_ui::spacing;
use rune::{Color, El, col, el, row};

use super::BackdropColors;
use super::background_trees::trees;

const CLOUD_BLOCK: f32 = 18.0;

/// `(x_fraction, y_fraction, width_blocks, height_blocks)` flat blocky cloud slabs.
const CLOUDS: &[(f32, f32, f32, f32)] = &[
    (0.50, 0.15, 5.0, 1.0),
    (0.60, 0.19, 3.0, 1.0),
    (0.72, 0.24, 4.0, 1.0),
    (0.10, 0.30, 4.0, 1.0),
    (0.21, 0.335, 2.0, 1.0),
    (0.44, 0.39, 3.0, 1.0),
    (0.78, 0.44, 4.0, 1.0),
];

const STARS: &[(f32, f32, f32)] = &[
    (0.09, 0.10, 3.0),
    (0.22, 0.18, 4.0),
    (0.38, 0.08, 3.0),
    (0.51, 0.14, 3.0),
    (0.66, 0.07, 4.0),
    (0.86, 0.13, 3.0),
    (0.31, 0.28, 3.0),
    (0.58, 0.31, 3.0),
];

/// `(width weight, height fraction)` stepped voxel columns, back to front.
const FAR: &[(f32, f32)] = &[
    (0.8, 0.20), (0.6, 0.26), (0.9, 0.22), (0.5, 0.29), (0.8, 0.24), (0.7, 0.19),
    (0.9, 0.23), (0.6, 0.30), (0.8, 0.25), (0.5, 0.18), (0.9, 0.24), (0.7, 0.28),
    (0.6, 0.22), (0.8, 0.16), (0.7, 0.23),
];
const MID: &[(f32, f32)] = &[
    (0.7, 0.11), (0.8, 0.16), (0.6, 0.13), (0.9, 0.19), (0.7, 0.15), (0.6, 0.09),
    (0.8, 0.14), (0.7, 0.20), (0.9, 0.16), (0.6, 0.11), (0.8, 0.15), (0.7, 0.18),
    (0.6, 0.12), (0.9, 0.08), (0.7, 0.13),
];
const NEAR: &[(f32, f32)] = &[
    (0.8, 0.05), (0.6, 0.09), (0.9, 0.07), (0.7, 0.12), (0.8, 0.08), (0.6, 0.04),
    (0.9, 0.10), (0.7, 0.14), (0.8, 0.09), (0.6, 0.06), (0.9, 0.11), (0.7, 0.13),
    (0.6, 0.07), (0.8, 0.04), (0.7, 0.08),
];
/// `(terrain column index, tree height in blocks)` for each tree layer.
const MID_TREES: &[(usize, f32)] = &[(1, 5.0), (4, 4.0), (8, 5.0), (11, 6.0)];
const NEAR_TREES: &[(usize, f32)] = &[(3, 6.0), (7, 5.0), (11, 6.0)];

pub(super) fn fallback(c: &BackdropColors) -> El {
    let mut root = el()
        .key("onboarding-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(c.sky_top)
        .linear_gradient(
            PI,
            &[(0.0, c.sky_top), (0.58, c.sky_horizon), (1.0, c.terrain_far)],
        )
        .a11y_hidden()
        .inert();
    root = root.child(glow(c)).child(sun(c));
    if c.sparkle.a > 0.0 {
        for &(x, y, size) in STARS {
            root = root.child(
                el().left_frac(x).top_frac(y).size(size, size).fill(c.sparkle).a11y_hidden(),
            );
        }
    }
    for &(x, y, w, h) in CLOUDS {
        root = root.child(
            el().left_frac(x)
                .top_frac(y)
                .w(w * CLOUD_BLOCK)
                .h(h * CLOUD_BLOCK)
                .fill(c.cloud)
                .gradient(c.cloud, c.cloud_shade)
                .a11y_hidden(),
        );
    }
    root.child(terrain(c, FAR, c.terrain_far))
        .child(terrain(c, MID, c.terrain_mid))
        .child(trees(c, MID, MID_TREES, c.terrain_mid))
        .child(terrain(c, NEAR, c.terrain_near))
        .child(trees(c, NEAR, NEAR_TREES, c.terrain_near))
}

fn glow(c: &BackdropColors) -> El {
    el().left_frac(0.0)
        .top_frac(0.0)
        .w_full()
        .h_full()
        .radial_gradient(
            [0.76, 0.24],
            [460.0, 400.0],
            &[
                (0.0, c.glow.alpha(0.42)),
                (0.40, c.glow.alpha(0.16)),
                (1.0, c.glow.alpha(0.0)),
            ],
        )
        .a11y_hidden()
}

fn sun(c: &BackdropColors) -> El {
    el().left_frac(0.725)
        .top_frac(0.205)
        .size(58.0, 58.0)
        .center()
        .fill(c.glow.alpha(0.30))
        .a11y_hidden()
        .child(
            el().size(40.0, 40.0)
                .fill(c.glow.mix(Color::WHITE, 0.25))
                .a11y_hidden(),
        )
}

fn terrain(c: &BackdropColors, cols: &[(f32, f32)], base: Color) -> El {
    let mut layer = row().absolute(0.0, 0.0).w_full().h_full().items_end().a11y_hidden();
    for (i, &(weight, height)) in cols.iter().enumerate() {
        let shade = if i % 2 == 0 { 0.0 } else { 0.07 };
        let fill = base.mix(c.terrain_near, shade);
        layer = layer.child(
            col().grow(weight)
                .h_frac(height)
                .fill(fill)
                .gradient(fill.mix(c.rim, 0.10), fill.mix(Color::BLACK, 0.22))
                .a11y_hidden()
                .child(
                    el().w_full()
                        .h(spacing::S1)
                        .fill(fill.mix(c.rim, 0.55))
                        .a11y_hidden(),
                ),
        );
    }
    layer
}
