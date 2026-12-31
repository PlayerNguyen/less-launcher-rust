//! Provider and sort select boxes for the Discovery toolbar.

use less_discovery::{ResourceProvider, ResourceSort};
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{
    Palette, SelectOption, SelectSpec, select_overlays, select_trigger, spacing,
};
use rune::{El, Tx, col, text};

use super::controls::sort_label;
use crate::state::LessState;

/// Renders the resource provider select and its dropdown overlays.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `overlays` - Overlay element list that receives any open dropdown menus.
/// # Returns
/// A labeled select control column element.
/// # Examples
/// ```rust,ignore
/// let _ = provider_select(s, p, overlays);
/// ```
pub(super) fn provider_select(s: &LessState, p: &Palette, overlays: &mut Vec<El>) -> El {
    let lang = s.lang;
    let label = i18n::tr(lang, Key::DiscoverProviderLabel);
    let soon = i18n::tr(lang, Key::DiscoverComingSoon);
    let options: Vec<SelectOption> = ResourceProvider::ALL
        .iter()
        .map(|provider| {
            let option = SelectOption::new(provider.code(), provider.label());
            if provider.is_available() {
                option
            } else {
                option.with_tag(soon)
            }
        })
        .collect();
    let spec = SelectSpec::new(
        "discover-provider",
        "discover-provider-trigger",
        label,
        label,
        options,
        Some(s.discovery_provider.code().to_string()),
        s.discovery_provider_open,
    )
    .with_trigger_width(168.0)
    .with_menu_width(196.0);
    let trigger = select_trigger(p, &spec, |s: &mut LessState, tx: &mut Tx| {
        s.discovery_provider_open = !s.discovery_provider_open;
        s.discovery_sort_open = false;
        s.arm_timers(tx);
    });
    overlays.extend(select_overlays(
        p,
        &spec,
        |s: &mut LessState, tx: &mut Tx| {
            s.discovery_provider_open = false;
            s.arm_timers(tx);
        },
        |s: &mut LessState, value: &str, tx: &mut Tx| {
            if let Some(provider) = ResourceProvider::from_code(value) {
                s.set_discovery_provider(provider, tx);
            } else {
                s.discovery_provider_open = false;
            }
        },
    ));
    labeled_control(p, label, trigger)
}

/// Renders the sort order select and its dropdown overlays.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `overlays` - Overlay element list that receives any open dropdown menus.
/// # Returns
/// A labeled select control column element.
/// # Examples
/// ```rust,ignore
/// let _ = sort_select(s, p, overlays);
/// ```
pub(super) fn sort_select(s: &LessState, p: &Palette, overlays: &mut Vec<El>) -> El {
    let lang = s.lang;
    let label = i18n::tr(lang, Key::DiscoverSortLabel);
    let options: Vec<SelectOption> = ResourceSort::ALL
        .iter()
        .map(|sort| {
            SelectOption::new(sort.code(), sort_label(lang, *sort))
        })
        .collect();
    let spec = SelectSpec::new(
        "discover-sort",
        "discover-sort-trigger",
        label,
        label,
        options,
        Some(s.discovery_sort.code().to_string()),
        s.discovery_sort_open,
    )
    .with_trigger_width(186.0)
    .with_menu_width(196.0);
    let trigger = select_trigger(p, &spec, |s: &mut LessState, tx: &mut Tx| {
        s.discovery_sort_open = !s.discovery_sort_open;
        s.discovery_provider_open = false;
        s.arm_timers(tx);
    });
    overlays.extend(select_overlays(
        p,
        &spec,
        |s: &mut LessState, tx: &mut Tx| {
            s.discovery_sort_open = false;
            s.arm_timers(tx);
        },
        |s: &mut LessState, value: &str, tx: &mut Tx| {
            if let Some(sort) = ResourceSort::from_code(value) {
                s.set_discovery_sort(sort, tx);
            } else {
                s.discovery_sort_open = false;
            }
        },
    ));
    labeled_control(p, label, trigger)
}

/// Wraps a select control with a small caption label above it.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `label` - Visible label text.
/// * `control` - Input value.
/// # Returns
/// A column element containing the label and control.
/// # Examples
/// ```rust,ignore
/// let _ = labeled_control(p, label, control);
/// ```
fn labeled_control(p: &Palette, label: &str, control: El) -> El {
    col()
        .gap(spacing::S1)
        .child(text(label).font(text_style::CAPTION).color(p.faint))
        .child(control)
}
