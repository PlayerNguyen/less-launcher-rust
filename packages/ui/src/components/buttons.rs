//! Standard action buttons.

use rune::{Color, El, Tx, el, text};

use crate::{Icon, Palette, control, icon, motion, radius, spacing, text_style};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    Small,
    Regular,
}

/// Standard app button with quiet hover/press feedback.
///
/// # Arguments
///
/// * `p` - Theme palette supplying button colors.
/// * `key` - Stable element key used by the Rune runtime.
/// * `label` - Visible button label and accessibility name.
/// * `kind` - Visual button variant (`Primary`, `Secondary`, `Ghost`, `Danger`).
/// * `size` - Button height and horizontal padding preset.
/// * `on_press` - Callback invoked when the button is activated.
///
/// # Returns
///
/// A Rune element rendering the text-only button.
///
/// # Examples
///
/// ```rust,ignore
/// let el = button(&palette, "save", "Save", ButtonKind::Primary, ButtonSize::Regular, |s: &mut State, _tx| s.save());
/// ```
pub fn button<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    label: impl Into<String>,
    kind: ButtonKind,
    size: ButtonSize,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    build_button(p, key.into(), label.into(), None, kind, size, on_press)
}

/// Standard app button with a leading vector icon.
///
/// # Arguments
///
/// * `p` - Theme palette supplying button colors.
/// * `key` - Stable element key used by the Rune runtime.
/// * `label` - Visible button label and accessibility name.
/// * `glyph` - Leading [`Icon`] rendered before the label.
/// * `kind` - Visual button variant.
/// * `size` - Button height and horizontal padding preset.
/// * `on_press` - Callback invoked when the button is activated.
///
/// # Returns
///
/// A Rune element rendering the icon-and-label button.
///
/// # Examples
///
/// ```rust,ignore
/// let el = button_with_icon(&palette, "play", "Play", Icon::Play, ButtonKind::Primary, ButtonSize::Regular, on_press);
/// ```
pub fn button_with_icon<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: Icon,
    kind: ButtonKind,
    size: ButtonSize,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    build_button(
        p,
        key.into(),
        label.into(),
        Some(glyph),
        kind,
        size,
        on_press,
    )
}

/// Convenience button that includes an optional leading icon.
///
/// # Arguments
///
/// * `p` - Theme palette supplying button colors.
/// * `key` - Stable element key used by the Rune runtime.
/// * `label` - Visible button label and accessibility name.
/// * `glyph` - Optional leading [`Icon`]; when `None`, renders a text-only button.
/// * `kind` - Visual button variant.
/// * `size` - Button height and horizontal padding preset.
/// * `on_press` - Callback invoked when the button is activated.
///
/// # Returns
///
/// A Rune element rendering either [`button`] or [`button_with_icon`].
///
/// # Examples
///
/// ```rust,ignore
/// let el = action_button(&palette, "open", "Open", Some(Icon::FolderOpen), ButtonKind::Secondary, ButtonSize::Small, on_press);
/// ```
pub fn action_button<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: Option<Icon>,
    kind: ButtonKind,
    size: ButtonSize,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    match glyph {
        Some(glyph) => button_with_icon(p, key, label, glyph, kind, size, on_press),
        None => button(p, key, label, kind, size, on_press),
    }
}

/// Builds a styled button element from pre-converted key/label strings and an optional icon.
///
/// # Arguments
///
/// * `p` - Theme palette supplying button colors.
/// * `key` - Owned element key.
/// * `label` - Owned button label.
/// * `glyph` - Optional leading icon.
/// * `kind` - Visual button variant.
/// * `size` - Button size preset.
/// * `on_press` - Callback invoked on press.
///
/// # Returns
///
/// A configured Rune button element with text and optional icon children.
///
/// # Examples
///
/// ```rust,ignore
/// let el = build_button(&palette, "ok".into(), "OK".into(), None, ButtonKind::Primary, ButtonSize::Regular, on_press);
/// ```
fn build_button<S: 'static>(
    p: &Palette,
    key: String,
    label: String,
    glyph: Option<Icon>,
    kind: ButtonKind,
    size: ButtonSize,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let (fill, hover, press, fg, border) = match kind {
        ButtonKind::Primary => (
            p.accent,
            p.accent_hover,
            p.accent,
            p.accent_ink,
            Color::TRANSPARENT,
        ),
        ButtonKind::Secondary => (p.raised, p.raised_2, p.line, p.text, p.line),
        ButtonKind::Ghost => (
            Color::TRANSPARENT,
            p.raised,
            p.raised_2,
            p.muted,
            Color::TRANSPARENT,
        ),
        ButtonKind::Danger => (p.red, p.red_soft, p.red, p.text_strong, Color::TRANSPARENT),
    };
    let (h, px) = match size {
        ButtonSize::Small => (control::BUTTON_SM, spacing::S3),
        ButtonSize::Regular => (control::BUTTON, spacing::S3_5),
    };
    let style = match size {
        ButtonSize::Small => text_style::SM_SEMIBOLD,
        ButtonSize::Regular => text_style::SM_SEMIBOLD,
    };
    let mut b = el()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .h(h)
        .px(px)
        .center_y()
        .gap(spacing::S1_5)
        .radius(radius::LG)
        .fill(fill)
        .border(control::BORDER, border)
        .hover(hover)
        .press(press)
        .motion(motion::SNAPPY)
        .on_press(on_press);
    if let Some(glyph) = glyph {
        b = b.child(icon(glyph, 14.0, fg));
    }
    b.child(text(label).font(style).color(fg).a11y_hidden())
}