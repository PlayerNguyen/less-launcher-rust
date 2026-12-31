//! Discovery search field and resource-type button group.

use less_discovery::ResourceType;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Palette, search_field, segment, segmented_bar, spacing};
use rune::{El, Tx, row, text};

use super::selects;
use crate::state::{DiscoveryViewMode, LessState};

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
    search_field(
        p,
        &s.discovery_query,
        "discover-search",
        i18n::tr(lang, Key::DiscoverSearchLabel),
        i18n::tr(lang, Key::DiscoverSearchPlaceholder),
        width,
        |s: &mut LessState| &mut s.discovery_query,
    )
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
            active,
            move |s: &mut LessState, tx: &mut Tx| s.set_discovery_type(resource_type, tx),
        ));
    }
    row()
        .key("discover-toolbar")
        .w_full()
        .center_y()
        .justify_between()
        .gap(spacing::S4)
        .child(segmented)
        .child(
            row()
                .center_y()
                .gap(spacing::S3)
                .child(view_toggle(s, p))
                .child(selects::sort_select(s, p, overlays)),
        )
}

/// Renders the Grid/List view mode segmented toggle.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// # Returns
/// A segmented control bar for switching view modes.
/// # Examples
/// ```rust,ignore
/// let _ = view_toggle(s, p);
/// ```
fn view_toggle(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let mut bar = segmented_bar(p);
    for mode in [DiscoveryViewMode::Grid, DiscoveryViewMode::List] {
        let active = s.discovery_view == mode;
        let label = match mode {
            DiscoveryViewMode::Grid => i18n::tr(lang, Key::DiscoverViewGrid),
            DiscoveryViewMode::List => i18n::tr(lang, Key::DiscoverViewList),
        };
        bar = bar.child(option_segment(
            p,
            format!("discover-view-{}", mode.code()),
            label,
            active,
            move |s: &mut LessState, tx: &mut Tx| {
                s.set_discovery_view(mode);
                s.arm_timers(tx);
            },
        ));
    }
    bar
}

/// Builds one segmented option button with shared label styling.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `key` - Stable element key.
/// * `label` - Visible label text.
/// * `active` - Whether the control is selected.
/// * `on_press` - Press callback invoked with the launcher state and transaction.
/// # Returns
/// A clickable segment element.
/// # Examples
/// ```rust,ignore
/// let _ = option_segment(p, key, label, active, on_press);
/// ```
fn option_segment(
    p: &Palette,
    key: String,
    label: &'static str,
    active: bool,
    on_press: impl Fn(&mut LessState, &mut Tx) + 'static,
) -> El {
    segment(
        p,
        key,
        label,
        active,
        text(label)
            .font(text_style::SM_MED)
            .color(if active { p.text_strong } else { p.muted })
            .a11y_hidden(),
        on_press,
    )
}

mod labels;
pub(super) use labels::{sort_label, type_label};
