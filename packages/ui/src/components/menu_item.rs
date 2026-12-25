//! Shared dropdown menu item row.

use rune::{Color, El, Tx, text};

use crate::{Icon, Palette, icon, list_row, spacing, text_style};

/// Clickable row used inside dropdown/popover menus.
pub fn menu_item<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: Icon,
    danger: bool,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let label = label.into();
    let (fg, hover, press) = if danger {
        (p.red_soft, p.red.alpha(0.18), p.red.alpha(0.30))
    } else {
        (p.text, p.card_hover, p.raised_2)
    };
    list_row(p)
        .key(key.into())
        .role("button")
        .label(label.clone())
        .focusable(true)
        .padding(spacing::S2)
        .gap(spacing::S2)
        .fill(Color::TRANSPARENT)
        .hover(hover)
        .press(press)
        .on_press(on_press)
        .child(icon(glyph, 15.0, fg))
        .child(text(label).font(text_style::SM_MED).color(fg))
}
