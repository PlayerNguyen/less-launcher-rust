//! Image helpers for the Discovery detail gallery.

use less_discovery::ResourceProject;
use less_ui::Palette;
use rune::{Color, El, SurfaceFit, el};

use super::super::media;
use crate::state::LessState;

/// Collects the non-empty gallery image URLs for a resource project.
/// # Arguments
/// * `project` - Resource project being displayed.
/// # Returns
/// The gallery URLs, falling back to the cover URL when the gallery is empty.
/// # Examples
/// ```rust,ignore
/// let _ = image_urls(project);
/// ```
pub(super) fn image_urls(project: &ResourceProject) -> Vec<&str> {
    let mut urls: Vec<&str> = project
        .gallery_urls
        .iter()
        .map(String::as_str)
        .filter(|url| !url.trim().is_empty())
        .collect();
    if urls.is_empty() {
        if let Some(url) = project
            .cover_url
            .as_deref()
            .filter(|url| !url.trim().is_empty())
        {
            urls.push(url);
        }
    }
    urls
}

/// Builds an image element that fills the requested height with a loading placeholder.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `hue` - Accent hue used for the loading and fallback gradients.
/// * `url` - Image URL to render.
/// * `height` - Element height in points.
/// # Returns
/// An image or gradient fallback element.
/// # Examples
/// ```rust,ignore
/// let _ = image_el(s, p, hue, url, 200.0);
/// ```
pub(super) fn image_el(s: &LessState, p: &Palette, hue: Color, url: &str, height: f32) -> El {
    let Some(image) = media::gallery_image(s, url) else {
        return fallback(hue, p, height);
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
        return fallback(hue, p, height);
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

/// Builds the fallback gradient used when a gallery image is unavailable.
/// # Arguments
/// * `hue` - Accent hue used for the gradient.
/// * `p` - Palette used to theme the output.
/// * `height` - Element height in points.
/// # Returns
/// A gradient placeholder element.
/// # Examples
/// ```rust,ignore
/// let _ = fallback(hue, p, 200.0);
/// ```
fn fallback(hue: Color, p: &Palette, height: f32) -> El {
    el().w_full()
        .h(height)
        .gradient(hue.alpha(0.34), p.raised)
        .a11y_hidden()
}
