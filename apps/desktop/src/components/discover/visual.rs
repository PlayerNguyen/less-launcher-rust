//! Cover and icon image elements for Discovery cards and list rows.

use less_discovery::{ResourceProject, loader_from_id};
use less_ui::{Icon, Palette, icon_tile, radius};
use rune::{Color, El, SurfaceFit, el};
use super::media;
use crate::state::LessState;

/// Chooses the accent hue for a resource project.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `project` - Resource project being rendered.
/// # Returns
/// A loader color based on the first supported loader or the app accent.
/// # Examples
/// ```rust,ignore
/// let _ = project_hue(p, project);
/// ```
pub(super) fn project_hue(p: &Palette, project: &ResourceProject) -> Color {
    project
        .loaders()
        .first()
        .and_then(|id| loader_from_id(id))
        .map(|loader| p.loader_color(loader))
        .unwrap_or(p.accent_bright)
}

/// Renders a project cover image with fallback and loading states.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `project` - Resource project being rendered.
/// * `hue` - Accent hue derived from the project.
/// * `height` - Element height in points.
/// # Returns
/// An image or gradient placeholder element.
/// # Examples
/// ```rust,ignore
/// let _ = cover(s, p, project, hue, height);
/// ```
pub(super) fn cover(
    s: &LessState,
    p: &Palette,
    project: &ResourceProject,
    hue: Color,
    height: f32,
) -> El {
    let Some(url) = project.cover_url.as_deref().filter(|url| !url.is_empty()) else {
        return fallback_cover(p, hue, height, project);
    };
    let Some(image) = media::cover_image(s, url) else {
        return fallback_cover(p, hue, height, project);
    };
    if image.size().is_some() {
        return el()
            .key(format!("discover-cover-image-{}", project.id))
            .w_full()
            .h(height)
            .fill(p.raised)
            .pixels_fit(image.pixels(), SurfaceFit::Fill)
            .a11y_hidden();
    }
    if image.is_ready() {
        return fallback_cover(p, hue, height, project);
    }
    el().key(format!("discover-cover-loading-{}", project.id))
        .w_full()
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

/// Renders the gradient placeholder used when no cover image is available.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `hue` - Accent hue derived from the project.
/// * `height` - Element height in points.
/// * `project` - Resource project being rendered.
/// # Returns
/// A colored gradient rectangle element.
/// # Examples
/// ```rust,ignore
/// let _ = fallback_cover(p, hue, height, project);
/// ```
fn fallback_cover(p: &Palette, hue: Color, height: f32, project: &ResourceProject) -> El {
    el().key(format!("discover-cover-fallback-{}", project.id))
        .w_full()
        .h(height)
        .gradient(hue.alpha(0.34), p.raised)
        .a11y_hidden()
}

/// Renders a project icon image with fallback and loading states.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `project` - Resource project being rendered.
/// * `hue` - Accent hue derived from the project.
/// * `size` - Element size in points.
/// # Returns
/// An image tile or package icon tile element.
/// # Examples
/// ```rust,ignore
/// let _ = icon(s, p, project, hue, size);
/// ```
pub(super) fn icon(
    s: &LessState,
    p: &Palette,
    project: &ResourceProject,
    hue: Color,
    size: f32,
) -> El {
    let fallback = || icon_tile(p, Icon::Package, size, size * 0.45, hue);
    let Some(url) = project.icon_url.as_deref().filter(|url| !url.is_empty()) else {
        return fallback();
    };
    let Some(image) = media::icon_image(s, url) else {
        return fallback();
    };
    if image.size().is_some() {
        return el()
            .key(format!("discover-icon-image-{}", project.id))
            .size(size, size)
            .radius(radius::LG)
            .clip_rounded(radius::LG)
            .fill(p.raised)
            .pixels_fit(image.pixels(), SurfaceFit::Fill)
            .a11y_hidden();
    }
    if image.is_ready() {
        return fallback();
    }
    el().key(format!("discover-icon-loading-{}", project.id))
        .size(size, size)
        .radius(radius::LG)
        .clip_rounded(radius::LG)
        .fill(p.raised)
        .child(
            el().absolute(0.0, 0.0)
                .size(size, size)
                .pixels_fit(image.pixels(), SurfaceFit::Fill)
                .a11y_hidden(),
        )
}
