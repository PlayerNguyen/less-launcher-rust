//! Shared account avatar tile and metadata label.

use less_core::{Account, AccountKind};
use less_i18n::{self as i18n, Lang};
use less_ui::{Palette, text_style};
use rune::{Color, El, el, text};

/// Foreground and background colors for an account kind badge.
///
/// # Arguments
///
/// * `p` - Theme palette providing accent and warning colors.
/// * `kind` - Account kind whose badge colors are resolved.
///
/// # Returns
///
/// Returns a `(Color, Color)` tuple of foreground hue and tinted background fill.
///
/// # Examples
///
/// ```rust,ignore
/// let (fg, bg) = account_colors(&palette, AccountKind::Microsoft);
/// ```
pub(crate) fn account_colors(p: &Palette, kind: AccountKind) -> (Color, Color) {
    match kind {
        AccountKind::Microsoft => (p.accent_bright, p.accent_soft),
        AccountKind::Offline => (p.amber, p.amber.alpha(0.12)),
    }
}

/// Initials tile used by account lists and profile dialogs.
///
/// # Arguments
///
/// * `p` - Theme palette used to resolve account kind colors.
/// * `account` - Account whose initials and kind determine tile appearance.
/// * `size` - Square tile width and height in logical pixels.
/// * `corner` - Corner radius of the tile.
/// * `glyph` - Font size of the rendered initials.
///
/// # Returns
///
/// Returns a Rune element rendering the colored initials tile.
///
/// # Examples
///
/// ```rust,ignore
/// let tile = account_tile(&palette, &account, 40.0, radius::XL, 12.0);
/// ```
pub(crate) fn account_tile(
    p: &Palette,
    account: &Account,
    size: f32,
    corner: f32,
    glyph: f32,
) -> El {
    let (hue, fill) = account_colors(p, account.kind);
    el().size(size, size)
        .radius(corner)
        .center()
        .fill(fill)
        .shrink()
        .child(
            text(account.initials())
                .font(text_style::mono(glyph, 600.0))
                .color(hue),
        )
}

/// Kind and short UUID caption shown under an account name.
///
/// # Arguments
///
/// * `lang` - Active language used to localize the account kind label.
/// * `account` - Account whose kind and short UUID form the caption.
///
/// # Returns
///
/// Returns a formatted string containing the localized kind and short UUID separated by a dot.
///
/// # Examples
///
/// ```rust,ignore
/// let caption = account_meta(lang, &account);
/// ```
pub(crate) fn account_meta(lang: Lang, account: &Account) -> String {
    format!(
        "{}  ·  {}",
        i18n::account_kind_label(lang, account.kind),
        account.short_uuid()
    )
}
