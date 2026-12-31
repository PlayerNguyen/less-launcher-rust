//! Result range label and previous/next pagination controls.

use less_i18n::{self as i18n, Key};
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, action_button, control, icon, radius, spacing,
    text_style,
};
use rune::{El, Tx, el, row, text};

use crate::state::{DISCOVERY_PAGE_SIZE, LessState};

/// Renders the result range label and previous/next page controls.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// # Returns
/// A pagination row element.
/// # Examples
/// ```rust,ignore
/// let _ = pagination(s, p);
/// ```
pub(super) fn pagination(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let total = s.discovery_total_hits;
    let pages = s.discovery_total_pages();
    let page = s.discovery_page.max(1).min(pages);
    let from = if total == 0 {
        0
    } else {
        (page - 1).saturating_mul(DISCOVERY_PAGE_SIZE) + 1
    };
    let to = page.saturating_mul(DISCOVERY_PAGE_SIZE).min(total);
    let from_text = from.to_string();
    let to_text = to.to_string();
    let total_text = total.to_string();
    let page_text = page.to_string();
    let pages_text = pages.to_string();
    row()
        .key("discover-pagination")
        .w_full()
        .center_y()
        .justify_between()
        .gap(spacing::S3)
        .child(
            text(i18n::tf(
                lang,
                Key::DiscoverResultsRange,
                &[
                    ("from", &from_text),
                    ("to", &to_text),
                    ("total", &total_text),
                ],
            ))
            .font(text_style::CAPTION)
            .color(p.faint),
        )
        .child(
            row()
                .center_y()
                .gap(spacing::S2)
                .child(page_button(
                    p,
                    "discover-prev",
                    i18n::tr(lang, Key::DiscoverPrevious),
                    Icon::ArrowLeft,
                    page > 1,
                    move |s: &mut LessState, tx: &mut Tx| {
                        s.set_discovery_page(page.saturating_sub(1), tx);
                    },
                ))
                .child(
                    text(i18n::tf(
                        lang,
                        Key::DiscoverPageInfo,
                        &[("page", &page_text), ("pages", &pages_text)],
                    ))
                    .font(text_style::SM_MED)
                    .color(p.muted),
                )
                .child(page_button(
                    p,
                    "discover-next",
                    i18n::tr(lang, Key::DiscoverNext),
                    Icon::ArrowRight,
                    page < pages,
                    move |s: &mut LessState, tx: &mut Tx| {
                        s.set_discovery_page(page + 1, tx);
                    },
                )),
        )
}

/// Renders an enabled or disabled pagination arrow button.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `key` - Stable element key.
/// * `label` - Visible label text.
/// * `glyph` - Input value.
/// * `enabled` - Input value.
/// * `on_press` - Press callback invoked with the launcher state and transaction.
/// # Returns
/// A clickable action button or a muted disabled element.
/// # Examples
/// ```rust,ignore
/// let _ = page_button(p, key, label, glyph, enabled, on_press);
/// ```
fn page_button(
    p: &Palette,
    key: &'static str,
    label: &'static str,
    glyph: Icon,
    enabled: bool,
    on_press: impl Fn(&mut LessState, &mut Tx) + 'static,
) -> El {
    if enabled {
        return action_button(
            p,
            key,
            label,
            Some(glyph),
            ButtonKind::Secondary,
            ButtonSize::Small,
            on_press,
        );
    }
    el().key(key)
        .role("button")
        .label(label)
        .h(control::BUTTON_SM)
        .px(spacing::S3)
        .center_y()
        .gap(spacing::S1_5)
        .radius(radius::LG)
        .fill(p.raised)
        .border(control::BORDER, p.line_soft)
        .child(icon(glyph, 14.0, p.dim))
        .child(
            text(label)
                .font(text_style::SM_SEMIBOLD)
                .color(p.dim)
                .a11y_hidden(),
        )
}
