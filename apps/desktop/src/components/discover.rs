//! Discovery view: provider-aware resource search with filters, cards and pagination.

mod body;
mod cards;
mod controls;
mod detail;
mod field;
mod footer;
mod installed_group;
mod installed_menu;
mod list;
mod media;
mod meta;
mod pagination;
mod relative_date;
mod selects;
mod skeleton;
mod tags;
mod visual;

#[cfg(test)]
mod test_relative_date;

use less_i18n::{self as i18n, Key};
use less_ui::{Palette, section_header, spacing};
use rune::{El, col, row};

use crate::state::LessState;

const COMPACT_HEADER_BREAKPOINT: f32 = 900.0;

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
    let sidebar = super::sidebar::sidebar_width(s.sidebar_compact);
    let content_width = (window_width - sidebar - 2.0 * spacing::S7).max(0.0);
    overlays.extend(installed_menu::overlay(s, p));
    if let Some(project) = s.discovery_detail.as_ref() {
        return detail::view(s, p, project, content_width);
    }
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
    let header = if content_width < COMPACT_HEADER_BREAKPOINT {
        let search_width = (content_width - selects::PROVIDER_TRIGGER_WIDTH - spacing::S3)
            .clamp(160.0, 380.0);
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
                    .flex_wrap()
                    .child(controls::search(s, p, search_width))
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
                    .flex_wrap()
                    .child(controls::search(s, p, 290.0))
                    .child(selects::provider_select(s, p, overlays)),
            )
    };
    col()
        .key("view-discover")
        .w_full()
        .min_w(0.0)
        .gap(spacing::S5)
        .child(header)
        .child(controls::toolbar(s, p, overlays))
        .child(body::body(s, p, content_width))
}
