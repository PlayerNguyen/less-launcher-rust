//! Launch/stop play button.

use less_i18n::{self as i18n};
use less_launch::LaunchPhase;
use less_ui::text_style;
use less_ui::{Icon, Palette, control, elevation, icon, radius, spacing};
use rune::{Color, El, Tx, row, text};

use crate::state::LessState;

pub(super) fn play_button(
    s: &LessState,
    p: &Palette,
    has_instance: bool,
    phase: LaunchPhase,
) -> El {
    let lang = s.lang;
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
    play
}
