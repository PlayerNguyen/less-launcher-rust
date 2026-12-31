//! Discovery resource-type filters and Grid/List view mode toggle.

use less_i18n::{self as i18n, Key};
use less_ui::{Icon, Palette, icon, segment, segmented_bar, spacing, text_style};
use rune::{El, Tx, row, text};

use crate::state::{DiscoveryViewMode, LessState};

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
pub(super) fn view_toggle(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let mut bar = segmented_bar(p);
    for mode in [DiscoveryViewMode::Grid, DiscoveryViewMode::List] {
        let active = s.discovery_view == mode;
        let (label, glyph) = match mode {
            DiscoveryViewMode::Grid => (i18n::tr(lang, Key::DiscoverViewGrid), Icon::LayoutGrid),
            DiscoveryViewMode::List => (i18n::tr(lang, Key::DiscoverViewList), Icon::List),
        };
        bar = bar.child(option_segment(
            p,
            format!("discover-view-{}", mode.code()),
            label,
            Some(glyph),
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
/// * `glyph` - Optional icon rendered before the label.
/// * `active` - Whether the control is selected.
/// * `on_press` - Press callback invoked with the launcher state and transaction.
/// # Returns
/// A clickable segment element.
/// # Examples
/// ```rust,ignore
/// let _ = option_segment(p, key, label, Some(Icon::List), active, on_press);
/// ```
pub(super) fn option_segment(
    p: &Palette,
    key: String,
    label: &'static str,
    glyph: Option<Icon>,
    active: bool,
    on_press: impl Fn(&mut LessState, &mut Tx) + 'static,
) -> El {
    let fg = if active { p.text_strong } else { p.muted };
    segment(
        p,
        key,
        label,
        active,
        row()
            .center_y()
            .gap(spacing::S1_5)
            .children(glyph.map(|kind| icon(kind, 14.0, fg)))
            .child(text(label).font(text_style::SM_MED).color(fg).a11y_hidden()),
        on_press,
    )
}
