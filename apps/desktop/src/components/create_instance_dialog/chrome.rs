//! Header and footer chrome for the create-instance wizard.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{
    ButtonKind, Icon, IconButtonKind, Palette, control, icon_button, spacing,
};
use rune::{El, Tx, row, text};

use super::super::dialog_layout::DialogLayout;
use super::super::dialog::dialog_footer_with;
use crate::state::LessState;

const HEADER_PT: f32 = spacing::S5;
const HEADER_PB: f32 = spacing::S4;
const FOOTER_PY: f32 = spacing::S4;

/// Builds the wizard header with title and close button.
///
/// # Arguments
///
/// * `p` - Theme palette used for header colors and borders.
/// * `lang` - Active language used to localize title and close label.
/// * `layout` - Responsive dialog layout providing horizontal padding.
///
/// # Returns
///
/// Returns a Rune element rendering the dialog header row.
///
/// # Examples
///
/// ```rust,ignore
/// let header = header(&palette, lang, &layout);
/// ```
pub(super) fn header(p: &Palette, lang: Lang, layout: &DialogLayout) -> El {
    let title = i18n::tr(lang, Key::CreateInstanceTitle);
    row()
        .w_full()
        .shrink()
        .center_y()
        .justify_between()
        .gap(spacing::S3)
        .px(layout.outer_pad)
        .pt(HEADER_PT)
        .pb(HEADER_PB)
        .border_sides(
            [spacing::S0, spacing::S0, control::BORDER, spacing::S0],
            p.line_soft,
        )
        .child(
            text(title)
                .font(text_style::DIALOG_TITLE)
                .color(p.text_strong),
        )
        .child(icon_button(
            p,
            "dialog-close",
            i18n::tr(lang, Key::DialogClose),
            Icon::X,
            IconButtonKind::Ghost,
            28.0,
            |s: &mut LessState, _tx: &mut Tx| s.close_dialog(),
        ))
}

/// Builds the wizard footer with cancel and create-instance actions.
///
/// # Arguments
///
/// * `p` - Theme palette used for footer colors and button styling.
/// * `lang` - Active language used to localize action labels.
/// * `layout` - Responsive dialog layout providing outer padding.
///
/// # Returns
///
/// Returns a Rune element rendering the dialog footer row.
///
/// # Examples
///
/// ```rust,ignore
/// let footer = footer(&palette, lang, &layout);
/// ```
pub(super) fn footer(p: &Palette, lang: Lang, layout: &DialogLayout) -> El {
    dialog_footer_with(
        p,
        lang,
        "dialog-create",
        i18n::tr(lang, Key::CreateInstanceSubmit),
        Icon::Plus,
        ButtonKind::Primary,
        |s: &mut LessState, tx: &mut Tx| s.submit_create_instance(tx),
    )
    .shrink()
    .px(layout.outer_pad)
    .py(FOOTER_PY)
    .border_sides(
        [control::BORDER, spacing::S0, spacing::S0, spacing::S0],
        p.line_soft,
    )
}
