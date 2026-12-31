//! Instance creation wizard dialog.

use less_i18n::{self as i18n, Key};
use less_ui::Palette;
use rune::El;

mod body;
mod chrome;
mod identity;
mod preview_card;
mod provider_args;
mod provider_catalog;
mod provider_rail;
mod provider_row;
mod version_picker;
mod version_status;
mod version_trigger;

pub(super) use super::form_error::error_text;
use super::dialog_layout::DialogLayout;
use super::dialog_shell::modal_shell;
use super::DialogViewport;
use crate::state::LessState;

/// Builds the create-instance wizard modal dialog.
///
/// # Arguments
///
/// * `s` - Current launcher state containing wizard values and provider selection.
/// * `p` - Theme palette used for styling the dialog.
/// * `viewport` - Current viewport dimensions used to choose a responsive layout.
/// * `wizard_overlays` - Output list that receives dropdown overlay elements.
///
/// # Returns
///
/// Returns a Rune element rendering the complete wizard modal shell.
///
/// # Examples
///
/// ```rust,ignore
/// let mut overlays = Vec::new();
/// let dialog = create_instance_dialog(&state, &palette, viewport, &mut overlays);
/// ```
pub(crate) fn create_instance_dialog(
    s: &LessState,
    p: &Palette,
    viewport: DialogViewport,
    wizard_overlays: &mut Vec<El>,
) -> El {
    let lang = s.lang;
    let layout = DialogLayout::for_viewport(viewport.width, viewport.height);
    let title = i18n::tr(lang, Key::CreateInstanceTitle);
    modal_shell(
        p,
        "dialog-create-instance",
        title,
        &layout,
        chrome::header(p, lang, &layout),
        body::body(s, p, lang, &layout, wizard_overlays),
        chrome::footer(p, lang, &layout),
    )
}
