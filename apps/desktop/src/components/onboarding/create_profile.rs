//! First-run create-profile form kept alongside the saved profile picker.

use less_core::initials_of;
use less_i18n::{self as i18n, Key};
use less_ui::{Icon, Palette, control, icon, radius, spacing, text_style};
use rune::{Align, El, Tx, col, el, row, text, text_input};

use super::profile_preview::profile_preview;
use crate::state::LessState;

/// Builds the onboarding create-profile form with live preview, username input and submit button.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the draft username and onboarding error.
/// * `p` - Resolved theme palette used for styling.
///
/// # Returns
///
/// The create-profile card column element.
///
/// # Examples
///
/// ```rust,ignore
/// let form = create_profile(&state, &palette);
/// ```
pub(super) fn create_profile(s: &LessState, p: &Palette) -> El {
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
    let preview = profile_preview(lang, p, &preview_name, &initials, typed.is_empty());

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

    col()
        .key("onboarding-card")
        .w_full()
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
        )
}
