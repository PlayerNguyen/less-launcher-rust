//! Live profile preview card for the onboarding create-profile form.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Palette, card, control, radius, spacing, text_style};
use rune::{El, col, el, text};

/// Builds the live profile preview card for the onboarding create-profile form.
///
/// # Arguments
///
/// * `lang` - Active UI language for the metadata label.
/// * `p` - Resolved theme palette used for styling.
/// * `name` - Display name shown in the preview.
/// * `initials` - Initials rendered inside the avatar tile.
/// * `placeholder` - Whether the name is a placeholder that should use muted color.
///
/// # Returns
///
/// A card element previewing the profile avatar, name and metadata.
///
/// # Examples
///
/// ```rust,ignore
/// let preview = profile_preview(lang, &palette, "Steve", "S", false);
/// ```
pub(super) fn profile_preview(
    lang: Lang,
    p: &Palette,
    name: &str,
    initials: &str,
    placeholder: bool,
) -> El {
    card(p)
        .w_full()
        .padding(spacing::S3_5)
        .center_y()
        .gap(spacing::S3)
        .child(
            el().size(control::AVATAR_LG, control::AVATAR_LG)
                .radius(radius::XL)
                .center()
                .fill(p.accent_soft)
                .border(control::BORDER, p.accent_line)
                .shrink()
                .child(
                    text(initials.to_string())
                        .font(text_style::mono(15.0, 700.0))
                        .color(p.accent_bright),
                ),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(spacing::S0_5)
                .child(
                    text(name.to_string())
                        .font(text_style::CARD_TITLE)
                        .color(if placeholder { p.muted } else { p.text_strong })
                        .truncate(),
                )
                .child(
                    text(i18n::tr(lang, Key::OnboardingProfileMeta))
                        .font(text_style::CAPTION)
                        .color(p.faint),
                ),
        )
}
