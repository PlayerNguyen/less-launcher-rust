//! Settings view: RAM allocation, Java path, resolution, JVM arguments and console toggle.

use less_core::LogLevel;
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Palette};
use rune::{Align, El, TextStyle, Tx, col, row, text, text_input};

use crate::state::{LessState, ToastKind};
use crate::views::text_field;
use crate::widgets::{action_button, divider, section_header};

pub fn view(s: &LessState, p: &Palette) -> El {
    let inst = s.selected_instance();
    let mut kit = rune_kit::Kit::neutral(true);
    kit.c.bg_accent = p.accent;
    kit.c.border_focus = p.accent;

    let ram_value = inst.ram_gb;
    let ram_slider = rune_kit::Slider::new("ram-slider", ram_value as f32)
        .range(less_core::MIN_RAM_GB as f32..=less_core::MAX_RAM_GB as f32)
        .step(1.0)
        .fill()
        .label("Phân bổ bộ nhớ (RAM)")
        .hide_label()
        .value_text(format!("{ram_value} GB"))
        .on_change(|s: &mut LessState, v, _| s.set_ram(v))
        .build(&kit);

    let auto_switch = rune_kit::Switch::new(s.auto_console)
        .label("Tự động mở Nhật ký khi khởi chạy")
        .hide_label()
        .on_toggle_tx(|s: &mut LessState, tx: &mut Tx| s.toggle_auto_console(tx))
        .build(&kit);

    let ram_section = col()
        .key("settings-ram")
        .w_full()
        .gap(10.0)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(12.0)
                .child(
                    col()
                        .gap(2.0)
                        .child(text("Phân bổ bộ nhớ (RAM)").font(text_style::BODY_SEMIBOLD).color(p.text))
                        .child(
                            text("Dung lượng bộ nhớ tối đa (-Xmx) cấp cho trò chơi.")
                                .font(text_style::SMALL)
                                .color(p.text_muted),
                        ),
                )
                .child(
                    row()
                        .px(12.0)
                        .py(4.0)
                        .radius(8.0)
                        .fill(p.accent.alpha(0.10))
                        .border(1.0, p.accent.alpha(0.2))
                        .child(
                            text(format!("{ram_value} GB"))
                                .font(text_style::mono(18.0, 700.0))
                                .color(p.accent_hover),
                        ),
                ),
        )
        .child(ram_slider)
        .child(
            row()
                .w_full()
                .justify_between()
                .child(text("2 GB (Tối thiểu)").font(text_style::mono(10.0, 500.0)).color(p.text_faint))
                .child(text("6 GB (Khuyên dùng)").font(text_style::mono(10.0, 500.0)).color(p.text_faint))
                .child(text("16 GB (Tối đa)").font(text_style::mono(10.0, 500.0)).color(p.text_faint)),
        );

    let java_section = col()
        .key("settings-java")
        .w_full()
        .gap(8.0)
        .child(text("Đường dẫn Java Executable").font(text_style::BODY_SEMIBOLD).color(p.text))
        .child(
            row()
                .w_full()
                .center_y()
                .gap(8.0)
                .child(text_field(
                    p,
                    &s.java_path,
                    "java-path",
                    "Đường dẫn Java Executable",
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
        );

    let resolution_section = col()
        .key("settings-resolution")
        .w_full()
        .gap(8.0)
        .child(text("Độ phân giải cửa sổ").font(text_style::BODY_SEMIBOLD).color(p.text))
        .child(
            row()
                .gap(12.0)
                .child(res_field(
                    p,
                    &s.res_width,
                    "res-width",
                    "CHIỀU RỘNG (px)",
                    "1280",
                    |s: &mut LessState| &mut s.res_width,
                ))
                .child(res_field(
                    p,
                    &s.res_height,
                    "res-height",
                    "CHIỀU CAO (px)",
                    "720",
                    |s: &mut LessState| &mut s.res_height,
                )),
        );

    let jvm_section = col()
        .key("settings-jvm")
        .w_full()
        .gap(8.0)
        .child(text("Tham số JVM (Arguments)").font(text_style::BODY_SEMIBOLD).color(p.text))
        .child(
            text_input(&s.jvm_args, TextStyle::new(12.0, 400.0).mono())
                .key("jvm-args")
                .label("Tham số JVM (Arguments)")
                .placeholder("-XX:+UseG1GC ...", p.text_faint)
                .color(p.cyan)
                .w_full()
                .h(68.0)
                .px(10.0)
                .py(8.0)
                .radius(8.0)
                .fill(p.surface_900)
                .border(1.0, p.border)
                .focus_border(p.accent)
                .on_edit(|s: &mut LessState| &mut s.jvm_args),
        );

    let toggle_section = row()
        .key("settings-console-toggle")
        .w_full()
        .items_center()
        .justify_between()
        .gap(16.0)
        .child(
            col()
                .gap(2.0)
                .grow(1.0)
                .min_w(0.0)
                .child(
                    text("Tự động mở Nhật ký khi khởi chạy")
                        .font(text_style::BODY_SEMIBOLD)
                        .color(p.text),
                )
                .child(
                    text("Hiển thị cửa sổ terminal để theo dõi tiến trình load mod.")
                        .font(text_style::SMALL)
                        .color(p.text_muted),
                ),
        )
        .child(auto_switch);

    let card = col()
        .key("settings-card")
        .w_full()
        .radius(12.0)
        .fill(p.surface_800)
        .border(1.0, p.border_soft)
        .child(col().padding(20.0).child(ram_section))
        .child(divider(p))
        .child(col().padding(20.0).child(java_section))
        .child(divider(p))
        .child(col().padding(20.0).child(resolution_section))
        .child(divider(p))
        .child(col().padding(20.0).child(jvm_section))
        .child(divider(p))
        .child(col().padding(20.0).child(toggle_section));

    col()
        .key("view-settings")
        .w_full()
        .max_w(820.0)
        .gap(18.0)
        .child(section_header(
            p,
            "Cài đặt hệ thống",
            "Cấu hình mặc định cho Java, bộ nhớ RAM và tham số JVM.",
        ))
        .child(card)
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
        .gap(4.0)
        .child(text(label).font(text_style::mono(10.0, 500.0)).color(p.text_faint))
        .child(
            text_input(edit, TextStyle::new(12.0, 400.0).mono())
                .key(key)
                .label(label)
                .placeholder(placeholder, p.text_faint)
                .color(p.text)
                .w(160.0)
                .h(36.0)
                .px(10.0)
                .radius(8.0)
                .fill(p.surface_900)
                .border(1.0, p.border)
                .focus_border(p.accent)
                .align_y(Align::Center)
                .on_edit(lens),
        )
}

