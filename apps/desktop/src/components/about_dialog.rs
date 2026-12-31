//! About dialog showing the resolved build version and environment.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Palette, action_button, divider, modal_backdrop, spacing};
use rune::{El, Tx, col, row, text};

use super::dialog::dialog_shell;
use super::logo_mark::logo_mark;
use crate::state::LessState;

/// Builds a label/value row used in the About dialog.
///
/// # Arguments
///
/// * `p` - Theme palette used for text and muted colors.
/// * `label` - Localized label shown on the left side of the row.
/// * `value` - Value text shown on the right side of the row.
/// * `key` - Stable element key used for the value text node.
///
/// # Returns
///
/// Returns a Rune element rendering the label and value side by side.
///
/// # Examples
///
/// ```rust,ignore
/// // Inside a dialog view with an available palette.
/// let row = info_row(&palette, "Version", less_version::display(), "about-version");
/// ```
pub(crate) fn info_row(p: &Palette, label: &str, value: &str, key: &'static str) -> El {
    row()
        .w_full()
        .center_y()
        .justify_between()
        .gap(spacing::S3)
        .child(text(label).font(text_style::SM_MED).color(p.muted))
        .child(
            text(value)
                .key(key)
                .font(text_style::mono(12.0, 500.0))
                .color(p.text_strong),
        )
}

/// Builds the right-aligned close action row for the About dialog.
///
/// # Arguments
///
/// * `p` - Theme palette used for button styling.
/// * `lang` - Active language used to localize the close button label.
///
/// # Returns
///
/// Returns a Rune element containing the close button row.
///
/// # Examples
///
/// ```rust,ignore
/// // Inside the About dialog composition.
/// let el = close_button(&palette, lang);
/// ```
fn close_button(p: &Palette, lang: Lang) -> El {
    row().w_full().justify_end().child(action_button(
        p,
        "dialog-about-close",
        i18n::tr(lang, Key::DialogClose),
        None,
        ButtonKind::Ghost,
        ButtonSize::Regular,
        |s: &mut LessState, _tx: &mut Tx| s.close_dialog(),
    ))
}

/// Builds the About dialog showing application version and build environment.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the active language.
/// * `p` - Theme palette used for styling the dialog.
///
/// # Returns
///
/// Returns a Rune element rendering the modal About dialog backdrop.
///
/// # Examples
///
/// ```rust,ignore
/// // Inside the root renderer when the About dialog is open.
/// let el = about_dialog(&state, &palette);
/// ```
pub(crate) fn about_dialog(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let shell = dialog_shell(
        p,
        "dialog-about",
        i18n::tr(lang, Key::AboutTitle),
        i18n::tr(lang, Key::AboutSubtitle),
        lang,
    )
    .child(
        row()
            .w_full()
            .center_y()
            .gap(spacing::S3)
            .child(logo_mark(p, 42.0))
            .child(
                text("Less Launcher")
                    .font(text_style::LG)
                    .color(p.text_strong),
            ),
    )
    .child(divider(p))
    .child(
        col()
            .w_full()
            .gap(spacing::S2_5)
            .child(info_row(
                p,
                i18n::tr(lang, Key::AboutVersion),
                less_version::display(),
                "about-version",
            ))
            .child(info_row(
                p,
                i18n::tr(lang, Key::AboutBuildEnvironment),
                less_version::build_env(),
                "about-build-env",
            )),
    )
    .child(close_button(p, lang));
    modal_backdrop(p, shell)
}
