//! Light blur overlay laid over the backdrop effect.

use rune::{El, el};

/// Soft Gaussian blur sigma in logical points.
pub(crate) const BLUR_SIGMA: f32 = 3.0;

/// Full-size filter layer that lightly blurs the backdrop beneath it.
pub(crate) fn blur_overlay() -> El {
    el().key("onboarding-backdrop-blur")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .backdrop_blur(BLUR_SIGMA)
        .a11y_hidden()
        .inert()
}
