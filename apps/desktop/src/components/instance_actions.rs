//! "More" button and dropdown menu with Edit, Open folder and danger Delete.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{
    Icon, IconButtonKind, Palette, divider, icon, icon_button, list_row, popover_panel, scrim,
    spacing,
};
use rune::{Align, Color, El, Side, Tx, text};

use crate::state::{Dialog, LessState};

pub(super) fn more_button(
    p: &Palette,
    lang: Lang,
    key: String,
    id: String,
    anchor: String,
) -> El {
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

fn menu_item(
    p: &Palette,
    lang: Lang,
    key: &'static str,
    label: Key,
    glyph: Icon,
    danger: bool,
    on_press: impl Fn(&mut LessState, &mut Tx) + 'static,
) -> El {
    let (fg, hover, press) = if danger {
        (p.red_soft, p.red.alpha(0.18), p.red.alpha(0.30))
    } else {
        (p.text, p.card_hover, p.raised_2)
    };
    list_row(p)
        .key(key)
        .role("button")
        .label(i18n::tr(lang, label))
        .focusable(true)
        .padding(spacing::S2)
        .gap(spacing::S2)
        .fill(Color::TRANSPARENT)
        .hover(hover)
        .press(press)
        .on_press(on_press)
        .child(icon(glyph, 15.0, fg))
        .child(text(i18n::tr(lang, label)).font(text_style::SM_MED).color(fg))
}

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
    .anchored(s.instance_actions_anchor.clone(), side, Align::End, spacing::S2)
    .on_escape(|s: &mut LessState, tx: &mut Tx| {
        s.close_instance_actions_menu();
        s.arm_timers(tx);
    });
    let edit_id = id.clone();
    let open_id = id.clone();
    let delete_id = id;
    let menu = menu
        .child(menu_item(
            p,
            lang,
            "instance-actions-edit",
            Key::InstanceEdit,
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
            lang,
            "instance-actions-open-folder",
            Key::InstanceOpenFolder,
            Icon::FolderOpen,
            false,
            move |s: &mut LessState, tx: &mut Tx| {
                s.close_instance_actions_menu();
                s.open_instance_folder(&open_id, tx);
            },
        ))
        .child(divider(p))
        .child(menu_item(
            p,
            lang,
            "instance-actions-delete",
            Key::InstanceDelete,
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
