//! Scene setup for create-instance wizard snapshots.

use std::sync::{Arc, Mutex};

use less_core::Nav;
use less_i18n::{self as i18n, Key};

use crate::state::{Dialog, LessState, Scene, WizardErrorField};

/// Prepares common snapshot state before opening a create-dialog scene.
///
/// # Arguments
///
/// * `s` - Mutable launcher state to prepare.
///
/// # Returns
///
/// Nothing is returned; demo data is ensured and automatic manifest fetching is disabled.
///
/// # Examples
///
/// ```rust,ignore
/// prepare(&mut state);
/// ```
fn prepare(s: &mut LessState) {
    s.ensure_demo_profile();
    s.nav = Nav::Instances;
    s.auto_fetch_manifest = false;
}

/// Opens the create-instance dialog on the given launcher state.
///
/// # Arguments
///
/// * `s` - Mutable launcher state whose dialog is set.
///
/// # Returns
///
/// Nothing is returned; the active dialog becomes `Dialog::CreateInstance`.
///
/// # Examples
///
/// ```rust,ignore
/// open(&mut state);
/// ```
fn open(s: &mut LessState) {
    s.open_dialog(Dialog::CreateInstance);
}

/// Applies create-dialog scenes; returns false when `scene` is a different scene.
///
/// # Arguments
///
/// * `s` - Mutable launcher state to configure for the scene.
/// * `scene` - Scene selector identifying which create-dialog state to set up.
///
/// # Returns
///
/// `true` when the scene was handled, or `false` when it belongs to another view.
///
/// # Examples
///
/// ```rust,ignore
/// let handled = apply_scene(&mut state, Scene::CreateDialog);
/// ```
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
