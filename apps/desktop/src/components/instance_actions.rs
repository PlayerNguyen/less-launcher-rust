//! "More" button and dropdown menu with Edit, Open folder and danger Delete.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{
    Icon, IconButtonKind, Palette, divider, icon_button, menu_item, popover_panel, scrim, spacing,
};
use rune::{Align, El, Side, Tx};

use crate::state::{Dialog, LessState};

/// Renders the "More" icon button that opens an instance's action menu.
///
/// # Arguments
///
/// * `p` - Active UI palette.
/// * `lang` - Language used for the button label.
/// * `key` - Stable element key for the button.
/// * `id` - Instance id the menu actions apply to.
/// * `anchor` - Element key of the anchor the popover attaches to.
///
/// # Returns
///
/// An icon button element that toggles the instance actions menu.
///
/// # Examples
///
/// ```rust,ignore
/// let button = more_button(&palette, lang, "hero-more".into(), id, "hero-more".into());
/// ```
pub(super) fn more_button(p: &Palette, lang: Lang, key: String, id: String, anchor: String) -> El {
    icon_button(
        p,
        key,
        i18n::tr(lang, Key::InstanceMore),
        Icon::Ellipsis,
        IconButtonKind::Ghost,
        26.0,
        move |s: &mut LessState, tx: &mut Tx| {
            s.toggle_instance_actions_menu(&id, &anchor);
            s.arm_timers(tx);
        },
    )
}

/// Builds the overlay elements for the open instance actions menu.
///
/// # Arguments
///
/// * `s` - Current launcher state holding the menu target and anchor.
/// * `p` - Active UI palette.
///
/// # Returns
///
/// A vector containing the dismiss scrim and popover menu, or an empty vector when the menu is
/// closed or its instance no longer exists.
///
/// # Examples
///
/// ```rust,ignore
/// let overlays = instance_actions_menu(&state, &palette);
/// ```
pub(crate) fn instance_actions_menu(s: &LessState, p: &Palette) -> Vec<El> {
    let Some(id) = s.instance_actions_menu.clone() else {
        return Vec::new();
    };
    if !s.instances.iter().any(|item| item.id == id) {
        return Vec::new();
    }
    let lang = s.lang;
    let close = |s: &mut LessState, tx: &mut Tx| {
        s.close_instance_actions_menu();
        s.arm_timers(tx);
    };
    let close_scrim = scrim("instance-actions-scrim", close);
    let side = if s.instance_actions_anchor == "hero-more" {
        Side::Bottom
    } else {
        Side::Top
    };
    let menu = popover_panel(
        p,
        "instance-actions-menu",
        190.0,
        spacing::S1_5,
        spacing::PX,
    )
    .role("menu")
    .label(i18n::tr(lang, Key::InstanceActions))
    .anchored(
        s.instance_actions_anchor.clone(),
        side,
        Align::End,
        spacing::S2,
    )
    .on_escape(|s: &mut LessState, tx: &mut Tx| {
        s.close_instance_actions_menu();
        s.arm_timers(tx);
    });
    let edit_id = id.clone();
    let settings_id = id.clone();
    let open_id = id.clone();
    let delete_id = id;
    let menu = menu
        .child(menu_item(
            p,
            "instance-actions-edit",
            i18n::tr(lang, Key::InstanceEdit),
            Icon::Pencil,
            false,
            move |s: &mut LessState, tx: &mut Tx| {
                s.close_instance_actions_menu();
                s.open_dialog(Dialog::EditInstance(edit_id.clone()));
                s.arm_timers(tx);
            },
        ))
        .child(menu_item(
            p,
            "instance-actions-settings",
            i18n::tr(lang, Key::InstanceSettingsMenu),
            Icon::Settings,
            false,
            move |s: &mut LessState, tx: &mut Tx| {
                s.close_instance_actions_menu();
                s.selected_instance = settings_id.clone();
                s.open_instance_settings();
                s.arm_timers(tx);
            },
        ))
        .child(menu_item(
            p,
            "instance-actions-open-folder",
            i18n::tr(lang, Key::InstanceOpenFolder),
            Icon::FolderOpen,
            false,
            move |s: &mut LessState, tx: &mut Tx| {
                s.close_instance_actions_menu();
                s.open_instance_folder(&open_id, tx);
            },
        ))
        .child(divider(p).key("instance-actions-divider"))
        .child(menu_item(
            p,
            "instance-actions-delete",
            i18n::tr(lang, Key::InstanceDelete),
            Icon::Trash,
            true,
            move |s: &mut LessState, tx: &mut Tx| {
                s.close_instance_actions_menu();
                s.open_dialog(Dialog::DeleteInstance(delete_id.clone()));
                s.arm_timers(tx);
            },
        ));
    vec![close_scrim, menu]
}
