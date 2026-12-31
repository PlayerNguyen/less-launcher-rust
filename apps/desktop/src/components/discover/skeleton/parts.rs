//! Shared blocks and single shimmer sweep for skeleton placeholders.

use less_ui::{Palette, radius};
use rune::{Color, Easing, El, LoopSpec, el};

const SHIMMER_PERIOD: f64 = 1.4;
const SHIMMER_BAND_WIDTH: f32 = 160.0;

/// Builds a rounded skeleton bar of fixed width and height.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `width` - Element width in points.
/// * `height` - Element height in points.
/// # Returns
/// A muted placeholder element.
/// # Examples
/// ```rust,ignore
/// let _ = bar(p, width, height);
/// ```
pub(super) fn bar(p: &Palette, width: f32, height: f32) -> El {
    el().w(width)
        .h(height)
        .radius(radius::FULL)
        .fill(p.raised)
        .a11y_hidden()
}

/// Builds a full-width rounded skeleton line.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `height` - Element height in points.
/// # Returns
/// A muted placeholder element.
/// # Examples
/// ```rust,ignore
/// let _ = bar_full(p, height);
/// ```
pub(super) fn bar_full(p: &Palette, height: f32) -> El {
    el().w_full()
        .h(height)
        .radius(radius::FULL)
        .fill(p.raised)
        .a11y_hidden()
}

/// Builds a rounded skeleton block of fixed size.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `width` - Element width in points.
/// * `height` - Element height in points.
/// * `corner` - Input value.
/// # Returns
/// A muted placeholder element.
/// # Examples
/// ```rust,ignore
/// let _ = block(p, width, height, corner);
/// ```
pub(super) fn block(p: &Palette, width: f32, height: f32, corner: f32) -> El {
    el().w(width)
        .h(height)
        .radius(corner)
        .fill(p.raised)
        .a11y_hidden()
}

/// Builds the single shared shimmer overlay for loading skeletons.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// # Returns
/// An absolute overlay element containing one animated highlight band.
/// # Examples
/// ```rust,ignore
/// let _ = shimmer_sweep(p);
/// ```
pub(crate) fn shimmer_sweep(p: &Palette) -> El {
    let highlight = p.text_strong.alpha(if p.is_dark { 0.09 } else { 0.07 });
    el().key("discover-skeleton-shimmer")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .clip_rounded(radius::R2XL)
        .inert()
        .a11y_hidden()
        .child(
            el().key("discover-skeleton-shimmer-band")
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
                    LoopSpec::slide(SHIMMER_PERIOD, [-1.0, 0.0], [6.0, 0.0])
                        .easing(Easing::LINEAR)
                        .fps(30.0)
                        .essential(true),
                )
                .a11y_hidden(),
        )
}
