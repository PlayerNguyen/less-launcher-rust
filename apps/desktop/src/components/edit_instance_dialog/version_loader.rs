//! Version selector, loader cards and change warning for the edit-instance dialog.

mod loader_fields;
mod version_field;

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Icon, Palette, icon, radius, spacing};
use rune::{El, col, row, text};

use super::super::dialog_layout::DialogLayout;
use super::super::form_error::error_text;
use crate::state::{EditErrorField, LessState};

/// Renders the Minecraft version and mod-loader fields for the edit-instance dialog.
///
/// # Arguments
///
/// * `s` - Current launcher state including the instance-edit draft.
/// * `p` - Active UI palette.
/// * `lang` - Language used for labels and warnings.
/// * `overlays` - Overlay elements to append select dropdowns to.
/// * `layout` - Responsive dialog layout used to decide column arrangement.
///
/// # Returns
///
/// A column element containing the version selector, loader cards, validation error and
/// change warning when applicable.
///
/// # Examples
///
/// ```rust,ignore
/// let fields = version_loader_fields(&state, &palette, lang, &mut overlays, &layout);
/// ```
pub(super) fn version_loader_fields(
    s: &LessState,
    p: &Palette,
    lang: Lang,
    overlays: &mut Vec<El>,
    layout: &DialogLayout,
) -> El {
    let Some(draft) = &s.instance_edit else {
        return col();
    };
    let two_columns = layout.main_inner_width >= 480.0;
    let column_width = if two_columns {
        (layout.main_inner_width - spacing::S3) / 2.0
    } else {
        layout.main_inner_width
    };
    let version = version_field::version_field(s, p, lang, overlays, column_width);
    let loader = loader_fields::loader_fields(s, p, lang);
    let controls = if two_columns {
        row()
            .w_full()
            .items_start()
            .gap(spacing::S3)
            .child(col().grow(1.0).min_w(0.0).child(version))
            .child(col().grow(1.0).min_w(0.0).child(loader))
    } else {
        col()
            .w_full()
            .gap(spacing::S4)
            .child(version)
            .child(loader)
    };
    let mut section = col().w_full().gap(spacing::S3).child(controls);
    if s.edit_error_field == Some(EditErrorField::Version)
        && let Some(error) = s.dialog_error.as_deref()
    {
        section = section.child(error_text(p, "edit-error-version", error));
    }
    if draft.version_or_loader_changed() {
        section = section.child(
            row()
                .key("edit-instance-warning")
                .w_full()
                .center_y()
                .gap(spacing::S2)
                .px(spacing::S3)
                .py(spacing::S2)
                .radius(radius::LG)
                .fill(p.amber.alpha(0.10))
                .border(less_ui::control::BORDER, p.amber.alpha(0.25))
                .child(icon(Icon::Alert, 14.0, p.amber))
                .child(
                    text(i18n::tr(lang, Key::EditInstanceVersionLoaderWarning))
                        .font(text_style::SM)
                        .color(p.amber)
                        .grow(1.0)
                        .min_w(0.0)
                        .wrap(),
                ),
        );
    }
    section
}
