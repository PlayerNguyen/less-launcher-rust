//! Accounts view: switch active account and add Offline/Microsoft accounts.

use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Icon, Palette};
use rune::{El, Tx, col, row, text};

use crate::state::{Dialog, LessState};
use crate::views::grid_rows;
use crate::widgets::{action_button, section_header};

pub fn view(s: &LessState, p: &Palette) -> El {
    let cells = grid_rows(&s.accounts, 2, 16.0, |idx, acc| account_card(s, p, idx, acc));
    col()
        .key("view-accounts")
        .w_full()
        .gap(18.0)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(16.0)
                .child(section_header(
                    p,
                    "Tài khoản",
                    "Chuyển đổi giữa tài khoản Microsoft chính thức và Offline (nội bộ).",
                ))
                .child(action_button(
                    p,
                    "account-add",
                    "Thêm tài khoản",
                    Some(Icon::UserPlus),
                    ButtonKind::Primary,
                    ButtonSize::Regular,
                    |s: &mut LessState, tx: &mut Tx| {
                        s.open_dialog(Dialog::AddAccount);
                        s.arm_timers(tx);
                    },
                )),
        )
        .child(col().w_full().gap(16.0).children(cells))
}

fn account_card(s: &LessState, p: &Palette, idx: usize, acc: &less_core::Account) -> El {
    let active = idx == s.active_account;
    let border = if active { p.accent.alpha(0.6) } else { p.border_soft };
    let trailing: El = if active {
        row()
            .px(8.0)
            .py(2.0)
            .radius(9999.0)
            .fill(p.accent.alpha(0.15))
            .border(1.0, p.accent.alpha(0.3))
            .child(
                text("Đang dùng")
                    .font(text_style::mono(10.0, 600.0))
                    .color(p.accent_hover),
            )
    } else {
        text("Chọn").font(text_style::SMALL).color(p.text_faint)
    };

    row()
        .key(format!("account-card-{}", acc.id))
        .role("button")
        .label(format!("Dùng tài khoản {}", acc.username))
        .focusable(true)
        .w_full()
        .padding(16.0)
        .center_y()
        .justify_between()
        .gap(12.0)
        .radius(12.0)
        .fill(p.surface_800)
        .border(1.0, border)
        .hover(p.surface_700.alpha(0.45))
        .motion(rune::tok::motion::SNAPPY)
        .on_press(move |s: &mut LessState, tx: &mut Tx| s.switch_account(idx, tx))
        .child(
            row()
                .center_y()
                .gap(12.0)
                .grow(1.0)
                .min_w(0.0)
                .child(
                    row()
                        .size(44.0, 44.0)
                        .center()
                        .radius(8.0)
                        .fill(p.surface_700)
                        .border(1.0, p.surface_600)
                        .shrink()
                        .child(
                            text(acc.initials())
                                .font(text_style::mono(13.0, 700.0))
                                .color(p.accent_hover),
                        ),
                )
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(text(acc.username.clone()).font(text_style::BODY_SEMIBOLD).color(p.text).truncate())
                        .child(
                            text(format!("{} • {}", acc.kind.label(), acc.short_uuid()))
                                .font(text_style::mono(10.0, 500.0))
                                .color(p.text_muted)
                                .truncate(),
                        ),
                ),
        )
        .child(trailing)
}

