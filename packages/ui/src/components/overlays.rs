//! Popovers, modals and overlay helpers.

use rune::{Color, El, Transition, Tx, col, el, row, text};

use crate::{Icon, IconButtonKind, Palette, control, elevation, icon_button, motion, radius, spacing, text_style};

/// Slide-up + fade transition shared by dropdown menus.
pub fn dropdown_transition() -> Transition {
    Transition::offset(0.0, 8.0)
        .combined(Transition::opacity())
        .springs(rune::SpringPair {
            enter: motion::SNAPPY,
            exit: motion::SNAPPY,
        })
}

/// Overlay scrim that closes a popup when pressed.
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
            Color::BLACK.alpha(elevation::TOAST_ALPHA),
        )
        .transition(dropdown_transition())
}

/// Base clickable list row: quiet surface, hover, press and motion tokens.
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
pub fn modal_backdrop(dialog: El) -> El {
    el().key("dialog-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(elevation::SCRIM_ALPHA))
        .child(dialog)
}

/// Modal panel surface with tokenized width/radius/shadow and no padding.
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
            Color::BLACK.alpha(elevation::SCRIM_ALPHA),
        )
}

/// Modal panel shell with tokenized width/padding/radius/shadow.
pub fn modal_panel(p: &Palette, key: &'static str, width: f32, padding: f32, gap: f32) -> El {
    modal_surface(p, key, width).padding(padding).gap(gap)
}

/// Standard modal header with title, subtitle and close icon button.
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
