//! Gallery banner and thumbnail strip for the Discovery detail view.

use less_discovery::ResourceProject;
use less_i18n::{self as i18n, Key};
use less_ui::{Palette, control, motion, radius, spacing};
use rune::{Color, El, Tx, el, row};

use super::banner::image as banner_image;
use super::image::{image_el, image_urls};
use crate::state::LessState;

/// Renders the active gallery image as the detail hero banner.
/// # Arguments
/// * `s` - Current launcher state providing the active image index.
/// * `p` - Palette used to theme the output.
/// * `project` - Resource project being displayed.
/// * `hue` - Accent hue derived from the project.
/// * `width` - Available main card width in points.
/// # Returns
/// A rounded-top 16:9 banner element showing the active image.
/// # Examples
/// ```rust,ignore
/// let _ = banner(s, p, project, hue, width);
/// ```
pub(super) fn banner(
    s: &LessState,
    p: &Palette,
    project: &ResourceProject,
    hue: Color,
    width: f32,
) -> El {
    let urls = image_urls(project);
    let active = s.discovery_detail_image.min(urls.len().saturating_sub(1));
    let height = (width * 9.0 / 16.0).max(1.0);
    banner_image(s, p, hue, urls.get(active).copied(), height)
        .key("discover-gallery-banner")
        .corners([radius::R2XL, radius::R2XL, 0.0, 0.0])
        .clip_corners([radius::R2XL, radius::R2XL, 0.0, 0.0])
}

/// Renders selectable thumbnails when a resource has multiple gallery images.
/// # Arguments
/// * `s` - Current launcher state providing the active image index.
/// * `p` - Palette used to theme the output.
/// * `project` - Resource project being displayed.
/// * `hue` - Accent hue derived from the project.
/// # Returns
/// A wrapped thumbnail strip, or `None` when there is only one image.
/// # Examples
/// ```rust,ignore
/// let _ = thumbnails(s, p, project, hue);
/// ```
pub(super) fn thumbnails(
    s: &LessState,
    p: &Palette,
    project: &ResourceProject,
    hue: Color,
) -> Option<El> {
    let urls = image_urls(project);
    if urls.len() < 2 {
        return None;
    }
    let lang = s.lang;
    let active = s.discovery_detail_image.min(urls.len() - 1);
    let total = urls.len().to_string();
    let mut strip = row()
        .key(format!("discover-gallery-{}", project.id))
        .w_full()
        .min_w(0.0)
        .gap(spacing::S2)
        .flex_wrap();
    for (index, url) in urls.iter().enumerate() {
        let selected = index == active;
        let position = (index + 1).to_string();
        let label = i18n::tf(
            lang,
            Key::DiscoverDetailImageLabel,
            &[("index", &position), ("total", &total)],
        );
        let thumb = el()
            .key(format!("discover-gallery-thumb-{}-{index}", project.id))
            .role("button")
            .label(label)
            .focusable(true)
            .size(96.0, 54.0)
            .shrink()
            .radius(radius::MD)
            .clip_rounded(radius::MD)
            .border(
                if selected { 2.0 } else { control::BORDER },
                if selected { p.accent_bright } else { p.line_soft },
            )
            .hover(p.card_hover)
            .motion(motion::SNAPPY)
            .on_press(move |s: &mut LessState, _tx: &mut Tx| {
                s.select_discovery_detail_image(index);
            })
            .child(image_el(s, p, hue, url, 54.0));
        strip = strip.child(thumb);
    }
    Some(strip)
}
