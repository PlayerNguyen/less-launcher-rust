//! Custom trigger for the Minecraft version picker.

use less_i18n::{self as i18n, Key, Lang};
use less_instance::ARG_MINECRAFT_VERSION;
use less_ui::text_style;
use less_ui::{Icon, Palette, badge, icon, select_shell, spacing};
use rune::{El, Tx, row, text};

use super::version_status::manifest_status;
use crate::state::LessState;

/// Builds the custom trigger for the Minecraft version picker.
///
/// # Arguments
///
/// * `s` - Current launcher state providing dropdown open state.
/// * `p` - Theme palette used for trigger colors and badges.
/// * `lang` - Active language used to localize the latest badge.
/// * `label` - Field label shown when no version is selected.
/// * `current` - Currently selected version string, or empty when unset.
/// * `latest` - Latest available version used to show the latest badge.
///
/// # Returns
///
/// Returns a Rune element rendering the select trigger with optional status and chevron.
///
/// # Examples
///
/// ```rust,ignore
/// let trigger = trigger(&state, &palette, lang, "Version", "1.21.4", Some("1.21.4"));
/// ```
pub(super) fn trigger(
    s: &LessState,
    p: &Palette,
    lang: Lang,
    label: &str,
    current: &str,
    latest: Option<&str>,
) -> El {
    let open = s.wizard_select_open.as_deref() == Some(ARG_MINECRAFT_VERSION);
    let latest_label = i18n::tr(lang, Key::WizardLatest);
    let is_latest = !current.is_empty() && latest == Some(current);
    let mut trigger = select_shell(
        p,
        "wizard-arg-minecraft_version-trigger",
        label.to_string(),
        open,
        |s: &mut LessState, tx: &mut Tx| {
            s.wizard_select_open = if s.wizard_select_open.as_deref()
                == Some(ARG_MINECRAFT_VERSION)
            {
                None
            } else {
                Some(ARG_MINECRAFT_VERSION.to_string())
            };
            s.arm_timers(tx);
        },
    )
    .child(
            row()
                .grow(1.0)
                .min_w(0.0)
                .center_y()
                .gap(spacing::S2)
                .child(
                    text(if current.is_empty() {
                        label.to_string()
                    } else {
                        current.to_string()
                    })
                    .font(text_style::INPUT_MED)
                    .color(if current.is_empty() {
                        p.faint
                    } else {
                        p.text_strong
                    })
                    .truncate(),
                )
                .children(is_latest.then(|| {
                    badge(
                        p,
                        latest_label,
                        p.accent_bright,
                        p.accent_soft,
                        p.accent_line,
                    )
                })),
        );
    if let Some(status) = manifest_status(s, p, lang) {
        trigger = trigger.child(status);
    }
    trigger.child(icon(Icon::ChevronDown, 14.0, p.faint))
}
