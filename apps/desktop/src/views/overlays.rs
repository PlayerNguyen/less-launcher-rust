//! Overlays: instance picker popup, modal dialogs and toast stack.

use less_core::AccountKind;
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, dot, icon};
use rune::{Align, Color, El, Side, TextStyle, Tx, col, el, row, text};

use crate::state::{Dialog, LessState, ToastKind};
use crate::views::text_field;
use crate::widgets::action_button;

pub fn instance_menu(s: &LessState, p: &Palette) -> Vec<El> {
    let scrim = el()
        .key("menu-scrim")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .on_press(|s: &mut LessState, tx: &mut Tx| {
            s.instance_menu_open = false;
            s.arm_timers(tx);
        });

    let mut menu = col()
        .key("instance-menu")
        .role("menu")
        .label("Chọn phiên bản")
        .w(340.0)
        .padding(6.0)
        .gap(1.0)
        .radius(14.0)
        .fill(p.card)
        .border(1.0, p.line)
        .shadow(14.0, 36.0, Color::BLACK.alpha(0.5))
        .anchored("instance-trigger", Side::Top, Align::Start, 8.0)
        .on_escape(|s: &mut LessState, tx: &mut Tx| {
            s.instance_menu_open = false;
            s.arm_timers(tx);
        })
        .child(
            text("Chọn phiên bản")
                .font(text_style::CAPTION)
                .color(p.faint)
                .px(10.0)
                .pt(8.0)
                .pb(5.0),
        );

    for inst in &s.instances {
        let selected = inst.id == s.selected_instance;
        let id = inst.id.clone();
        let hue = p.loader_color(inst.loader);
        menu = menu.child(
            row()
                .key(format!("menu-instance-{}", inst.id))
                .role("button")
                .label(format!("Chọn {}", inst.name))
                .focusable(true)
                .w_full()
                .padding(9.0)
                .center_y()
                .justify_between()
                .gap(10.0)
                .radius(9.0)
                .fill(if selected { p.raised } else { Color::TRANSPARENT })
                .hover(p.card_hover)
                .on_press(move |s: &mut LessState, tx: &mut Tx| s.select_instance(&id, tx))
                .child(
                    row()
                        .center_y()
                        .gap(10.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(
                            el()
                                .size(30.0, 30.0)
                                .radius(8.0)
                                .center()
                                .fill(hue.alpha(0.13))
                                .shrink()
                                .child(icon(Icon::Box, 14.0, hue)),
                        )
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(1.0)
                                .child(
                                    text(inst.name.clone())
                                        .font(text_style::SMALL_SEMIBOLD)
                                        .color(if selected { p.text_strong } else { p.text })
                                        .truncate(),
                                )
                                .child(
                                    text(format!(
                                        "{}  ·  MC {}  ·  {} GB",
                                        inst.loader.label(),
                                        inst.version,
                                        inst.ram_gb
                                    ))
                                    .font(text_style::CAPTION)
                                    .color(p.faint)
                                    .truncate(),
                                ),
                        ),
                )
                .children(selected.then(|| icon(Icon::Check, 15.0, p.accent_bright))),
        );
    }
    vec![scrim, menu]
}

pub fn dialog(s: &LessState, p: &Palette) -> El {
    match s.dialog {
        Dialog::CreateInstance => create_instance_dialog(s, p),
        Dialog::AddAccount => add_account_dialog(s, p),
        Dialog::None => el(),
    }
}

