//! Portal frame: hairline border, pulsing conic edge, obsidian glass surface.

use less_ui::{Palette, control, motion, radius, spacing};
use rune::{El, LoopSpec, Tx, el, row};

use super::pixels;
use super::style::PlayTone;
use crate::state::LessState;

const PULSE_PERIOD: f64 = 3.4;
const RING_WIDTH: f32 = 1.5;

/// Builds the button frame with hairline border, optional pulsing ring, pixel dust and inner surface.
///
/// # Arguments
///
/// * `p` - Resolved theme palette used for focus and border accents.
/// * `tone` - Visual tone describing colors, ring stops and optional effects.
/// * `label` - Accessible label for the button.
/// * `content` - Inner content element rendered on top of the surface.
///
/// # Returns
///
/// The complete interactive play button element wired to the launch handler.
///
/// # Examples
///
/// ```rust,ignore
/// let button = play_frame(&palette, &tone, "Play", content);
/// ```
pub(super) fn play_frame(
    p: &Palette,
    tone: &PlayTone,
    label: &str,
    content: El,
) -> El {
    let inner_radius = radius::LG - RING_WIDTH;
    let mut root = row()
        .key("play-btn")
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .h(control::BUTTON_LG)
        .padding(RING_WIDTH)
        .radius(radius::LG)
        .shadow(4.0, 22.0, tone.glow)
        .shadow_outside()
        .hover_group()
        .hover_scale(1.015)
        .hover_brightness(1.08)
        .motion(motion::SNAPPY)
        .on_press(|s: &mut LessState, tx: &mut Tx| s.handle_launch(tx))
        .press_scale(0.97);
    if let Some(pixels) = pixels::pixel_dust(tone) {
        root = root.child(pixels);
    }
    root = root.child(
        el().key("play-hairline")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(radius::LG)
            .border(control::BORDER, tone.border)
            .group_border(tone.border_hover)
            .focus_border(p.accent_bright)
            .a11y_hidden(),
    );
    if let Some(stops) = tone.ring {
        let mut ring = el()
            .key("play-pulse")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(radius::LG)
            .conic_gradient([0.5, 0.5], 0.0, stops)
            .group_opacity(tone.ring_rest_opacity, 1.0)
            .a11y_hidden();
        if tone.pulse {
            ring = ring.looping(LoopSpec::conic_angle(PULSE_PERIOD));
        }
        root = root.child(ring);
    }
    let mut surface = row()
        .h(control::BUTTON_LG - 2.0 * RING_WIDTH)
        .px(spacing::S5)
        .center_y()
        .radius(inner_radius)
        .clip_rounded(inner_radius)
        .gradient(tone.surface_top, tone.surface_bottom);
    if let Some(tint) = tone.tint {
        surface = surface.child(
            el().absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .fill(tint)
                .a11y_hidden(),
        );
    }
    surface = surface
        .child(
            el().absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .fill(tone.hover_tint)
                .group_opacity(0.0, 1.0)
                .a11y_hidden(),
        )
        .child(content);
    root = root.child(surface);
    root
}
