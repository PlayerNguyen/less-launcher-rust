//! Scene setup for create-instance wizard snapshots.

use std::sync::{Arc, Mutex};

use less_core::Nav;
use less_i18n::{self as i18n, Key};

use crate::state::{Dialog, LessState, Scene, WizardErrorField};

fn prepare(s: &mut LessState) {
    s.ensure_demo_profile();
    s.nav = Nav::Instances;
    s.auto_fetch_manifest = false;
}

fn open(s: &mut LessState) {
    s.open_dialog(Dialog::CreateInstance);
}

/// Applies create-dialog scenes; returns false when `scene` is a different scene.
pub(crate) fn apply_scene(s: &mut LessState, scene: Scene) -> bool {
    match scene {
        Scene::CreateDialog => {
            prepare(s);
            s.wizard_versions = None;
            s.wizard_manifest_job = None;
            s.wizard_manifest_error = None;
            open(s);
        }
        Scene::CreateDialogSelect => {
            prepare(s);
            s.wizard_versions = None;
            s.wizard_manifest_job = None;
            s.wizard_manifest_error = None;
            open(s);
            s.wizard_select_open = Some(less_instance::ARG_MINECRAFT_VERSION.to_string());
        }
        Scene::CreateDialogLoading => {
            prepare(s);
            s.wizard_versions = None;
            s.wizard_manifest_error = None;
            s.wizard_manifest_job = Some(crate::state::ManifestJob {
                result: Arc::new(Mutex::new(None)),
            });
            open(s);
        }
        Scene::CreateDialogOffline => {
            prepare(s);
            s.wizard_versions = None;
            s.wizard_manifest_job = None;
            s.wizard_manifest_error = Some("offline".into());
            open(s);
        }
        Scene::CreateDialogError => {
            prepare(s);
            s.wizard_versions = None;
            s.wizard_manifest_job = None;
            s.wizard_manifest_error = None;
            open(s);
            s.set_wizard_value("name", "");
            s.dialog_error = Some(i18n::tr(s.lang, Key::ErrInstanceNameEmpty).to_string());
            s.wizard_error_field = Some(WizardErrorField::Name);
        }
        _ => return false,
    }
    true
}
