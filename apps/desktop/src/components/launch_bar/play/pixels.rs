//! Fast rising pixel blocks behind the launch button.

use rune::{Beat, Easing, El, LoopSpec, Sequence, el};

use super::style::PlayTone;

const RISE_A: &[Beat] = &[
    Beat::new(0.0).opacity(0.0).scale(0.6).translate(0.0, 12.0),
    Beat::new(0.1)
        .opacity(0.95)
        .scale(1.0)
        .translate(0.0, 7.0)
        .easing(Easing::EASE_OUT),
    Beat::new(0.55)
        .opacity(0.8)
        .scale(1.0)
        .translate(1.8, -30.0)
        .easing(Easing::LINEAR),
    Beat::new(1.05)
        .opacity(0.0)
        .scale(0.75)
        .translate(2.8, -54.0)
        .easing(Easing::LINEAR),
];

const RISE_B: &[Beat] = &[
    Beat::new(0.0).opacity(0.0).scale(0.65).translate(0.0, 13.0),
    Beat::new(0.12)
        .opacity(1.0)
        .scale(1.0)
        .translate(0.0, 8.0)
        .easing(Easing::EASE_OUT),
    Beat::new(0.7)
        .opacity(0.8)
        .scale(1.0)
        .translate(-2.5, -30.0)
        .easing(Easing::LINEAR),
    Beat::new(1.3)
        .opacity(0.0)
        .scale(0.7)
        .translate(-3.5, -56.0)
        .easing(Easing::LINEAR),
];

const RISE_C: &[Beat] = &[
    Beat::new(0.0).opacity(0.0).scale(0.7).translate(0.0, 11.0),
    Beat::new(0.09)
        .opacity(0.9)
        .scale(1.0)
        .translate(0.0, 6.0)
        .easing(Easing::EASE_OUT),
    Beat::new(0.5)
        .opacity(0.75)
        .scale(1.0)
        .translate(1.5, -26.0)
        .easing(Easing::LINEAR),
    Beat::new(1.0)
        .opacity(0.0)
        .scale(0.8)
        .translate(2.5, -50.0)
        .easing(Easing::LINEAR),
];

struct PixelSpec {
    x: f32,
    delay: f64,
    variant: u8,
    size: f32,
    color: usize,
}

const PIXELS: &[PixelSpec] = &[
    PixelSpec { x: 0.04, delay: 0.0, variant: 0, size: 3.0, color: 1 },
    PixelSpec { x: 0.11, delay: 0.55, variant: 1, size: 4.0, color: 0 },
    PixelSpec { x: 0.18, delay: 0.15, variant: 2, size: 3.0, color: 2 },
    PixelSpec { x: 0.24, delay: 0.9, variant: 0, size: 4.0, color: 1 },
    PixelSpec { x: 0.31, delay: 0.35, variant: 1, size: 3.0, color: 3 },
    PixelSpec { x: 0.38, delay: 0.7, variant: 2, size: 3.0, color: 0 },
    PixelSpec { x: 0.45, delay: 0.05, variant: 0, size: 4.0, color: 1 },
    PixelSpec { x: 0.52, delay: 1.05, variant: 1, size: 3.0, color: 2 },
    PixelSpec { x: 0.59, delay: 0.25, variant: 2, size: 4.0, color: 0 },
    PixelSpec { x: 0.66, delay: 0.8, variant: 0, size: 3.0, color: 1 },
    PixelSpec { x: 0.73, delay: 0.45, variant: 1, size: 3.0, color: 2 },
    PixelSpec { x: 0.8, delay: 1.15, variant: 2, size: 4.0, color: 0 },
    PixelSpec { x: 0.87, delay: 0.2, variant: 0, size: 3.0, color: 1 },
    PixelSpec { x: 0.93, delay: 0.65, variant: 1, size: 3.0, color: 3 },
    PixelSpec { x: 0.98, delay: 0.95, variant: 2, size: 3.0, color: 2 },
    PixelSpec { x: 0.08, delay: 0.8, variant: 2, size: 3.0, color: 0 },
    PixelSpec { x: 0.28, delay: 0.5, variant: 0, size: 4.0, color: 2 },
    PixelSpec { x: 0.55, delay: 0.3, variant: 1, size: 3.0, color: 1 },
    PixelSpec { x: 0.85, delay: 0.75, variant: 2, size: 3.0, color: 0 },
];

/// Builds the rising pixel block layer for the play button when the tone enables pixels.
///
/// # Arguments
///
/// * `tone` - Visual tone providing the pixel visibility flag, colors and rest opacity.
///
/// # Returns
///
/// `Some` layer element with looping pixel animations, or `None` when pixels are disabled.
///
/// # Examples
///
/// ```rust,ignore
/// if let Some(layer) = pixel_dust(&tone) {
///     root = root.child(layer);
/// }
/// ```
pub(super) fn pixel_dust(tone: &PlayTone) -> Option<El> {
    if !tone.pixels {
        return None;
    }
    let mut layer = el()
        .key("play-pixels")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .inert()
        .a11y_hidden();
    for (index, spec) in PIXELS.iter().enumerate() {
        let frames = match spec.variant {
            0 => RISE_A,
            1 => RISE_B,
            _ => RISE_C,
        };
        let sequence = Sequence::new(frames).delay(spec.delay).repeating();
        layer = layer.child(
            el()
                .key(format!("play-pixel-{index}"))
                .absolute_frac(spec.x, 0.9)
                .size(spec.size, spec.size)
                .fill(tone.pixel_colors[spec.color])
                .group_opacity(tone.pixel_rest_opacity, 1.0)
                .looping(LoopSpec::sequence(sequence))
                .a11y_hidden(),
        );
    }
    Some(layer)
}
