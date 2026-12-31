//! Square icon-only buttons.

use rune::{Color, El, Tx, el};

use crate::{Icon, Palette, control, icon, motion, radius};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconButtonKind {
    Ghost,
    Danger,
    Field,
}

/// Square icon-only button used for dialog close, picker browse and window controls.
///
/// # Arguments
///
/// * `p` - Theme palette supplying surface, hover and foreground colors.
/// * `key` - Stable element key.
/// * `label` - Accessibility label for the icon-only button.
/// * `glyph` - Icon rendered centered inside the button.
/// * `kind` - Visual icon-button variant (`Ghost`, `Danger`, `Field`).
/// * `size` - Square edge length in logical pixels.
/// * `on_press` - Callback invoked when pressed.
///
/// # Returns
///
/// A square Rune button element containing only the icon.
///
/// # Examples
///
/// ```rust,ignore
/// let el = icon_button(&palette, "close", "Close", Icon::X, IconButtonKind::Ghost, 28.0, |s: &mut State, _tx| s.close());
/// ```
pub fn icon_button<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: Icon,
    kind: IconButtonKind,
    size: f32,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let (fill, hover, press, border, fg) = match kind {
        IconButtonKind::Ghost => (
            Color::TRANSPARENT,
            p.raised,
            p.raised_2,
            Color::TRANSPARENT,
            p.muted,
        ),
        IconButtonKind::Danger => (
            Color::TRANSPARENT,
            p.red.alpha(0.18),
            p.red.alpha(0.30),
            Color::TRANSPARENT,
            p.red_soft,
        ),
        IconButtonKind::Field => (p.field, p.raised, p.raised_2, p.line, p.muted),
    };
    let key = key.into();
    let mut button = el()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .size(size, size)
        .center()
        .radius(radius::LG)
        .fill(fill)
        .border(control::BORDER, border)
        .hover(hover)
        .press(press)
        .motion(motion::SNAPPY)
        .on_press(on_press);
    if kind == IconButtonKind::Danger {
        button = button.hover_group_pointer();
    }
    button.child(icon(glyph, 15.0, fg))
}