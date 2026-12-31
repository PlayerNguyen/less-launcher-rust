//! Discovery search field and resource-type button group.

use less_discovery::ResourceType;
use less_i18n::{self as i18n, Key};
use less_ui::{Palette, search_field, segmented_bar, spacing};
use rune::{El, Tx, row};

use super::field::field_column;
use super::selects;
use crate::state::LessState;
use toggle::{option_segment, view_toggle};

mod labels;
mod toggle;
pub(super) use labels::{sort_label, type_label};

/// Renders the Discovery search input for the current query.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `width` - Element width in points.
/// # Returns
/// A styled search field element.
/// # Examples
/// ```rust,ignore
/// let _ = search(s, p, width);
/// ```
pub(super) fn search(s: &LessState, p: &Palette, width: f32) -> El {
    let lang = s.lang;
    let input = search_field(
        p,
        &s.discovery_query,
        "discover-search",
        i18n::tr(lang, Key::DiscoverSearchLabel),
        i18n::tr(lang, Key::DiscoverSearchPlaceholder),
        width,
        |s: &mut LessState| &mut s.discovery_query,
    );
    field_column(p, None, input)
}

/// Renders the resource type filters, view toggle and sort selector.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `overlays` - Overlay element list that receives any open dropdown menus.
/// # Returns
/// A toolbar row containing the filter and view controls.
/// # Examples
/// ```rust,ignore
/// let _ = toolbar(s, p, overlays);
/// ```
pub(super) fn toolbar(s: &LessState, p: &Palette, overlays: &mut Vec<El>) -> El {
    let lang = s.lang;
    let mut segmented = segmented_bar(p);
    for resource_type in ResourceType::ALL {
        let active = s.discovery_type == resource_type;
        let label = type_label(lang, resource_type);
        segmented = segmented.child(option_segment(
            p,
            format!("discover-type-{}", resource_type.code()),
            label,
            None,
            active,
            move |s: &mut LessState, tx: &mut Tx| s.set_discovery_type(resource_type, tx),
        ));
    }
    row()
        .key("discover-toolbar")
        .w_full()
        .min_w(0.0)
        .center_y()
        .justify_between()
        .gap(spacing::S4)
        .flex_wrap()
        .child(field_column(p, None, segmented))
        .child(
            row()
                .center_y()
                .gap(spacing::S3)
                .flex_wrap()
                .child(field_column(p, None, view_toggle(s, p)))
                .child(selects::sort_select(s, p, overlays)),
        )
}
