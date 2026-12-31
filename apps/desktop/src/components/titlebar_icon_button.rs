//! Title bar caption button variant.

use less_ui::{Icon, IconButtonKind, Palette, icon_button};
use rune::{El, Tx};

/// Builds a compact title bar icon button, optionally using the danger hover style.
///
/// # Arguments
///
/// * `p` - Resolved color palette for the active theme.
/// * `key` - Stable element key used for diffing and lookups.
/// * `label` - Accessible label text for the button.
/// * `glyph` - Icon rendered inside the button.
/// * `danger_hover` - Whether to use the danger hover style instead of ghost.
/// * `on_press` - Callback invoked when the button is pressed.
///
/// # Returns
///
/// A 26-pixel icon button element styled for the title bar.
///
/// # Examples
///
/// ```rust,ignore
/// let button = titlebar_icon_button(
///     &p,
///     "win-close",
///     "Close",
///     Icon::X,
///     true,
///     |_s: &mut LessState, tx: &mut Tx| tx.close_window(),
/// );
/// ```
pub fn titlebar_icon_button<S: 'static>(
    p: &Palette,
    key: &'static str,
    label: &'static str,
    glyph: Icon,
    danger_hover: bool,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    icon_button(
        p,
        key,
        label,
        glyph,
        if danger_hover {
            IconButtonKind::Danger
        } else {
            IconButtonKind::Ghost
        },
        26.0,
        on_press,
    )
}
