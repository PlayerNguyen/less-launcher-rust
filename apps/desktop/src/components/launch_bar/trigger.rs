//! Selected-instance trigger in the launch bar.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, Palette, control, icon, radius, spacing};
use rune::{El, Tx, col, el, row, text};

use crate::state::LessState;

/// Builds the selected-instance trigger button shown on the left of the launch bar.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the language and selected instance.
/// * `p` - Resolved theme palette used for styling.
///
/// # Returns
///
/// A focusable row element that toggles the instance selection menu when pressed.
///
/// # Examples
///
/// ```rust,ignore
/// let trigger = instance_trigger(&state, &palette);
/// ```
pub(super) fn instance_trigger(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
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
    trigger
}
