//! Delete-instance confirmation dialog with optional game folder cleanup.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{
    ButtonKind, Icon, Palette, control, divider, icon, modal_backdrop, radius, spacing, switch,
};
use rune::{El, Tx, col, row, text};

use super::dialog::{dialog_footer_with, dialog_shell};
use super::instance_summary::instance_summary;
use crate::state::{Dialog, LessState};

/// Renders the delete-instance confirmation dialog when it is open.
///
/// # Arguments
///
/// * `s` - Current launcher state containing the dialog and selected instance data.
/// * `p` - Active UI palette.
///
/// # Returns
///
/// The modal backdrop element for the dialog, or an empty element when the dialog is not open
/// or the target instance is missing.
///
/// # Examples
///
/// ```rust,ignore
/// let element = delete_instance_dialog(&state, &palette);
/// ```
pub(crate) fn delete_instance_dialog(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let Dialog::DeleteInstance(id) = &s.dialog else {
        return rune::el();
    };
    let Some(instance) = s.instances.iter().find(|item| item.id == *id) else {
        return rune::el();
    };
    let title = i18n::tr(lang, Key::DeleteInstanceTitle);
    let subtitle = i18n::tr(lang, Key::DeleteInstanceSubtitle);
    let meta = format!(
        "Minecraft {}  ·  {}  ·  {}",
        instance.version,
        i18n::loader_label(lang, instance.loader),
        instance.ram_label()
    );
    let summary = row()
        .w_full()
        .padding(spacing::S2_5)
        .center_y()
        .radius(radius::LG)
        .fill(p.panel)
        .border(control::BORDER, p.line_soft)
        .child(instance_summary(
            p,
            &instance.name,
            &meta,
            false,
            p.loader_color(instance.loader),
            32.0,
            15.0,
        ));
    let remove_switch = switch(
        p,
        s.delete_instance_remove_files,
        i18n::tr(lang, Key::DeleteInstanceFolderToggle),
        |s: &mut LessState, tx: &mut Tx| {
            s.toggle_delete_instance_remove_files();
            s.arm_timers(tx);
        },
    )
    .key("delete-instance-remove-files");

    let shell = dialog_shell(p, "dialog-delete-instance", title, subtitle, lang)
        .child(summary)
        .child(divider(p))
        .child(
            col()
                .w_full()
                .gap(spacing::S1_5)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .justify_between()
                        .gap(spacing::S3)
                        .child(
                            text(i18n::tr(lang, Key::DeleteInstanceFolderToggle))
                                .font(text_style::SM_MED)
                                .color(p.text),
                        )
                        .child(remove_switch),
                )
                .child(
                    row()
                        .w_full()
                        .items_start()
                        .gap(spacing::S2)
                        .child(icon(Icon::Alert, 14.0, p.amber))
                        .child(
                            text(i18n::tr(lang, Key::DeleteInstanceFolderHint))
                                .font(text_style::CAPTION)
                                .color(p.muted)
                                .grow(1.0)
                                .min_w(0.0)
                                .wrap(),
                        ),
                ),
        )
        .child(dialog_footer_with(
            p,
            lang,
            "dialog-delete-confirm",
            i18n::tr(lang, Key::DeleteInstanceConfirm),
            Icon::Trash,
            ButtonKind::Danger,
            |s: &mut LessState, tx: &mut Tx| s.confirm_delete_instance(tx),
        ));
    modal_backdrop(p, shell)
}
