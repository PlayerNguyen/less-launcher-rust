//! Scene setup for edit-instance wizard snapshots.

use less_core::Nav;
use less_i18n::{self as i18n, Key};

use crate::state::{Dialog, EditErrorField, LessState, Scene};

fn open_selected(s: &mut LessState) {
    s.ensure_demo_profile();
    s.nav = Nav::Instances;
    let id = s.selected_instance.clone();
    s.open_dialog(Dialog::EditInstance(id));
}

/// Applies edit-dialog scenes; returns false when `scene` is a different scene.
pub(crate) fn apply_scene(s: &mut LessState, scene: Scene) -> bool {
    match scene {
        Scene::EditDialog => open_selected(s),
        Scene::EditDialogAdvanced => {
            open_selected(s);
            s.toggle_edit_advanced();
        }
        Scene::EditDialogError => {
            open_selected(s);
            if let Some(draft) = &mut s.instance_edit {
                draft.name.replace_text("");
            }
            s.dialog_error = Some(i18n::tr(s.lang, Key::ErrInstanceNameEmpty).to_string());
            s.edit_error_field = Some(EditErrorField::Name);
        }
        _ => return false,
    }
    true
}
