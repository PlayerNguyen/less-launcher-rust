//! Sidebar workspace header and compact toggle.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, Palette, icon, radius, spacing};
use rune::{Color, El, Tx, el, row, text};

use crate::state::LessState;

/// Builds the sidebar workspace header with the compact-mode toggle button.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the compact mode and language.
/// * `p` - Resolved color palette for the active theme.
///
/// # Returns
///
/// A row element containing the workspace label in expanded mode and the toggle button.
///
/// # Examples
///
/// ```rust,ignore
/// let header = header(&state, &p);
/// ```
pub(super) fn header(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let compact = s.sidebar_compact;
    let toggle = el()
        .key("sidebar-toggle")
        .role("button")
        .label(i18n::tr(
            lang,
            if compact {
                Key::SidebarExpand
            } else {
                Key::SidebarCollapse
            },
        ))
        .focusable(true)
        .w(if compact { 40.0 } else { 28.0 })
        .h(28.0)
        .center()
        .radius(radius::LG)
        .fill(Color::TRANSPARENT)
        .hover(p.card_hover)
        .press(p.raised)
        .on_press(|s: &mut LessState, _tx: &mut Tx| s.sidebar_compact = !s.sidebar_compact)
        .child(icon(
            if compact {
                Icon::PanelLeftOpen
            } else {
                Icon::PanelLeftClose
            },
            15.0,
            p.muted,
        ));

    let header = if compact {
        row().w_full().h(28.0).center().child(toggle)
    } else {
        row()
            .w_full()
            .h(28.0)
            .center_y()
            .justify_between()
            .pl(spacing::S2_5)
            .child(
                text(i18n::tr(lang, Key::SidebarWorkspace))
                    .font(text_style::CAPTION)
                    .color(p.faint),
            )
            .child(toggle)
    };
    header
}
