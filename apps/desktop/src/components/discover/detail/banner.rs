//! 16:9 gallery banner image for the Discovery detail view.

use less_ui::Palette;
use rune::{Color, El, SurfaceFit, el};

use super::super::media;
use crate::state::LessState;

/// Builds the full-width 16:9 hero preview image with loading and fallback states.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `hue` - Accent hue used for loading and fallback gradients.
/// * `url` - Optional active gallery image URL.
/// * `height` - Banner height in points derived from the 16:9 width.
/// # Returns
/// A full-width image or gradient placeholder element at `height`.
/// # Examples
/// ```rust,ignore
/// let _ = image(s, p, hue, Some(url), height);
/// ```
pub(super) fn image(
    s: &LessState,
    p: &Palette,
    hue: Color,
    url: Option<&str>,
    height: f32,
) -> El {
    let fallback = || {
        el().w_full()
            .h(height)
            .gradient(hue.alpha(0.34), p.raised)
            .a11y_hidden()
    };
    let Some(url) = url else {
        return fallback();
    };
    let Some(image) = media::gallery_image(s, url) else {
        return fallback();
    };
    if image.size().is_some() {
        return el()
            .w_full()
            .h(height)
            .fill(p.raised)
            .pixels_fit(image.pixels(), SurfaceFit::Fill)
            .a11y_hidden();
    }
    if image.is_ready() {
        return fallback();
    }
    el().w_full()
        .h(height)
        .gradient(hue.alpha(0.18), p.raised)
        .child(
            el().absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .pixels_fit(image.pixels(), SurfaceFit::Fill)
                .a11y_hidden(),
        )
}
