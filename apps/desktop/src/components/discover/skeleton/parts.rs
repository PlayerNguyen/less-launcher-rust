//! Shared blocks and shimmer band for skeleton placeholders.

use less_ui::{Palette, radius};
use rune::{Color, Easing, El, LoopSpec, el};

const SHIMMER_PERIOD: f64 = 1.4;
const SHIMMER_BAND_WIDTH: f32 = 128.0;

pub(super) fn bar(p: &Palette, width: f32, height: f32) -> El {
    el().w(width)
        .h(height)
        .radius(radius::FULL)
        .fill(p.raised)
        .a11y_hidden()
}

pub(super) fn bar_full(p: &Palette, height: f32) -> El {
    el().w_full()
        .h(height)
        .radius(radius::FULL)
        .fill(p.raised)
        .a11y_hidden()
}

pub(super) fn block(p: &Palette, width: f32, height: f32, corner: f32) -> El {
    el().w(width)
        .h(height)
        .radius(corner)
        .fill(p.raised)
        .a11y_hidden()
}

pub(crate) fn shimmer_overlay(p: &Palette, key: String, corner: f32) -> El {
    let highlight = p.text_strong.alpha(if p.is_dark { 0.10 } else { 0.08 });
    el().key(format!("{key}-overlay"))
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .clip_rounded(corner)
        .inert()
        .a11y_hidden()
        .child(
            el().key(format!("{key}-band"))
                .absolute(0.0, 0.0)
                .w(SHIMMER_BAND_WIDTH)
                .h_full()
                .linear_gradient(
                    std::f32::consts::FRAC_PI_2,
                    [
                        (0.0, Color::TRANSPARENT),
                        (0.5, highlight),
                        (1.0, Color::TRANSPARENT),
                    ],
                )
                .looping(
                    LoopSpec::slide(SHIMMER_PERIOD, [-1.0, 0.0], [2.6, 0.0])
                        .easing(Easing::LINEAR)
                        .essential(true),
                )
                .a11y_hidden(),
        )
}