fn backdrop(dialog: El) -> El {
    el()
        .key("dialog-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(0.55))
        .child(dialog)
}

fn dialog_shell(p: &Palette, key: &'static str, title: &str, subtitle: &str) -> El {
    col()
        .key(key)
        .role("dialog")
        .label(title)
        .w(440.0)
        .padding(24.0)
        .gap(18.0)
        .radius(16.0)
        .fill(p.card)
        .border(1.0, p.line)
        .shadow(18.0, 48.0, Color::BLACK.alpha(0.55))
        .modal(true, |s: &mut LessState| s.close_dialog())
        .child(
            row()
                .w_full()
                .items_start()
                .justify_between()
                .gap(12.0)
                .child(
                    col()
                        .gap(4.0)
                        .child(text(title).font(TextStyle::new(18.0, 600.0).tracking(-0.3)).color(p.text_strong))
                        .child(text(subtitle).font(text_style::SMALL.lh(18.0)).color(p.muted)),
                )
                .child(
                    el()
                        .key("dialog-close")
                        .role("button")
                        .label("Đóng")
                        .focusable(true)
                        .size(28.0, 28.0)
                        .center()
                        .radius(7.0)
                        .hover(p.raised)
                        .on_press(|s: &mut LessState, _tx: &mut Tx| s.close_dialog())
                        .child(icon(Icon::X, 15.0, p.muted)),
                ),
        )
}

fn field_label(p: &Palette, label: &str) -> El {
    text(label).font(text_style::SMALL_MED).color(p.text)
}

fn caption_label(p: &Palette, label: &str) -> El {
    text(label).font(text_style::CAPTION).color(p.muted)
}

fn create_instance_dialog(s: &LessState, p: &Palette) -> El {
    let name_input = text_field(
        p,
        &s.draft_name,
        "draft-name",
        "Tên phiên bản",
        "Ví dụ: Survival 1.21",
        TextStyle::new(13.0, 400.0),
        |s: &mut LessState| &mut s.draft_name,
    )
    .w_full()
    .autofocus()
    .on_submit(|s: &mut LessState, tx: &mut Tx| s.submit_create_instance(tx));

    let version_input = text_field(
        p,
        &s.draft_version,
        "draft-version",
        "Phiên bản Minecraft",
        "1.21.4",
        TextStyle::new(13.0, 400.0),
        |s: &mut LessState| &mut s.draft_version,
    )
    .w_full()
    .on_submit(|s: &mut LessState, tx: &mut Tx| s.submit_create_instance(tx));

    let mut body = dialog_shell(
        p,
        "dialog-create-instance",
        "Tạo phiên bản mới",
        "Một cấu hình Minecraft độc lập với mod loader và dung lượng riêng.",
    )
    .child(col().w_full().gap(6.0).child(field_label(p, "Tên phiên bản")).child(name_input))
    .child(
        col()
            .w_full()
            .gap(6.0)
            .child(field_label(p, "Phiên bản Minecraft"))
            .child(version_input),
    )
    .child(
        row()
            .w_full()
            .gap(12.0)
            .child(
                col()
                    .gap(6.0)
                    .child(caption_label(p, "Mod loader"))
                    .child(action_button(
                        p,
                        "draft-loader",
                        s.draft_loader.label(),
                        None,
                        ButtonKind::Secondary,
                        ButtonSize::Regular,
                        |s: &mut LessState, _tx: &mut Tx| s.cycle_draft_loader(),
                    )),
            )
            .child(
                col()
                    .gap(6.0)
                    .child(caption_label(p, "RAM mặc định"))
                    .child(
                        row()
                            .h(36.0)
                            .px(14.0)
                            .center_y()
                            .radius(9.0)
                            .fill(p.field)
                            .border(1.0, p.line)
                            .child(
                                text(format!("{} GB", less_core::DEFAULT_RAM_GB))
                                    .font(text_style::SMALL_MED)
                                    .color(p.muted),
                            ),
                    ),
            ),
    )
    .child(
        text("Bạn có thể tinh chỉnh RAM và tham số JVM sau khi tạo trong Cài đặt.")
            .w_full()
            .wrap()
            .font(text_style::SMALL.lh(18.0))
            .color(p.faint),
    );

    if let Some(error) = &s.dialog_error {
        body = body.child(text(error.clone()).font(text_style::SMALL_MED).color(p.red_soft));
    }

    body = body.child(
        row()
            .w_full()
            .justify_end()
            .gap(8.0)
            .child(action_button(
                p,
                "dialog-cancel",
                "Hủy",
                None,
                ButtonKind::Ghost,
                ButtonSize::Regular,
                |s: &mut LessState, _tx: &mut Tx| s.close_dialog(),
            ))
            .child(action_button(
                p,
                "dialog-create",
                "Tạo phiên bản",
                Some(Icon::Plus),
                ButtonKind::Primary,
                ButtonSize::Regular,
                |s: &mut LessState, tx: &mut Tx| s.submit_create_instance(tx),
            )),
    );
    backdrop(body)
}

fn add_account_dialog(s: &LessState, p: &Palette) -> El {
    let username_input = text_field(
        p,
        &s.draft_username,
        "draft-username",
        "Tên tài khoản",
        "Ví dụ: Steve_VN",
        TextStyle::new(13.0, 400.0),
        |s: &mut LessState| &mut s.draft_username,
    )
    .w_full()
    .autofocus()
    .on_submit(|s: &mut LessState, tx: &mut Tx| s.submit_add_account(tx));

    let note = match s.draft_account_kind {
        AccountKind::Offline => "Hồ sơ Offline chỉ lưu trên thiết bị này.",
        AccountKind::Microsoft => "Đăng nhập Microsoft sẽ mở luồng OAuth (mô phỏng trong MVP).",
    };
    let (kind_color, kind_text) = match s.draft_account_kind {
        AccountKind::Microsoft => (p.accent_bright, "Microsoft"),
        AccountKind::Offline => (p.amber, "Offline"),
    };

    let mut body = dialog_shell(
        p,
        "dialog-add-account",
        "Thêm tài khoản",
        "Tạo hồ sơ mới hoặc kết nối tài khoản Microsoft.",
    )
    .child(col().w_full().gap(6.0).child(field_label(p, "Tên tài khoản")).child(username_input))
    .child(
        col()
            .w_full()
            .gap(6.0)
            .child(caption_label(p, "Loại tài khoản"))
            .child(
                row()
                    .center_y()
                    .gap(10.0)
                    .child(action_button(
                        p,
                        "draft-account-kind",
                        s.draft_account_kind.label(),
                        None,
                        ButtonKind::Secondary,
                        ButtonSize::Regular,
                        |s: &mut LessState, _tx: &mut Tx| s.cycle_draft_account_kind(),
                    ))
                    .child(
                        row()
                            .center_y()
                            .gap(6.0)
                            .child(dot(kind_color, 6.0))
                            .child(
                                text(format!("{kind_text} · nhấn để chuyển"))
                                    .font(text_style::CAPTION)
                                    .color(p.faint),
                            ),
                    ),
            )
            .child(text(note).w_full().wrap().font(text_style::SMALL.lh(18.0)).color(p.muted)),
    );

    if let Some(error) = &s.dialog_error {
        body = body.child(text(error.clone()).font(text_style::SMALL_MED).color(p.red_soft));
    }

    body = body.child(
        row()
            .w_full()
            .justify_end()
            .gap(8.0)
            .child(action_button(
                p,
                "dialog-cancel",
                "Hủy",
                None,
                ButtonKind::Ghost,
                ButtonSize::Regular,
                |s: &mut LessState, _tx: &mut Tx| s.close_dialog(),
            ))
            .child(action_button(
                p,
                "dialog-add-account-submit",
                "Thêm tài khoản",
                Some(Icon::Plus),
                ButtonKind::Primary,
                ButtonSize::Regular,
                |s: &mut LessState, tx: &mut Tx| s.submit_add_account(tx),
            )),
    );
    backdrop(body)
}

pub fn toasts(s: &LessState, p: &Palette) -> El {
    let mut layer = col()
        .key("toast-layer")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .justify_end()
        .items_end()
        .pt(24.0)
        .pb(104.0)
        .px(24.0)
        .gap(8.0)
        .inert()
        .a11y_hidden();
    for toast in &s.toasts {
        let color = match toast.kind {
            ToastKind::Info => p.cyan,
            ToastKind::Success => p.accent_bright,
            ToastKind::Warning => p.amber,
        };
        layer = layer.child(
            row()
                .key(format!("toast-{}", toast.id))
                .px(14.0)
                .py(10.0)
                .center_y()
                .gap(9.0)
                .radius(10.0)
                .fill(p.card)
                .border(1.0, p.line)
                .shadow(8.0, 24.0, Color::BLACK.alpha(0.45))
                .child(dot(color, 6.0))
                .child(text(toast.message.clone()).font(text_style::SMALL_MED).color(p.text_strong)),
        );
    }
    layer
}
