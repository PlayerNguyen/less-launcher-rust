//! Java profile dialog header row.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{
    Icon, IconButtonKind, Palette, control, dot, icon, icon_button, radius, spacing,
};
use rune::{El, Tx, col, el, row, text};

use crate::state::LessState;

/// Renders the Java profile dialog header with title, status dot, subtitle and close button.
///
/// # Arguments
///
/// * `s` - Current launcher state used for language and close action.
/// * `p` - Active UI palette.
/// * `title` - Profile title shown in the header.
/// * `installed` - Whether the profile points at an installed Java runtime.
/// * `subtitle` - Status line describing Java version and installation state.
///
/// # Returns
///
/// A row element forming the dialog header.
///
/// # Examples
///
/// ```rust,ignore
/// let header = header(&state, &palette, "Java 21", true, "Java 21 · Installed");
/// ```
pub(super) fn header(
    s: &LessState,
    p: &Palette,
    title: &str,
    installed: bool,
    subtitle: &str,
) -> El {
    let lang = s.lang;
    let header = row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(spacing::S3)
        .child(
            row()
                .center_y()
                .gap(spacing::S3)
                .grow(1.0)
                .min_w(0.0)
                .child(
                    el().size(control::ICON_TILE_LG, control::ICON_TILE_LG)
                        .radius(radius::XL)
                        .center()
                        .fill(p.raised)
                        .border(control::BORDER, p.line_soft)
                        .shrink()
                        .child(icon(Icon::Cpu, 18.0, p.accent_bright)),
                )
                .child(
                    col()
                        .gap(spacing::S0_5)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(
                            text(title)
                                .font(text_style::DIALOG_TITLE)
                                .color(p.text_strong)
                                .truncate(),
                        )
                        .child(
                            row()
                                .center_y()
                                .gap(spacing::S1_5)
                                .child(dot(if installed { p.accent_bright } else { p.amber }, 6.0))
                                .child(text(subtitle).font(text_style::SM).color(p.muted)),
                        ),
                ),
        )
        .child(icon_button(
            p,
            "java-profile-dialog-close",
            i18n::tr(lang, Key::DialogClose),
            Icon::X,
            IconButtonKind::Ghost,
            control::BUTTON_SM,
            |s: &mut LessState, _tx: &mut Tx| s.close_java_profile_dialog(),
        ));
    header
}
