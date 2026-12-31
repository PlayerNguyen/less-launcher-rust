//! Left editorial panel shared by the onboarding states.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Icon, Palette, control, dot, radius, spacing, text_style, watermark};
use rune::{El, col, el, row, text};

use super::super::logo_mark::logo_mark;

/// Builds the left editorial brand panel shown during onboarding.
///
/// # Arguments
///
/// * `lang` - Active UI language for localized copy.
/// * `p` - Resolved theme palette used for styling.
///
/// # Returns
///
/// A full-height column element with the brand header, intro copy and footer.
///
/// # Examples
///
/// ```rust,ignore
/// let panel = brand_panel(state.lang, &palette);
/// ```
pub(super) fn brand_panel(lang: Lang, p: &Palette) -> El {
    let brand = row()
        .center_y()
        .gap(spacing::S2)
        .child(logo_mark(p, 24.0))
        .child(
            text("Less Launcher")
                .font(text_style::BRAND)
                .color(p.text_strong),
        )
        .child(
            text(less_version::display())
                .key("onboarding-version")
                .font(text_style::mono(10.5, 500.0))
                .color(p.faint)
                .ml(spacing::S0_5),
        );

    let intro = col()
        .gap(spacing::S4)
        .max_w(520.0)
        .child(
            row()
                .center_y()
                .gap(spacing::S2_5)
                .child(
                    el().w(spacing::S5)
                        .h(control::BORDER)
                        .fill(p.accent_bright)
                        .a11y_hidden(),
                )
                .child(
                    text(i18n::tr(lang, Key::OnboardingSetupBadge))
                        .font(text_style::SM_MED)
                        .color(p.accent_bright),
                ),
        )
        .child(
            col()
                .gap(spacing::S0)
                .child(
                    text(i18n::tr(lang, Key::OnboardingHeadline1))
                        .font(text_style::XXXL)
                        .color(p.text_strong),
                )
                .child(
                    text(i18n::tr(lang, Key::OnboardingHeadline2))
                        .font(text_style::XXXL)
                        .color(p.accent_bright),
                ),
        )
        .child(
            text(i18n::tr(lang, Key::OnboardingIntro))
                .w_full()
                .max_w(430.0)
                .wrap()
                .font(text_style::BODY_LG)
                .color(p.muted),
        );

    let footer = row()
        .center_y()
        .gap(spacing::S2_5)
        .child(
            text("Less Launcher")
                .font(text_style::CAPTION)
                .color(p.faint),
        )
        .child(dot(p.dim, 3.0))
        .child(
            text(i18n::tr(lang, Key::OnboardingFooter))
                .font(text_style::CAPTION)
                .color(p.faint),
        );

    col()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .fill(p.bg)
        .clip_rounded(radius::NONE)
        .child(
            row()
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .justify_end()
                .items_end()
                .pr(spacing::S3)
                .pb(spacing::S1)
                .child(watermark(Icon::Box, 380.0, p.accent_bright.alpha(0.05))),
        )
        .child(
            col()
                .w_full()
                .h_full()
                .padding(spacing::S12)
                .justify_between()
                .child(brand)
                .child(intro)
                .child(footer),
        )
}
