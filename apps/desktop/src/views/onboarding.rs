//! First-run onboarding: choose a username and create the local profile.

use less_core::initials_of;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, Palette, dot, icon, watermark};
use rune::{Align, El, TextStyle, Tx, col, el, row, text, text_input};

use crate::state::LessState;
use crate::widgets::logo_mark;

pub fn view(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let typed = s.draft_username.text.trim();
    let preview_name = if typed.is_empty() {
        i18n::tr(lang, Key::OnboardingUnnamed).to_string()
    } else {
        typed.to_string()
    };
    let initials = if typed.is_empty() { "?".to_string() } else { initials_of(typed) };
    let has_error = s.onboarding_error.is_some();

    // --- Left editorial panel ---
    let brand = row()
        .center_y()
        .gap(9.0)
        .child(logo_mark(p, 24.0))
        .child(text("Less Launcher").font(text_style::BRAND).color(p.text_strong))
        .child(
            text("v0.4.2-alpha")
                .font(text_style::mono(10.5, 500.0))
                .color(p.faint)
                .ml(2.0),
        );

    let intro = col()
        .gap(16.0)
        .max_w(520.0)
        .child(
            row()
                .center_y()
                .gap(10.0)
                .child(el().w(22.0).h(1.0).fill(p.accent_bright).a11y_hidden())
                .child(text(i18n::tr(lang, Key::OnboardingSetupBadge)).font(text_style::SMALL_MED).color(p.accent_bright)),
        )
        .child(
            col()
                .gap(0.0)
                .child(text(i18n::tr(lang, Key::OnboardingHeadline1)).font(text_style::DISPLAY).color(p.text_strong))
                .child(text(i18n::tr(lang, Key::OnboardingHeadline2)).font(text_style::DISPLAY).color(p.accent_bright)),
        )
        .child(
            text(i18n::tr(lang, Key::OnboardingIntro))
                .w_full()
                .max_w(430.0)
                .wrap()
                .font(TextStyle::new(14.0, 400.0).lh(22.0))
                .color(p.muted),
        );

    let footer = row()
        .center_y()
        .gap(10.0)
        .child(text("Less Launcher").font(text_style::CAPTION).color(p.faint))
        .child(dot(p.dim, 3.0))
        .child(text(i18n::tr(lang, Key::OnboardingFooter)).font(text_style::CAPTION).color(p.faint));

    let left = col()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .fill(p.bg)
        .clip_rounded(0.0)
        .child(
            row()
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .justify_end()
                .items_end()
                .pr(12.0)
                .pb(4.0)
                .child(watermark(Icon::Box, 380.0, p.accent_bright.alpha(0.05))),
        )
        .child(
            col()
                .w_full()
                .h_full()
                .padding(52.0)
                .justify_between()
                .child(brand)
                .child(intro)
                .child(footer),
        );

    // --- Right form panel ---
    let preview = row()
        .w_full()
        .padding(14.0)
        .center_y()
        .gap(12.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.line_soft)
        .child(
            el()
                .size(46.0, 46.0)
                .radius(12.0)
                .center()
                .fill(p.accent_soft)
                .border(1.0, p.accent_line)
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
                .gap(2.0)
                .child(
                    text(preview_name)
                        .font(TextStyle::new(15.0, 600.0))
                        .color(if typed.is_empty() { p.muted } else { p.text_strong })
                        .truncate(),
                )
                .child(
                    text(i18n::tr(lang, Key::OnboardingProfileMeta))
                        .font(text_style::CAPTION)
                        .color(p.faint),
                ),
        );

    let mut input = text_input(&s.draft_username, TextStyle::new(14.0, 500.0))
        .key("onboarding-username")
        .label(i18n::tr(lang, Key::OnboardingUsernameLabel))
        .placeholder(i18n::tr(lang, Key::OnboardingUsernamePlaceholder), p.faint)
        .color(p.text_strong)
        .w_full()
        .h(44.0)
        .px(12.0)
        .radius(10.0)
        .fill(p.field)
        .border(1.0, if has_error { p.red } else { p.line })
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
        .gap(7.0)
        .child(text(i18n::tr(lang, Key::OnboardingUsernameLabel)).font(text_style::SMALL_MED).color(p.text))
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
                .font(text_style::SMALL_MED)
                .color(p.red_soft),
        );
    }

    let submit = row()
        .key("onboarding-submit")
        .role("button")
        .label(i18n::tr(lang, Key::OnboardingSubmitLabel))
        .focusable(true)
        .w_full()
        .h(46.0)
        .center()
        .gap(8.0)
        .radius(10.0)
        .fill(p.accent)
        .hover(p.accent_hover)
        .press(p.accent_hover)
        .motion(rune::tok::motion::SNAPPY)
        .on_press(|s: &mut LessState, tx: &mut Tx| s.submit_onboarding(tx))
        .child(
            text(i18n::tr(lang, Key::OnboardingSubmitText))
                .font(TextStyle::new(13.5, 700.0))
                .color(p.accent_ink)
                .a11y_hidden(),
        )
        .child(icon(Icon::ArrowRight, 15.0, p.accent_ink));

    let form = col()
        .key("onboarding-card")
        .w_full()
        .max_w(396.0)
        .gap(22.0)
        .child(
            col()
                .gap(6.0)
                .child(
                    text(i18n::tr(lang, Key::OnboardingTitle))
                        .font(TextStyle::new(26.0, 600.0).tracking(-0.6))
                        .color(p.text_strong),
                )
                .child(
                    text(i18n::tr(lang, Key::OnboardingSubtitle))
                        .font(text_style::SMALL)
                        .color(p.muted),
                ),
        )
        .child(preview)
        .child(fields)
        .child(submit)
        .child(el().w_full().h(1.0).fill(p.line_soft).a11y_hidden())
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
        .border_sides([0.0, 0.0, 0.0, 1.0], p.line_soft)
        .center()
        .padding(48.0)
        .child(form);

    row()
        .key("onboarding")
        .w_full()
        .h_full()
        .fill(p.bg)
        .child(left)
        .child(right)
}
