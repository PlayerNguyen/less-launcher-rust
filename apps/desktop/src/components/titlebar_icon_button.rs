//! Title bar caption button variant.

use less_ui::{Icon, IconButtonKind, Palette, icon_button};
use rune::{El, Tx};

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
