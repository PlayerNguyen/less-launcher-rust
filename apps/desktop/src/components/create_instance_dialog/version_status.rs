//! Manifest status chip rendered inside the version trigger.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Icon, Palette, dot, icon, spacing};
use rune::{El, row, text};

use crate::state::{LessState, WizardManifestStatus};

/// Builds the manifest status indicator shown inside the version trigger.
///
/// # Arguments
///
/// * `s` - Current launcher state providing manifest loading and offline status.
/// * `p` - Theme palette used for warning colors.
/// * `lang` - Active language used to localize status text.
///
/// # Returns
///
/// Returns `Some` status element when loading or offline, or `None` when ready.
///
/// # Examples
///
/// ```rust,ignore
/// if let Some(status) = manifest_status(&state, &palette, lang) {
///     // Append status to the version trigger.
/// }
/// ```
pub(super) fn manifest_status(s: &LessState, p: &Palette, lang: Lang) -> Option<El> {
    match s.manifest_status() {
        WizardManifestStatus::Ready { .. } => None,
        WizardManifestStatus::Loading => Some(
            row()
                .key("wizard-manifest-status")
                .center_y()
                .gap(spacing::S1_5)
                .child(dot(p.amber, 6.0))
                .child(
                    text(i18n::tr(lang, Key::WizardManifestLoadingShort))
                        .font(text_style::CAPTION)
                        .color(p.amber),
                ),
        ),
        WizardManifestStatus::Offline { count } => Some(
            row()
                .key("wizard-manifest-status")
                .center_y()
                .gap(spacing::S1_5)
                .help(i18n::tr(lang, Key::WizardManifestOfflineHelp))
                .child(icon(Icon::CloudOff, 14.0, p.amber))
                .child(
                    text(i18n::tf(
                        lang,
                        Key::WizardManifestOfflineShort,
                        &[("count", &count.to_string())],
                    ))
                    .font(text_style::CAPTION)
                    .color(p.amber),
                ),
        ),
    }
}
