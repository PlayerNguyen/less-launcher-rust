//! Launch bar: selected instance picker, launch status and play button.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, Palette, control, elevation, icon, progress_bar, radius, spacing};
use rune::{Color, El, Tx, col, el, row, text};

use crate::state::LessState;

pub(crate) fn launch_bar(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let phase = s.launch.phase();
    let inst = s.selected_instance();
    let has_instance = inst.is_some();
    let instance_name = inst
        .map(|instance| instance.name.clone())
        .unwrap_or_else(|| i18n::tr(lang, Key::LaunchNoInstance).to_string());

    let trigger = row()
        .key("instance-trigger")
        .role("button")
        .label(i18n::tr(lang, Key::LaunchSelectInstance))
        .focusable(true)
        .padding(spacing::S1_5)
        .gap(spacing::S2_5)
        .center_y()
        .radius(radius::XL)
        .hover(p.raised)
        .press(p.raised_2)
        .on_press(|s: &mut LessState, tx: &mut Tx| s.toggle_instance_menu(tx))
        .child(
            el().size(control::ICON_TILE, control::ICON_TILE)
                .radius(radius::LG)
                .center()
                .fill(p.raised)
                .border(control::BORDER, p.line_soft)
                .shrink()
                .child(icon(
                    Icon::Package,
                    17.0,
                    if has_instance {
                        p.accent_bright
                    } else {
                        p.faint
                    },
                )),
        )
        .child(
            col()
                .gap(spacing::PX)
                .min_w(0.0)
                .child(
                    text(i18n::tr(lang, Key::LaunchInstanceCaption))
                        .font(text_style::CAPTION)
                        .color(p.faint),
                )
                .child(
                    row()
                        .center_y()
                        .gap(spacing::S1)
                        .child(
                            text(instance_name)
                                .font(text_style::BASE_SEMIBOLD)
                                .color(p.text_strong)
                                .truncate(),
                        )
                        .child(icon(Icon::ChevronDown, 14.0, p.faint)),
                ),
        );

    let left = row().center_y().min_w(0.0).child(trigger);

    let running = phase.is_running();
    let busy = phase.is_busy();
    let (bg, hover, fg, glyph, shadow) = if !has_instance {
        (p.raised, p.raised, p.faint, Icon::Play, Color::TRANSPARENT)
    } else if running {
        (p.red, p.red_soft, p.bg_deep, Icon::Stop, p.red.alpha(0.16))
    } else if busy {
        (
            p.accent.alpha(0.22),
            p.accent.alpha(0.22),
            p.accent_bright,
            Icon::Play,
            Color::TRANSPARENT,
        )
    } else {
        (
            p.accent,
            p.accent_hover,
            p.accent_ink,
            Icon::Play,
            p.accent.alpha(0.22),
        )
    };
    let play_key = i18n::launch_button_label(lang, phase);
    let play = row()
        .key("play-btn")
        .role("button")
        .label(play_key)
        .focusable(true)
        .h(control::BUTTON_LG)
        .px(spacing::S5)
        .gap(spacing::S2)
        .center_y()
        .radius(radius::LG)
        .fill(bg)
        .border(
            control::BORDER,
            if busy {
                p.accent_line
            } else {
                Color::TRANSPARENT
            },
        )
        .hover(hover)
        .press(hover)
        .shadow(elevation::SHADOW_SM_Y, elevation::SHADOW_SM_BLUR, shadow)
        .motion(rune::tok::motion::SNAPPY)
        .on_press(|s: &mut LessState, tx: &mut Tx| s.handle_launch(tx))
        .child(icon(glyph, 14.0, fg))
        .child(
            text(play_key)
                .font(text_style::BUTTON_BOLD)
                .color(fg)
                .a11y_hidden(),
        );

    let progress_snapshot = s.launch.progress_snapshot();
    let show_progress = has_instance
        && phase.is_busy()
        && progress_snapshot.is_some_and(|snapshot| {
            snapshot.total_bytes > 0
                && matches!(
                    snapshot.stage,
                    less_launch::LaunchStage::Downloading
                        | less_launch::LaunchStage::Verifying
                        | less_launch::LaunchStage::Extracting
                        | less_launch::LaunchStage::Installing
                )
        });
    let status_label = if !has_instance {
        i18n::tr(lang, Key::LaunchNoInstance).to_string()
    } else if show_progress {
        progress_snapshot
            .map(|snapshot| i18n::launch_stage_label(lang, snapshot.stage).to_string())
            .unwrap_or_else(|| i18n::launch_status_label(lang, phase).to_string())
    } else {
        i18n::launch_status_label(lang, phase).to_string()
    };
    let status_detail = if show_progress {
        progress_snapshot
            .map(|snapshot| i18n::launch_progress_detail(lang, snapshot))
            .unwrap_or_default()
    } else {
        inst.map(|instance| format!("{} RAM  ·  JDK 21", instance.ram_label()))
            .unwrap_or_default()
    };
    let right = row()
        .center_y()
        .gap(spacing::S4)
        .child(
            col()
                .items_end()
                .gap(spacing::S0_5)
                .child(text(status_label).font(text_style::SM_MED).color(p.text))
                .child(text(status_detail).font(text_style::CAPTION).color(p.faint)),
        )
        .child(play);

    col()
        .key("launch-bar")
        .w_full()
        .fill(p.panel)
        .child(progress_bar(p, s.launch.progress(), spacing::S0_5))
        .child(
            row()
                .w_full()
                .h(control::LAUNCH_BAR)
                .px(spacing::S5)
                .center_y()
                .justify_between()
                .gap(spacing::S4)
                .child(left)
                .child(right),
        )
}
