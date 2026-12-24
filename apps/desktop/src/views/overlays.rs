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
        .w(330.0)
        .padding(6.0)
        .gap(2.0)
        .radius(12.0)
        .fill(p.surface_800)
        .border(1.0, p.border)
        .shadow(12.0, 32.0, Color::BLACK.alpha(0.55))
        .anchored("instance-trigger", Side::Top, Align::Start, 8.0)
        .on_escape(|s: &mut LessState, tx: &mut Tx| {
            s.instance_menu_open = false;
            s.arm_timers(tx);
        })
        .child(
            text("CHỌN PHIÊN BẢN")
                .font(text_style::mono(10.0, 600.0))
                .color(p.text_faint)
                .px(10.0)
                .pt(6.0)
                .pb(4.0),
        );

    for inst in &s.instances {
        let selected = inst.id == s.selected_instance;
        let id = inst.id.clone();
        menu = menu.child(
            row()
                .key(format!("menu-instance-{}", inst.id))
                .role("button")
                .label(format!("Chọn {}", inst.name))
                .focusable(true)
                .w_full()
                .padding(10.0)
                .center_y()
                .justify_between()
                .gap(8.0)
                .radius(8.0)
                .fill(if selected { p.accent.alpha(0.12) } else { Color::TRANSPARENT })
                .hover(p.surface_700)
                .on_press(move |s: &mut LessState, tx: &mut Tx| s.select_instance(&id, tx))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text(inst.name.clone())
                                .font(text_style::SMALL_SEMIBOLD)
                                .color(p.text)
                                .truncate(),
                        )
                        .child(
                            text(format!("{} • MC {} • {} GB", inst.loader.label(), inst.version, inst.ram_gb))
                                .font(text_style::mono(10.0, 500.0))
                                .color(p.text_faint)
                                .truncate(),
                        ),
                )
                .children(selected.then(|| icon(Icon::Check, 15.0, p.accent_hover))),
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
        .fill(Color::BLACK.alpha(0.45))
        .child(dialog)
}

fn dialog_shell(p: &Palette, key: &'static str, title: &str) -> El {
    col()
        .key(key)
        .role("dialog")
        .label(title)
        .w(440.0)
        .padding(24.0)
        .gap(14.0)
        .radius(14.0)
        .fill(p.surface_800)
        .border(1.0, p.border)
        .shadow(14.0, 40.0, Color::BLACK.alpha(0.6))
        .modal(true, |s: &mut LessState| s.close_dialog())
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(text(title).font(TextStyle::new(18.0, 700.0)).color(p.text_strong))
                .child(
                    el()
                        .key("dialog-close")
                        .role("button")
                        .label("Đóng")
                        .focusable(true)
                        .size(28.0, 28.0)
                        .center()
                        .radius(6.0)
                        .hover(p.surface_700)
                        .on_press(|s: &mut LessState, _tx: &mut Tx| s.close_dialog())
                        .child(icon(Icon::X, 14.0, p.text_muted)),
                ),
        )
}

fn field_label(p: &Palette, label: &str) -> El {
    text(label).font(text_style::SMALL_SEMIBOLD).color(p.text)
}

fn caption_label(p: &Palette, label: &str) -> El {
    text(label).font(text_style::mono(10.0, 600.0)).color(p.text_faint)
}

fn create_instance_dialog(s: &LessState, p: &Palette) -> El {
    let name_input = text_field(
        p,
        &s.draft_name,
        "draft-name",
        "Tên phiên bản",
        "Ví dụ: Survival 1.21",
        TextStyle::new(12.0, 400.0),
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
        TextStyle::new(12.0, 400.0),
        |s: &mut LessState| &mut s.draft_version,
    )
    .w_full()
    .on_submit(|s: &mut LessState, tx: &mut Tx| s.submit_create_instance(tx));

    let mut body = dialog_shell(p, "dialog-create-instance", "Tạo phiên bản mới")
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
                        .child(caption_label(p, "MOD LOADER"))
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
                        .child(caption_label(p, "RAM"))
                        .child(
                            row()
                                .h(34.0)
                                .px(12.0)
                                .center_y()
                                .radius(8.0)
                                .fill(p.surface_900)
                                .border(1.0, p.border)
                                .child(
                                    text(format!("{} GB (mặc định)", less_core::DEFAULT_RAM_GB))
                                        .font(text_style::mono(12.0, 500.0))
                                        .color(p.text_muted),
                                ),
                        ),
                ),
        )
        .child(
            text("Bạn có thể tinh chỉnh RAM và tham số JVM sau khi tạo trong Cài đặt.")
                .w_full()
                .wrap()
                .font(text_style::CAPTION)
                .color(p.text_faint),
        );

    if let Some(error) = &s.dialog_error {
        body = body.child(text(error.clone()).font(text_style::SMALL_SEMIBOLD).color(p.rose_soft));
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
                ButtonKind::Secondary,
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
        TextStyle::new(12.0, 400.0),
        |s: &mut LessState| &mut s.draft_username,
    )
    .w_full()
    .autofocus()
    .on_submit(|s: &mut LessState, tx: &mut Tx| s.submit_add_account(tx));

    let note = match s.draft_account_kind {
        AccountKind::Offline => "Tài khoản Offline chỉ lưu cục bộ, phù hợp cho môi trường nội bộ.",
        AccountKind::Microsoft => "Đăng nhập Microsoft (OAuth được mô phỏng trong bản MVP).",
    };

    let mut body = dialog_shell(p, "dialog-add-account", "Thêm tài khoản")
        .child(col().w_full().gap(6.0).child(field_label(p, "Tên tài khoản")).child(username_input))
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(caption_label(p, "LOẠI TÀI KHOẢN"))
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
                                .child(dot(if s.draft_account_kind == AccountKind::Microsoft { p.accent } else { p.amber }, 6.0))
                                .child(text("Nhấn để chuyển loại tài khoản").font(text_style::CAPTION).color(p.text_faint)),
                        ),
                )
                .child(text(note).w_full().wrap().font(text_style::CAPTION).color(p.text_muted)),
        );

    if let Some(error) = &s.dialog_error {
        body = body.child(text(error.clone()).font(text_style::SMALL_SEMIBOLD).color(p.rose_soft));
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
                ButtonKind::Secondary,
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
        let (border, color) = match toast.kind {
            ToastKind::Info => (p.cyan.alpha(0.4), p.cyan),
            ToastKind::Success => (p.accent.alpha(0.4), p.accent_hover),
            ToastKind::Warning => (p.amber.alpha(0.4), p.amber),
        };
        layer = layer.child(
            row()
                .key(format!("toast-{}", toast.id))
                .px(16.0)
                .py(10.0)
                .radius(10.0)
                .fill(p.surface_850)
                .border(1.0, border)
                .shadow(8.0, 24.0, Color::BLACK.alpha(0.45))
                .child(
                    text(toast.message.clone())
                        .font(text_style::SMALL_SEMIBOLD)
                        .color(color),
                ),
        );
    }
    layer
}

