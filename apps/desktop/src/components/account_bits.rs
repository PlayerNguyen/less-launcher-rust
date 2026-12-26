//! Shared account avatar tile and metadata label.

use less_core::{Account, AccountKind};
use less_i18n::{self as i18n, Lang};
use less_ui::{Palette, text_style};
use rune::{Color, El, el, text};

/// Foreground and background colors for an account kind badge.
pub(crate) fn account_colors(p: &Palette, kind: AccountKind) -> (Color, Color) {
    match kind {
        AccountKind::Microsoft => (p.accent_bright, p.accent_soft),
        AccountKind::Offline => (p.amber, p.amber.alpha(0.12)),
    }
}

/// Initials tile used by account lists and profile dialogs.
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
pub(crate) fn account_meta(lang: Lang, account: &Account) -> String {
    format!(
        "{}  ·  {}",
        i18n::account_kind_label(lang, account.kind),
        account.short_uuid()
    )
}
