//! Edit-instance dialog: preview, metadata, RAM, loader and advanced overrides.

mod advanced;
mod basics;
mod chrome;
mod preview;
mod version_loader;

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Palette, spacing};
use rune::El;

use super::dialog_layout::DialogLayout;
use super::dialog_shell::{PaneKeys, modal_shell, two_pane_body};
use super::form_error::error_text;
use super::DialogViewport;
use crate::state::{EditErrorField, LessState};

/// Builds the main form fields for the edit-instance dialog and appends any general error row.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the edit draft and dialog error.
/// * `p` - Palette used to theme the form fields.
/// * `lang` - Active language used for translated labels and placeholders.
/// * `layout` - Dialog layout metrics forwarded to the field sections.
/// * `overlays` - Mutable list receiving overlay elements such as select menus.
///
/// # Returns
///
/// A `Vec<El>` containing the basics, version/loader and advanced sections, plus the
/// general error row when the dialog currently reports a general error.
///
/// # Examples
///
/// ```rust,ignore
/// let mut overlays = Vec::new();
/// let fields = main_fields(&state, &palette, lang, &layout, &mut overlays);
/// ```
fn main_fields(
    s: &LessState,
    p: &Palette,
    lang: Lang,
    layout: &DialogLayout,
    overlays: &mut Vec<El>,
) -> Vec<El> {
    let mut fields = vec![
        basics::basics(s, p, lang),
        version_loader::version_loader_fields(s, p, lang, overlays, layout),
        advanced::advanced(s, p, lang, layout),
    ];
    if s.edit_error_field == Some(EditErrorField::General)
        && let Some(error) = s.dialog_error.as_deref()
    {
        fields.push(error_text(p, "edit-error-general", error));
    }
    fields
}

/// Assembles the edit-instance dialog body with its preview pane and form fields.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the edit draft.
/// * `p` - Palette used to theme the body panes.
/// * `lang` - Active language used for preview and field labels.
/// * `layout` - Dialog layout metrics controlling the responsive pane arrangement.
/// * `overlays` - Mutable list receiving overlay elements from the form fields.
///
/// # Returns
///
/// An `El` representing the responsive two-pane body with the live preview leading
/// or aside content beside the main fields.
///
/// # Examples
///
/// ```rust,ignore
/// let mut overlays = Vec::new();
/// let body = body(&state, &palette, lang, &layout, &mut overlays);
/// ```
fn body(
    s: &LessState,
    p: &Palette,
    lang: Lang,
    layout: &DialogLayout,
    overlays: &mut Vec<El>,
) -> El {
    let fields = main_fields(s, p, lang, layout, overlays);
    let keys = PaneKeys::new("edit-instance", "aside", "aside-scroll");
    let compact_leading = preview::preview_panel(s, p, lang);
    let aside = preview::preview_content(s, p, lang);
    two_pane_body(p, layout, keys, compact_leading, aside, spacing::S5, fields)
}

/// Renders the edit-instance dialog for the given viewport and overlay list.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the edit draft and language.
/// * `p` - Palette used to theme the dialog.
/// * `viewport` - Available viewport dimensions used to compute the dialog layout.
/// * `overlays` - Mutable list receiving overlay elements from the dialog body.
///
/// # Returns
///
/// An `El` modal dialog with header, two-pane form body and footer chrome.
///
/// # Examples
///
/// ```rust,ignore
/// let mut overlays = Vec::new();
/// let dialog = edit_instance_dialog(&state, &palette, viewport, &mut overlays);
/// ```
pub(crate) fn edit_instance_dialog(
    s: &LessState,
    p: &Palette,
    viewport: DialogViewport,
    overlays: &mut Vec<El>,
) -> El {
    let layout = DialogLayout::for_viewport(viewport.width, viewport.height);
    let lang = s.lang;
    let title = i18n::tr(lang, Key::EditInstanceTitle);
    let header = chrome::header(p, lang, &layout);
    let content = body(s, p, lang, &layout, overlays);
    let footer = chrome::footer(p, lang, &layout);
    modal_shell(
        p,
        "dialog-edit-instance",
        title,
        &layout,
        header,
        content,
        footer,
    )
}
