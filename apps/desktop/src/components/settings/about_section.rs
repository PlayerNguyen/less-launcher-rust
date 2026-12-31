//! About section in General settings.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Palette, card, spacing};
use rune::{El, col};

use super::super::about_dialog::info_row;

/// Builds the About section with version, build environment and repository rows.
///
/// # Arguments
///
/// * `p` - Resolved theme palette used for styling.
/// * `lang` - Active UI language for localized labels.
///
/// # Returns
///
/// A card element containing the About information rows.
///
/// # Examples
///
/// ```rust,ignore
/// let section = about_section(&palette, state.lang);
/// ```
pub(super) fn about_section(p: &Palette, lang: Lang) -> El {
    card(p).key("settings-about").w_full().child(
        col()
            .w_full()
            .px(spacing::S4)
            .py(spacing::S4)
            .gap(spacing::S2_5)
            .child(info_row(
                p,
                i18n::tr(lang, Key::AboutVersion),
                less_version::display(),
                "settings-about-version",
            ))
            .child(info_row(
                p,
                i18n::tr(lang, Key::AboutBuildEnvironment),
                less_version::build_env(),
                "settings-about-build-env",
            ))
            .child(info_row(
                p,
                i18n::tr(lang, Key::GeneralAboutRepository),
                "PlayerNguyen/less-launcher-rust",
                "settings-about-repo",
            )),
    )
}
