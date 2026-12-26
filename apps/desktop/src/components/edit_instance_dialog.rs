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
