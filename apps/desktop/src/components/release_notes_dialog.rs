//! Post-update release notes popup.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Palette, action_button, modal_backdrop, spacing};
use rune::{El, ScrollSpec, Tx, col, row, text};

use super::dialog::dialog_shell;
use crate::state::LessState;

/// Builds the post-update release notes modal dialog.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the language and pending release notes.
/// * `p` - Resolved theme palette used for styling.
///
/// # Returns
///
/// A modal backdrop element containing the release notes dialog.
///
/// # Examples
///
/// ```rust,ignore
/// let dialog = release_notes_dialog(&state, &palette);
/// ```
pub(crate) fn release_notes_dialog(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let notes = s
        .release_notes_popup
        .clone()
        .unwrap_or(less_update::ReleaseNotes {
            version: less_version::version().to_string(),
            areas: Vec::new(),
        });
    let version = format!("v{}", notes.version.trim_start_matches('v'));
    let title = i18n::tf(lang, Key::ReleaseNotesTitle, &[("version", &version)]);
    let mut body = col().w_full().gap(spacing::S4);
    if notes.areas.is_empty() {
        body = body.child(
            text(i18n::tr(lang, Key::ReleaseNotesEmpty))
                .font(text_style::SM)
                .color(p.muted),
        );
    } else {
        let mut list = col()
            .w_full()
            .gap(spacing::S3_5)
            .max_h(360.0)
            .scroll(ScrollSpec::default());
        for area in &notes.areas {
            let mut section = col().w_full().gap(spacing::S1_5).child(
                text(area.title.clone())
                    .font(text_style::SM_SEMIBOLD)
                    .color(p.text_strong),
            );
            for item in &area.items {
                section = section.child(
                    text(format!(" - {item}"))
                        .w_full()
                        .wrap()
                        .font(text_style::SM.lh(18.0))
                        .color(p.muted),
                );
            }
            list = list.child(section);
        }
        body = body.child(list);
    }
    let footer = row().w_full().justify_end().child(action_button(
        p,
        "release-notes-got-it",
        i18n::tr(lang, Key::ReleaseNotesGotIt),
        None,
        ButtonKind::Primary,
        ButtonSize::Regular,
        |s: &mut LessState, _tx: &mut Tx| s.close_dialog(),
    ));
    let shell = dialog_shell(
        p,
        "dialog-release-notes",
        &title,
        i18n::tr(lang, Key::ReleaseNotesSubtitle),
        lang,
    )
    .child(body)
    .child(footer);
    modal_backdrop(p, shell)
}
