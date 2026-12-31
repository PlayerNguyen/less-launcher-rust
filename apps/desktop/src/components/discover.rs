//! Discovery view: provider-aware resource search with filters, cards and pagination.

mod body;
mod cards;
mod controls;
mod footer;
mod list;
mod media;
mod meta;
mod pagination;
mod selects;
mod skeleton;
mod tags;
mod visual;

use less_i18n::{self as i18n, Key};
use less_ui::{Palette, section_header, spacing};
use rune::{El, col, row};

use crate::state::LessState;

const COMPACT_HEADER_BREAKPOINT: f32 = 1200.0;

/// Renders the Discovery view with header controls, filters and results.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `window_width` - Window width in points.
/// * `overlays` - Overlay element list that receives any open dropdown menus.
/// # Returns
/// The root view element with select overlays left in the overlay list.
/// # Examples
/// ```rust,ignore
/// let _ = view(s, p, window_width, overlays);
/// ```
pub fn view(s: &LessState, p: &Palette, window_width: f32, overlays: &mut Vec<El>) -> El {
    let lang = s.lang;
    let subtitle = match s.selected_instance() {
        Some(instance) => {
            let loader = i18n::loader_label(lang, instance.loader);
            i18n::tf(
                lang,
                Key::DiscoverSubtitle,
                &[
                    ("name", &instance.name),
                    ("version", &instance.version),
                    ("loader", loader),
                ],
            )
        }
        None => i18n::tr(lang, Key::DiscoverNoInstance).to_string(),
    };
    let title = section_header(p, i18n::tr(lang, Key::DiscoverTitle), &subtitle);
    let header = if window_width < COMPACT_HEADER_BREAKPOINT {
        col()
            .w_full()
            .gap(spacing::S4)
            .child(title)
            .child(
                row()
                    .w_full()
                    .items_end()
                    .justify_between()
                    .gap(spacing::S3)
                    .child(controls::search(s, p, 380.0))
                    .child(selects::provider_select(s, p, overlays)),
            )
    } else {
        row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(spacing::S4)
            .child(title)
            .child(
                row()
                    .center_y()
                    .gap(spacing::S3)
                    .child(controls::search(s, p, 290.0))
                    .child(selects::provider_select(s, p, overlays)),
            )
    };
    col()
        .key("view-discover")
        .w_full()
        .gap(spacing::S5)
        .child(header)
        .child(controls::toolbar(s, p, overlays))
        .child(body::body(s, p, window_width))
}
