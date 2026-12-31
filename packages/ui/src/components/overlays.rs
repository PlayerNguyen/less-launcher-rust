//! Popovers, modals and overlay helpers.

use rune::{Color, El, Transition, Tx, col, el, row, text};

use crate::{Icon, IconButtonKind, Palette, control, elevation, icon_button, motion, radius, spacing, text_style};

/// Slide-up + fade transition shared by dropdown menus.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A spring-driven transition combining an 8 px vertical offset with opacity.
///
/// # Examples
///
/// ```rust,ignore
/// let transition = dropdown_transition();
/// ```
pub fn dropdown_transition() -> Transition {
    Transition::offset(0.0, 8.0)
        .combined(Transition::opacity())
        .springs(rune::SpringPair {
            enter: motion::SNAPPY,
            exit: motion::SNAPPY,
        })
}

/// Overlay scrim that closes a popup when pressed.
///
/// # Arguments
///
/// * `key` - Stable element key for the scrim.
/// * `on_press` - Callback invoked when the scrim is pressed.
///
/// # Returns
///
/// A full-window absolute element wired to dismiss the popup.
///
/// # Examples
///
/// ```rust,ignore
/// let el = scrim("menu-scrim", |s: &mut State, _tx| s.close_menu());
/// ```
pub fn scrim<S: 'static>(
    key: impl Into<String>,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    el().key(key.into())
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .on_press(on_press)
}

/// Floating popover/menu surface.
///
/// # Arguments
///
/// * `p` - Theme palette used for card, border and shadow colors.
/// * `key` - Stable element key.
/// * `width` - Fixed panel width in logical pixels.
/// * `padding` - Inner padding token value.
/// * `gap` - Vertical spacing between children.
///
/// # Returns
///
/// A styled vertical popover panel with border, shadow and dropdown transition.
///
/// # Examples
///
/// ```rust,ignore
/// let panel = popover_panel(&palette, "menu", 240.0, spacing::S2, spacing::S1);
/// ```
pub fn popover_panel(
    p: &Palette,
    key: impl Into<String>,
    width: f32,
    padding: f32,
    gap: f32,
) -> El {
    col()
        .key(key.into())
        .w(width)
        .padding(padding)
        .gap(gap)
        .radius(radius::XL)
        .fill(p.card)
        .border(control::BORDER, p.line)
        .shadow(
            elevation::SHADOW_XL_Y,
            elevation::SHADOW_XL_BLUR,
            p.shadow,
        )
        .transition(dropdown_transition())
}

/// Base clickable list row: quiet surface, hover, press and motion tokens.
///
/// # Arguments
///
/// * `p` - Theme palette supplying hover and pressed surface colors.
///
/// # Returns
///
/// An unstyled-content full-width row element ready for children.
///
/// # Examples
///
/// ```rust,ignore
/// let row = list_row(&palette).child(text("Instance"));
/// ```
pub fn list_row(p: &Palette) -> El {
    row()
        .w_full()
        .center_y()
        .gap(spacing::S3)
        .padding(spacing::S3)
        .radius(radius::LG)
        .fill(Color::TRANSPARENT)
        .hover(p.card_hover)
        .press(p.raised_2)
        .motion(motion::SNAPPY)
}

/// Modal backdrop.
///
/// # Arguments
///
/// * `p` - Theme palette providing the scrim color.
/// * `dialog` - Dialog element centered on top of the scrim.
///
/// # Returns
///
/// A full-window absolute backdrop element containing `dialog`.
///
/// # Examples
///
/// ```rust,ignore
/// let el = modal_backdrop(&palette, dialog_content);
/// ```
pub fn modal_backdrop(p: &Palette, dialog: El) -> El {
    el().key("dialog-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(p.scrim)
        .child(dialog)
}

/// Modal panel surface with tokenized width/radius/shadow and no padding.
///
/// # Arguments
///
/// * `p` - Theme palette used for card, border and shadow colors.
/// * `key` - Stable element key.
/// * `width` - Fixed panel width in logical pixels.
///
/// # Returns
///
/// A rounded modal column surface without padding or gap.
///
/// # Examples
///
/// ```rust,ignore
/// let surface = modal_surface(&palette, "dialog", 560.0);
/// ```
pub fn modal_surface(p: &Palette, key: &'static str, width: f32) -> El {
    col()
        .key(key)
        .w(width)
        .radius(radius::R2XL)
        .fill(p.card)
        .border(control::BORDER, p.line)
        .shadow(
            elevation::SHADOW_2XL_Y,
            elevation::SHADOW_2XL_BLUR,
            p.shadow,
        )
}

/// Modal panel shell with tokenized width/padding/radius/shadow.
///
/// # Arguments
///
/// * `p` - Theme palette used for card, border and shadow colors.
/// * `key` - Stable element key.
/// * `width` - Fixed panel width in logical pixels.
/// * `padding` - Inner padding token value.
/// * `gap` - Vertical spacing between panel children.
///
/// # Returns
///
/// A modal surface element with padding and child gap applied.
///
/// # Examples
///
/// ```rust,ignore
/// let panel = modal_panel(&palette, "dialog", 560.0, spacing::S6, spacing::S4);
/// ```
pub fn modal_panel(p: &Palette, key: &'static str, width: f32, padding: f32, gap: f32) -> El {
    modal_surface(p, key, width).padding(padding).gap(gap)
}

/// Standard modal header with title, subtitle and close icon button.
///
/// # Arguments
///
/// * `p` - Theme palette used for title, subtitle and close button styling.
/// * `title` - Dialog title text.
/// * `subtitle` - Optional subtitle text; omitted when empty.
/// * `close_key` - Stable element key for the close icon button.
/// * `close_label` - Accessibility label for the close button.
/// * `on_close` - Callback invoked when the close button is pressed.
///
/// # Returns
///
/// A header row with the title column and a ghost `X` close button.
///
/// # Examples
///
/// ```rust,ignore
/// let header = modal_header(&palette, "Settings", "", "close", "Close", |s: &mut State, _tx| s.close_dialog());
/// ```
pub fn modal_header<S: 'static>(
    p: &Palette,
    title: &str,
    subtitle: &str,
    close_key: &'static str,
    close_label: &str,
    on_close: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let header = row()
        .w_full()
        .items_start()
        .justify_between()
        .gap(spacing::S3);
    let mut titles = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(spacing::S1)
        .child(
            text(title)
                .w_full()
                .wrap()
                .font(text_style::DIALOG_TITLE)
                .color(p.text_strong),
        );
    if !subtitle.is_empty() {
        titles = titles.child(
            text(subtitle)
                .w_full()
                .wrap()
                .font(text_style::SM.lh(18.0))
                .color(p.muted),
        );
    }
    header
        .child(titles)
        .child(icon_button(
            p,
            close_key,
            close_label,
            Icon::X,
            IconButtonKind::Ghost,
            28.0,
            on_close,
        ))
}
