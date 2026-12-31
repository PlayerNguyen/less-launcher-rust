//! Instance settings navigation embedded in the titlebar.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, IconButtonKind, Palette, icon_button, spacing};
use rune::{El, row, text};

use crate::state::LessState;

/// Builds the instance settings breadcrumb and back button for the title bar.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the language and selected instance.
/// * `p` - Resolved color palette for the active theme.
///
/// # Returns
///
/// A row element with the back button and the "Instances / <name> / Settings" breadcrumb.
///
/// # Examples
///
/// ```rust,ignore
/// let nav = instance_nav(&state, &p);
/// ```
pub(super) fn instance_nav(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let instance_name = s
        .selected_instance()
        .map(|instance| instance.name.clone())
        .unwrap_or_default();
    let back = icon_button(
        p,
        "titlebar-instance-back",
        i18n::tr(lang, Key::InstanceSettingsBack),
        Icon::ArrowLeft,
        IconButtonKind::Ghost,
        26.0,
        |s: &mut LessState, _tx: &mut rune::Tx| s.back_from_instance_settings(),
    );
    row()
        .key("titlebar-instance-nav")
        .center_y()
        .gap(spacing::S1_5)
        .child(back)
        .child(
            text(i18n::tr(lang, Key::InstanceSettingsCrumbInstances))
                .font(text_style::CAPTION)
                .color(p.muted),
        )
        .child(text("/").font(text_style::CAPTION).color(p.faint))
        .child(
            text(instance_name)
                .font(text_style::SM_MED)
                .color(p.text_strong)
                .truncate(),
        )
        .child(text("/").font(text_style::CAPTION).color(p.faint))
        .child(
            text(i18n::tr(lang, Key::InstanceSettingsCrumbSettings))
                .font(text_style::SM_MED)
                .color(p.accent_bright),
        )
}
