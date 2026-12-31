//! Instance picker popup anchored above the launch bar.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, Palette, icon, list_row, popover_panel, scrim, spacing};
use rune::{Align, Color, El, Side, Tx, row, text};

use super::instance_summary::instance_summary;
use crate::state::LessState;

/// Builds the overlay elements for the instance picker popup.
///
/// # Arguments
///
/// * `s` - Current launcher state with the instance list and selection.
/// * `p` - Active UI palette.
///
/// # Returns
///
/// A vector containing the dismiss scrim and the anchored instance menu panel.
///
/// # Examples
///
/// ```rust,ignore
/// let overlays = instance_menu(&state, &palette);
/// ```
pub fn instance_menu(s: &LessState, p: &Palette) -> Vec<El> {
    let lang = s.lang;
    let close_scrim = scrim("menu-scrim", |s: &mut LessState, tx: &mut Tx| {
        s.instance_menu_open = false;
        s.arm_timers(tx);
    });

    let mut menu = popover_panel(p, "instance-menu", 340.0, spacing::S1_5, spacing::PX)
        .role("menu")
        .label(i18n::tr(lang, Key::LaunchSelectInstance))
        .anchored("instance-trigger", Side::Top, Align::Start, spacing::S2)
        .on_escape(|s: &mut LessState, tx: &mut Tx| {
            s.instance_menu_open = false;
            s.arm_timers(tx);
        })
        .child(
            text(i18n::tr(lang, Key::LaunchSelectInstance))
                .font(text_style::CAPTION)
                .color(p.faint)
                .px(spacing::S2_5)
                .pt(spacing::S2)
                .pb(spacing::S1),
        );

    if s.instances.is_empty() {
        menu = menu.child(
            row()
                .key("menu-empty")
                .w_full()
                .padding(spacing::S2_5)
                .child(
                    text(i18n::tr(lang, Key::QuickEmpty))
                        .font(text_style::SM)
                        .color(p.muted),
                ),
        );
    }

    for inst in &s.instances {
        let selected = inst.id == s.selected_instance;
        let id = inst.id.clone();
        let hue = p.loader_color(inst.loader);
        menu = menu.child(
            list_row(p)
                .key(format!("menu-instance-{}", inst.id))
                .role("button")
                .label(i18n::tf(
                    lang,
                    Key::SelectInstanceLabel,
                    &[("name", &inst.name)],
                ))
                .focusable(true)
                .padding(spacing::S2_5)
                .gap(spacing::S2_5)
                .justify_between()
                .fill(if selected {
                    p.raised
                } else {
                    Color::TRANSPARENT
                })
                .on_press(move |s: &mut LessState, tx: &mut Tx| s.select_instance(&id, tx))
                .child(instance_summary(
                    p,
                    &inst.name,
                    &format!(
                        "{}  ·  MC {}  ·  {} GB",
                        i18n::loader_label(lang, inst.loader),
                        inst.version,
                        inst.ram_gb
                    ),
                    selected,
                    hue,
                    30.0,
                    14.0,
                ))
                .children(selected.then(|| icon(Icon::Check, 15.0, p.accent_bright))),
        );
    }
    vec![close_scrim, menu]
}
