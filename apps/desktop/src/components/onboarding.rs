//! First-run onboarding: choose a username and create the local profile.

use less_core::initials_of;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, Palette, card, control, dot, icon, radius, spacing, watermark};
use rune::{Align, El, Tx, col, el, row, text, text_input};

use super::logo_mark::logo_mark;
use crate::state::LessState;

pub fn view(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let typed = s.draft_username.text.trim();
    let preview_name = if typed.is_empty() {
        i18n::tr(lang, Key::OnboardingUnnamed).to_string()
    } else {
        typed.to_string()
    };
    let initials = if typed.is_empty() {
        "?".to_string()
    } else {
        initials_of(typed)
    };
    let has_error = s.onboarding_error.is_some();

    // --- Left editorial panel ---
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

    let left = col()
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
        );

    // --- Right form panel ---
    let preview = card(p)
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
                    text(initials)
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
                    text(preview_name)
                        .font(text_style::CARD_TITLE)
                        .color(if typed.is_empty() {
                            p.muted
                        } else {
                            p.text_strong
                        })
                        .truncate(),
                )
                .child(
                    text(i18n::tr(lang, Key::OnboardingProfileMeta))
                        .font(text_style::CAPTION)
                        .color(p.faint),
                ),
        );

    let mut input = text_input(&s.draft_username, text_style::INPUT_LG)
        .key("onboarding-username")
        .label(i18n::tr(lang, Key::OnboardingUsernameLabel))
        .placeholder(i18n::tr(lang, Key::OnboardingUsernamePlaceholder), p.faint)
        .color(p.text_strong)
        .w_full()
        .h(control::FIELD_LG)
        .px(spacing::S3)
        .radius(radius::XL)
        .fill(p.field)
        .border(control::BORDER, if has_error { p.red } else { p.line })
        .focus_border(if has_error { p.red } else { p.accent_bright })
        .align_y(Align::Center)
        .autofocus()
        .on_edit(|s: &mut LessState| &mut s.draft_username)
        .on_input_change(|s: &mut LessState, _| {
            if s.onboarding_error.is_some() {
                s.onboarding_error = None;
            }
        })
        .on_submit(|s: &mut LessState, tx: &mut Tx| s.submit_onboarding(tx));
    if has_error {
        input = input.invalid(true).described_by("onboarding-error");
    }

    let mut fields = col()
        .w_full()
        .gap(spacing::S2)
        .child(
            text(i18n::tr(lang, Key::OnboardingUsernameLabel))
                .font(text_style::SM_MED)
                .color(p.text),
        )
        .child(input)
        .child(
            text(i18n::tr(lang, Key::OnboardingUsernameHint))
                .font(text_style::CAPTION)
                .color(p.faint),
        );
    if let Some(error) = &s.onboarding_error {
        fields = fields.child(
            text(error.clone())
                .key("onboarding-error")
                .font(text_style::SM_MED)
                .color(p.red_soft),
        );
    }

    let submit = row()
        .key("onboarding-submit")
        .role("button")
        .label(i18n::tr(lang, Key::OnboardingSubmitLabel))
        .focusable(true)
        .w_full()
        .h(control::FIELD_LG)
        .center()
        .gap(spacing::S2)
        .radius(radius::XL)
        .fill(p.accent)
        .hover(p.accent_hover)
        .press(p.accent_hover)
        .motion(rune::tok::motion::SNAPPY)
        .on_press(|s: &mut LessState, tx: &mut Tx| s.submit_onboarding(tx))
        .child(
            text(i18n::tr(lang, Key::OnboardingSubmitText))
                .font(text_style::BUTTON_BOLD)
                .color(p.accent_ink)
                .a11y_hidden(),
        )
        .child(icon(Icon::ArrowRight, 15.0, p.accent_ink));

    let form = col()
        .key("onboarding-card")
        .w_full()
        .max_w(396.0)
        .gap(spacing::S6)
        .child(
            col()
                .gap(spacing::S1_5)
                .child(
                    text(i18n::tr(lang, Key::OnboardingTitle))
                        .font(text_style::HEADLINE)
                        .color(p.text_strong),
                )
                .child(
                    text(i18n::tr(lang, Key::OnboardingSubtitle))
                        .font(text_style::SM)
                        .color(p.muted),
                ),
        )
        .child(preview)
        .child(fields)
        .child(submit)
        .child(
            el().w_full()
                .h(control::BORDER)
                .fill(p.line_soft)
                .a11y_hidden(),
        )
        .child(
            text(i18n::tr(lang, Key::OnboardingFootnote))
                .w_full()
                .wrap()
                .font(text_style::CAPTION.lh(18.0))
                .color(p.faint),
        );

    let right = col()
        .w(510.0)
        .h_full()
        .fill(p.panel)
        .border_sides([0.0, 0.0, 0.0, control::BORDER], p.line_soft)
        .center()
        .padding(spacing::S12)
        .child(form);

    row()
        .key("onboarding")
        .w_full()
        .h_full()
        .fill(p.bg)
        .child(left)
        .child(right)
}
