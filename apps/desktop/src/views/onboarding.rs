//! First-run onboarding: choose a username and create the local profile.

use less_core::initials_of;
use less_ui::text_style;
use less_ui::{Icon, Palette, icon};
use rune::{Align, El, TextStyle, Tx, col, el, row, text, text_input};

use crate::state::LessState;
use crate::widgets::{logo_mark, version_badge};

pub fn view(s: &LessState, p: &Palette) -> El {
    let typed = s.draft_username.text.trim();
    let preview_name = if typed.is_empty() { "Chưa đặt tên".to_string() } else { typed.to_string() };
    let initials = if typed.is_empty() { "?".to_string() } else { initials_of(typed) };

    let preview = row()
        .w_full()
        .padding(14.0)
        .center_y()
        .gap(12.0)
        .radius(12.0)
        .fill(p.surface_850)
        .border(1.0, p.border_soft)
        .child(
            el()
                .size(48.0, 48.0)
                .radius(10.0)
                .center()
                .fill(p.accent.alpha(0.18))
                .border(1.0, p.accent.alpha(0.35))
                .shrink()
                .child(
                    text(initials)
                        .font(text_style::mono(16.0, 700.0))
                        .color(p.accent_hover),
                ),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(preview_name)
                        .font(text_style::BODY_SEMIBOLD)
                        .color(p.text)
                        .truncate(),
                )
                .child(
                    text("Hồ sơ Offline • Lưu cục bộ trên máy này")
                        .font(text_style::mono(10.0, 500.0))
                        .color(p.text_faint),
                ),
        );

    let mut input = text_input(&s.draft_username, TextStyle::new(13.0, 500.0))
        .key("onboarding-username")
        .label("Username")
        .placeholder("Ví dụ: Steve_VN", p.text_faint)
        .color(p.text)
        .w_full()
        .h(42.0)
        .px(12.0)
        .radius(8.0)
        .fill(p.surface_900)
        .border(1.0, if s.onboarding_error.is_some() { p.rose } else { p.border })
        .focus_border(if s.onboarding_error.is_some() { p.rose } else { p.accent })
        .align_y(Align::Center)
        .autofocus()
        .on_edit(|s: &mut LessState| &mut s.draft_username)
        .on_input_change(|s: &mut LessState, _| {
            if s.onboarding_error.is_some() {
                s.onboarding_error = None;
            }
        })
        .on_submit(|s: &mut LessState, tx: &mut Tx| s.submit_onboarding(tx));
    if s.onboarding_error.is_some() {
        input = input.invalid(true).described_by("onboarding-error");
    }

    let mut fields = col()
        .w_full()
        .gap(6.0)
        .child(text("Username").font(text_style::SMALL_SEMIBOLD).color(p.text))
        .child(input)
        .child(
            text("3–16 ký tự, chỉ gồm chữ cái, chữ số và dấu gạch dưới.")
                .font(text_style::CAPTION)
                .color(p.text_faint),
        );
    if let Some(error) = &s.onboarding_error {
        fields = fields.child(
            text(error.clone())
                .key("onboarding-error")
                .font(text_style::SMALL_SEMIBOLD)
                .color(p.rose_soft),
        );
    }

    let submit = row()
        .key("onboarding-submit")
        .role("button")
        .label("Tạo hồ sơ và bắt đầu")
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
        .shadow(8.0, 20.0, p.accent.alpha(0.22))
        .on_press(|s: &mut LessState, tx: &mut Tx| s.submit_onboarding(tx))
        .child(icon(Icon::Play, 15.0, p.surface_950))
        .child(
            text("Tạo hồ sơ & bắt đầu")
                .font(text_style::mono(13.0, 700.0))
                .color(p.surface_950)
                .a11y_hidden(),
        );

    let card = col()
        .key("onboarding-card")
        .w(560.0)
        .padding(28.0)
        .gap(18.0)
        .radius(16.0)
        .fill(p.surface_800)
        .border(1.0, p.border)
        .shadow(16.0, 48.0, rune::Color::BLACK.alpha(0.45))
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    row()
                        .center_y()
                        .gap(8.0)
                        .child(
                            el()
                                .px(8.0)
                                .py(2.0)
                                .radius(9999.0)
                                .fill(p.accent.alpha(0.15))
                                .border(1.0, p.accent.alpha(0.3))
                                .child(
                                    text("HỒ SƠ ĐẦU TIÊN")
                                        .font(text_style::mono(10.0, 600.0))
                                        .color(p.accent_hover),
                                ),
                        )
                        .child(
                            text("Bạn có thể thêm tài khoản Microsoft sau.")
                                .font(text_style::CAPTION)
                                .color(p.text_faint),
                        ),
                ),
        )
        .child(preview)
        .child(fields)
        .child(submit);

    let brand = row()
        .center_y()
        .gap(10.0)
        .child(logo_mark(p, 28.0))
        .child(text("LESS LAUNCHER").font(text_style::BRAND).color(p.text_strong))
        .child(version_badge(p));

    let header = col()
        .items_center()
        .gap(8.0)
        .child(brand)
        .child(text("Chào mừng đến Less Launcher").font(text_style::HERO).color(p.text_strong).align(Align::Center))
        .child(
            text("Tạo hồ sơ người chơi để bắt đầu chơi Minecraft.")
                .font(text_style::BODY)
                .color(p.text_muted)
                .align(Align::Center),
        );

    el()
        .key("onboarding")
        .w_full()
        .h_full()
        .center()
        .fill(p.surface_900)
        .clip_rounded(0.0)
        .child(
            row()
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .inert()
                .a11y_hidden()
                .child(el().size(420.0, 420.0).radius(210.0).fill(p.accent.alpha(0.08)).absolute(-120.0, -140.0))
                .child(el().size(360.0, 360.0).radius(180.0).fill(p.cyan.alpha(0.07)).absolute(1040.0, 560.0)),
        )
        .child(
            col()
                .items_center()
                .gap(26.0)
                .child(header)
                .child(card)
                .child(
                    text("Thông tin hồ sơ được lưu trên thiết bị của bạn.")
                        .font(text_style::CAPTION)
                        .color(p.text_faint),
                ),
        )
}
