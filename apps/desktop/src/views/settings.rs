//! Settings view: grouped, quiet preference cards.

use less_core::LogLevel;
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Palette};
use rune::{Align, El, TextStyle, Tx, col, row, text, text_input};

use crate::state::{LessState, ToastKind};
use crate::views::text_field;
use crate::widgets::{action_button, divider, section_header};

pub fn view(s: &LessState, p: &Palette) -> El {
    let inst = s.selected_instance();
    let ram_value = inst.ram_gb;
    let mut kit = rune_kit::Kit::neutral(true);
    kit.c.bg_accent = p.accent_hover;
    kit.c.border_focus = p.accent_bright;

    let ram_slider = rune_kit::Slider::new("ram-slider", ram_value as f32)
        .range(less_core::MIN_RAM_GB as f32..=less_core::MAX_RAM_GB as f32)
        .step(1.0)
        .fill()
        .label("Bộ nhớ cấp cho trò chơi")
        .hide_label()
        .value_text(format!("{ram_value} GB"))
        .on_change(|s: &mut LessState, v, _| s.set_ram(v))
        .build(&kit);

    let auto_switch = rune_kit::Switch::new(s.auto_console)
        .label("Tự động mở Nhật ký khi khởi chạy")
        .hide_label()
        .on_toggle_tx(|s: &mut LessState, tx: &mut Tx| s.toggle_auto_console(tx))
        .build(&kit);

    // --- Performance ---
    let ram_card = col()
        .key("settings-ram")
        .w_full()
        .radius(14.0)
        .fill(p.card)
        .border(1.0, p.line_soft)
        .child(
            col()
                .w_full()
                .px(18.0)
                .pt(16.0)
                .pb(14.0)
                .gap(12.0)
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap(12.0)
                        .child(
                            col()
                                .gap(3.0)
                                .child(
                                    text("Bộ nhớ cấp cho trò chơi")
                                        .font(text_style::BODY_SEMIBOLD)
                                        .color(p.text_strong),
                                )
                                .child(
                                    text("Dung lượng tối đa (-Xmx) dành cho Minecraft.")
                                        .font(text_style::SMALL)
                                        .color(p.muted),
                                ),
                        )
                        .child(
                            row()
                                .center_y()
                                .gap(3.0)
                                .child(
                                    text(format!("{ram_value}"))
                                        .font(TextStyle::new(26.0, 700.0).tracking(-0.6))
                                        .color(p.text_strong),
                                )
                                .child(text("GB").font(text_style::SMALL_MED).color(p.muted)),
                        ),
                )
                .child(ram_slider)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .child(text("2 GB").font(text_style::CAPTION).color(p.faint))
                        .child(text("Khuyên dùng: 6 GB").font(text_style::CAPTION).color(p.faint))
                        .child(text("16 GB").font(text_style::CAPTION).color(p.faint)),
                ),
        );

    // --- Java ---
    let java_card = col()
        .key("settings-java")
        .w_full()
        .radius(14.0)
        .fill(p.card)
        .border(1.0, p.line_soft)
        .child(
            col()
                .w_full()
                .px(18.0)
                .py(16.0)
                .gap(8.0)
                .child(
                    text("Đường dẫn Java")
                        .font(text_style::BODY_SEMIBOLD)
                        .color(p.text_strong),
                )
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .gap(8.0)
                        .child(text_field(
                            p,
                            &s.java_path,
                            "java-path",
                            "Đường dẫn Java",
                            "/usr/lib/jvm/java-21-openjdk/bin/java",
                            text_style::mono(12.0, 400.0),
                            |s: &mut LessState| &mut s.java_path,
                        ))
                        .child(action_button(
                            p,
                            "java-detect",
                            "Tự tìm",
                            None,
                            ButtonKind::Secondary,
                            ButtonSize::Regular,
                            |s: &mut LessState, tx: &mut Tx| {
                                s.add_log(LogLevel::Info, "[System] Auto-detected OpenJDK 21.0.5 LTS (64-bit)");
                                s.toast("Đã tự động phát hiện JDK 21", ToastKind::Success);
                                s.arm_timers(tx);
                            },
                        )),
                ),
        )
        .child(divider(p))
        .child(
            col()
                .key("settings-jvm")
                .w_full()
                .px(18.0)
                .py(16.0)
                .gap(8.0)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .justify_between()
                        .child(
                            text("Tham số JVM")
                                .font(text_style::BODY_SEMIBOLD)
                                .color(p.text_strong),
                        )
                        .child(
                            text("-Xmx được thêm tự động")
                                .font(text_style::CAPTION)
                                .color(p.faint),
                        ),
                )
                .child(
                    text_input(&s.jvm_args, TextStyle::new(12.0, 400.0).mono())
                        .key("jvm-args")
                        .label("Tham số JVM")
                        .placeholder("-XX:+UseG1GC ...", p.faint)
                        .color(p.text)
                        .w_full()
                        .h(72.0)
                        .px(11.0)
                        .py(9.0)
                        .radius(9.0)
                        .fill(p.field)
                        .border(1.0, p.line)
                        .focus_border(p.accent_bright)
                        .on_edit(|s: &mut LessState| &mut s.jvm_args),
                ),
        );

    // --- Display ---
    let display_card = col()
        .key("settings-resolution")
        .w_full()
        .radius(14.0)
        .fill(p.card)
        .border(1.0, p.line_soft)
        .child(
            col()
                .w_full()
                .px(18.0)
                .py(16.0)
                .gap(10.0)
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            text("Kích thước cửa sổ trò chơi")
                                .font(text_style::BODY_SEMIBOLD)
                                .color(p.text_strong),
                        )
                        .child(
                            text("Độ phân giải cửa sổ Minecraft khi khởi chạy.")
                                .font(text_style::SMALL)
                                .color(p.muted),
                        ),
                )
                .child(
                    row()
                        .gap(14.0)
                        .child(res_field(
                            p,
                            &s.res_width,
                            "res-width",
                            "Chiều rộng",
                            "1280",
                            |s: &mut LessState| &mut s.res_width,
                        ))
                        .child(res_field(
                            p,
                            &s.res_height,
                            "res-height",
                            "Chiều cao",
                            "720",
                            |s: &mut LessState| &mut s.res_height,
                        )),
                ),
        );

    // --- Launch behaviour ---
    let launch_card = col()
        .key("settings-console-toggle")
        .w_full()
        .radius(14.0)
        .fill(p.card)
        .border(1.0, p.line_soft)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(16.0)
                .px(18.0)
                .py(16.0)
                .child(
                    col()
                        .gap(3.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(
                            text("Tự động mở Nhật ký khi khởi chạy")
                                .font(text_style::BODY_SEMIBOLD)
                                .color(p.text_strong),
                        )
                        .child(
                            text("Chuyển sang tab Nhật ký để theo dõi tiến trình tải mod.")
                                .font(text_style::SMALL)
                                .color(p.muted),
                        ),
                )
                .child(auto_switch),
        );

    col()
        .key("view-settings")
        .w_full()
        .max_w(800.0)
        .gap(22.0)
        .child(section_header(
            p,
            "Cài đặt",
            "Cấu hình mặc định cho Java, bộ nhớ và trải nghiệm khởi chạy.",
        ))
        .child(group(p, "Hiệu năng", ram_card))
        .child(group(p, "Java", java_card))
        .child(group(p, "Hiển thị", display_card))
        .child(group(p, "Khởi chạy", launch_card))
}

fn group(p: &Palette, title: &str, content: El) -> El {
    col()
        .w_full()
        .gap(8.0)
        .child(
            text(title)
                .font(text_style::SMALL_MED)
                .color(p.muted)
                .pl(2.0),
        )
        .child(content)
}

fn res_field<S: 'static>(
    p: &Palette,
    edit: &rune::TextEdit,
    key: &'static str,
    label: &str,
    placeholder: &str,
    lens: for<'a> fn(&'a mut S) -> &'a mut rune::TextEdit,
) -> El {
    col()
        .gap(5.0)
        .child(text(label).font(text_style::CAPTION).color(p.muted))
        .child(
            row()
                .center_y()
                .gap(6.0)
                .child(
                    text_input(edit, TextStyle::new(12.5, 500.0).mono())
                        .key(key)
                        .label(label)
                        .placeholder(placeholder, p.faint)
                        .color(p.text)
                        .w(148.0)
                        .h(38.0)
                        .px(11.0)
                        .radius(9.0)
                        .fill(p.field)
                        .border(1.0, p.line)
                        .focus_border(p.accent_bright)
                        .align_y(Align::Center)
                        .on_edit(lens),
                )
                .child(text("px").font(text_style::CAPTION).color(p.faint)),
        )
}
