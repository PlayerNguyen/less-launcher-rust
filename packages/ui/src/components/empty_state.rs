//! Placeholder and empty-state panels.

use rune::{El, col, el, row, text};

use crate::{Icon, Palette, control, icon, radius, spacing, text_style};

/// Dashed placeholder used by searchable/empty lists.
///
/// # Arguments
///
/// * `p` - Theme palette used for surfaces, borders and text.
/// * `message` - Short message displayed below the sparkle icon.
///
/// # Returns
///
/// A full-width dashed Rune placeholder element.
///
/// # Examples
///
/// ```rust,ignore
/// let el = placeholder_text(&palette, "No results found");
/// ```
pub fn placeholder_text(p: &Palette, message: &str) -> El {
    el().key("empty-state")
        .w_full()
        .py(spacing::S11)
        .center()
        .radius(radius::R2XL)
        .fill(p.panel)
        .border(control::BORDER, p.line)
        .border_dash(5.0, 5.0)
        .child(
            col()
                .center()
                .gap(spacing::S2)
                .child(icon(Icon::Sparkle, 18.0, p.faint))
                .child(text(message).font(text_style::SM).color(p.muted)),
        )
}

/// Full empty-state panel with icon, title, body copy and an optional action.
///
/// # Arguments
///
/// * `p` - Theme palette used for surfaces, text and accent icon tint.
/// * `key` - Stable element key for the panel.
/// * `glyph` - Icon shown beside the title.
/// * `title` - Short empty-state heading.
/// * `body` - Explanation copy shown under the heading.
/// * `action` - Optional call-to-action element rendered in the footer.
///
/// # Returns
///
/// A bordered panel element containing the empty-state content.
///
/// # Examples
///
/// ```rust,ignore
/// let el = empty_state(&palette, "empty", Icon::Box, "No instances", "Create one to start playing.", None);
/// ```
pub fn empty_state(
    p: &Palette,
    key: &'static str,
    glyph: Icon,
    title: &str,
    body: &str,
    action: Option<El>,
) -> El {
    let mut panel = col()
        .key(key)
        .w_full()
        .radius(radius::R2XL)
        .fill(p.card)
        .border(control::BORDER, p.line_soft)
        .clip_rounded(radius::R2XL)
        .child(
            col()
                .padding(spacing::S7)
                .gap(spacing::S3)
                .child(
                    row()
                        .center_y()
                        .gap(spacing::S2_5)
                        .child(icon(glyph, 20.0, p.accent_bright))
                        .child(text(title).font(text_style::LG).color(p.text_strong)),
                )
                .child(
                    text(body)
                        .max_w(560.0)
                        .wrap()
                        .font(text_style::BASE.lh(21.0))
                        .color(p.muted),
                ),
        );
    if let Some(action) = action {
        panel = panel.child(col().padding(spacing::S7).pt(0.0).child(action));
    }
    panel
}
