//! Sidebar navigation item shared by the expanded and compact sidebar.

use less_ui::text_style;
use less_ui::{Icon, Palette, icon, radius, spacing};
use rune::{Color, El, Tx, el, row, text};

/// Builds a sidebar navigation item in expanded or compact form with optional badge.
///
/// # Arguments
///
/// * `p` - Resolved theme palette used for styling.
/// * `key` - Stable key suffix used to build the element key.
/// * `label` - Localized item label and accessible name.
/// * `glyph` - Icon glyph shown for the item.
/// * `active` - Whether the item is the currently selected destination.
/// * `badge` - Optional badge count rendered next to or over the item.
/// * `compact` - Whether to render the icon-only compact form.
/// * `on_press` - Callback invoked with state and transaction when pressed.
///
/// # Returns
///
/// A focusable navigation button element.
///
/// # Examples
///
/// ```rust,ignore
/// let item = nav_item(&palette, "home", "Home", Icon::House, true, None, false, |s, tx| s.nav = Nav::Home);
/// ```
pub fn nav_item<S: 'static>(
    p: &Palette,
    key: &'static str,
    label: &'static str,
    glyph: Icon,
    active: bool,
    badge: Option<usize>,
    compact: bool,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let fg = if active { p.text_strong } else { p.muted };
    let icon_color = if active { p.accent_bright } else { p.faint };
    let fill = if active { p.raised } else { Color::TRANSPARENT };
    let mut item = if compact {
        el().size(40.0, 38.0).center()
    } else {
        row()
            .w_full()
            .h(38.0)
            .px(spacing::S2_5)
            .gap(spacing::S3)
            .center_y()
    }
    .key(format!("nav-{key}"))
    .role("button")
    .label(label)
    .focusable(true)
    .radius(radius::LG)
    .fill(fill)
    .hover(p.card_hover)
    .press(p.raised)
    .motion(rune::tok::motion::SNAPPY)
    .on_press(on_press)
    .child(icon(glyph, if compact { 17.0 } else { 16.0 }, icon_color));

    if !compact {
        item = item.child(
            text(label)
                .font(text_style::SM_MED)
                .color(fg)
                .grow(1.0)
                .truncate()
                .a11y_hidden(),
        );
    }
    if compact {
        if let Some(count) = badge.filter(|count| *count > 0) {
            let (badge_label, badge_w) = if count > 9 {
                ("9+".to_string(), 16.0)
            } else {
                (count.to_string(), 13.0)
            };
            item = item.child(
                el().absolute(40.0 - badge_w - 2.0, 4.0)
                    .size(badge_w, 13.0)
                    .center()
                    .radius(radius::MD)
                    .fill(if active { p.accent } else { p.raised_2 })
                    .child(
                        text(badge_label)
                            .font(text_style::mono(8.5, 600.0))
                            .color(if active { p.accent_ink } else { p.muted })
                            .a11y_hidden(),
                    ),
            );
        }
    } else if let Some(count) = badge {
        item = item.child(
            text(count.to_string())
                .font(text_style::mono(10.0, 500.0))
                .color(if active { p.muted } else { p.faint })
                .a11y_hidden(),
        );
    }
    item
}
