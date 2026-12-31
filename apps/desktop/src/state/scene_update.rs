//! Scene setup for update and settings screenshots.

use less_core::Nav;

use crate::state::{
    Dialog, GeneralSettingsSection, LessState, Scene, UpdateAvailableInfo, UpdateStatus,
};

/// Applies update/settings scenes; returns false when `scene` is a different scene.
///
/// # Arguments
///
/// * `s` - Launcher state to configure for the requested settings or update scene.
/// * `scene` - Named scene to apply; only settings and update variants are handled here.
///
/// # Returns
///
/// `true` when the scene was handled and applied, otherwise `false`.
///
/// # Examples
///
/// ```rust,ignore
/// if apply_scene(&mut state, Scene::SettingsUpdates) {
///     // scene applied
/// }
/// ```
pub(crate) fn apply_scene(s: &mut LessState, scene: Scene) -> bool {
    match scene {
        Scene::SettingsInstances => {
            s.ensure_demo_profile();
            s.real_update = false;
            s.nav = Nav::Settings;
            s.general_settings_section = GeneralSettingsSection::Instances;
        }
        Scene::SettingsJava => {
            s.ensure_demo_profile();
            s.real_update = false;
            s.nav = Nav::Settings;
            s.general_settings_section = GeneralSettingsSection::Java;
        }
        Scene::SettingsUpdates => {
            s.ensure_demo_profile();
            s.real_update = false;
            s.nav = Nav::Settings;
            s.general_settings_section = GeneralSettingsSection::Updates;
            s.update_status = UpdateStatus::UpToDate;
        }
        Scene::InstanceSettings => {
            s.ensure_demo_profile();
            s.real_update = false;
            s.nav = Nav::InstanceSettings;
            s.instance_settings_return = Nav::Home;
        }
        Scene::TitlebarUpdateAvailable => {
            s.ensure_demo_profile();
            s.real_update = false;
            s.nav = Nav::Home;
            s.update_status = UpdateStatus::Available(sample_update_info());
        }
        Scene::TitlebarUpdateDownloading => {
            s.ensure_demo_profile();
            s.real_update = false;
            s.nav = Nav::Home;
            s.update_status = UpdateStatus::Downloading { progress: 0.42 };
        }
        Scene::ReleaseNotesDialog => {
            s.ensure_demo_profile();
            s.real_update = false;
            s.release_notes_popup = Some(sample_release_notes());
            s.open_dialog(Dialog::ReleaseNotes);
        }
        _ => return false,
    }
    true
}

/// Builds a sample update-available payload for UI scenes and snapshots.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// An [`UpdateAvailableInfo`] with placeholder version, asset, checksum, and release notes.
///
/// # Examples
///
/// ```rust,ignore
/// let info = sample_update_info();
/// ```
fn sample_update_info() -> UpdateAvailableInfo {
    UpdateAvailableInfo {
        version: "v0.2.0".into(),
        asset: less_update::ReleaseAsset {
            name: "less-launcher-v0.2.0-windows-x64.zip".into(),
            download_url: "https://example.invalid/update.zip".into(),
            size: 1024,
        },
        checksum: "0".repeat(64),
        notes: sample_release_notes(),
    }
}

/// Builds sample release notes used by update scenes and snapshot fixtures.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A [`less_update::ReleaseNotes`] value containing two sample release areas.
///
/// # Examples
///
/// ```rust,ignore
/// let notes = sample_release_notes();
/// ```
pub(crate) fn sample_release_notes() -> less_update::ReleaseNotes {
    less_update::ReleaseNotes {
        version: "0.2.0".into(),
        areas: vec![
            less_update::ReleaseArea {
                title: "Instances".into(),
                items: vec![
                    "Edit and delete instances from the instance menu".into(),
                    "Show loader version in instance summary".into(),
                ],
            },
            less_update::ReleaseArea {
                title: "Launcher Updates".into(),
                items: vec![
                    "Check for updates in Settings".into(),
                    "Show release notes after updating".into(),
                ],
            },
        ],
    }
}
