//! Left editorial panel shared by the onboarding states.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Palette, control, dot, radius, spacing, text_style};
use rune::{El, col, el, row, text};

use super::super::logo_mark::logo_mark;
use super::background::blur_overlay;
use super::background::onboarding_background;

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
        .child(onboarding_background(p))
        .child(blur_overlay())
        .child(readability_scrim(p))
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

/// Soft palette veil that keeps the brand copy and footer readable over the backdrop.
fn readability_scrim(p: &Palette) -> El {
    el().key("onboarding-backdrop-scrim")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .linear_gradient(
            std::f32::consts::PI,
            &[
                (0.0, p.bg.alpha(0.18)),
                (0.28, p.bg.alpha(0.10)),
                (0.44, p.bg.alpha(0.30)),
                (0.57, p.bg.alpha(0.46)),
                (0.70, p.bg.alpha(0.54)),
                (0.84, p.bg.alpha(0.68)),
                (1.0, p.bg.alpha(0.88)),
            ],
        )
        .a11y_hidden()
        .inert()
}
