//! Named UI scenes used for layout snapshots and tests.

use less_core::{Nav, ThemeId};

use super::{Dialog, LessState, Scene};

/// Applies a named scene for snapshots and tests.
///
/// # Arguments
///
/// * `s` - Launcher state to configure for the requested scene.
/// * `scene` - Named UI scene to apply, possibly delegating to wizard, edit, or update scene handlers.
///
/// # Returns
///
/// Nothing. Mutates the state to match the scene's navigation, dialog, and data setup.
///
/// # Examples
///
/// ```rust,ignore
/// apply_scene(&mut state, Scene::SettingsLight);
/// ```
pub fn apply_scene(s: &mut LessState, scene: Scene) {
    if super::wizard::apply_create_scene(s, scene) {
        return;
    }
    if super::scene_edit::apply_scene(s, scene) {
        return;
    }
    if super::scene_update::apply_scene(s, scene) {
        return;
    }
    match scene {
        Scene::Default | Scene::Onboarding => {}
        Scene::OnboardingError => {
            s.draft_username.replace_text("ab");
            s.onboarding_error = Some(
                less_i18n::username_error(s.lang, less_core::UsernameError::Length).to_string(),
            );
        }
        Scene::Home => {
            s.ensure_demo_profile();
            s.nav = Nav::Home;
        }
        Scene::EmptyHome => {
            s.ensure_demo_profile();
            s.instances.clear();
            s.selected_instance.clear();
            s.nav = Nav::Home;
        }
        Scene::Instances => {
            s.ensure_demo_profile();
            s.nav = Nav::Instances;
        }
        Scene::Discover => {
            s.ensure_demo_profile();
            s.nav = Nav::Discover;
            s.real_discovery = false;
            s.discovery_loaded = false;
            s.discovery_error = None;
            s.discovery_context = None;
        }
        Scene::DiscoverMods => {
            s.ensure_demo_profile();
            s.selected_instance = "atm10".into();
            s.nav = Nav::Discover;
            s.real_discovery = false;
            s.discovery_loaded = false;
            s.discovery_error = None;
            s.discovery_context = None;
        }
        Scene::DiscoverList => {
            s.ensure_demo_profile();
            s.selected_instance = "fabric-cobblemon".into();
            s.discovery_view = super::DiscoveryViewMode::List;
            s.nav = Nav::Discover;
            s.real_discovery = false;
            s.discovery_loaded = false;
            s.discovery_error = None;
            s.discovery_context = None;
        }
        Scene::DiscoverLoading => {
            s.ensure_demo_profile();
            s.selected_instance = "fabric-cobblemon".into();
            s.nav = Nav::Discover;
            s.real_discovery = false;
            s.discovery_type = less_discovery::ResourceType::Mod;
            s.discovery_context = s.discovery_context_now();
            s.discovery_query.replace_text("");
            s.discovery_applied_query.clear();
            s.discovery_loaded = false;
            s.discovery_results.clear();
            s.discovery_error = None;
            s.discovery_job = Some(crate::state::DiscoverySearchJob {
                result: std::sync::Arc::new(std::sync::Mutex::new(None)),
            });
        }
        Scene::Accounts => {
            s.ensure_demo_profile();
            s.nav = Nav::Accounts;
        }
        Scene::Console => {
            s.ensure_demo_profile();
            s.nav = Nav::Console;
        }
        Scene::Settings => {
            s.ensure_demo_profile();
            s.nav = Nav::Settings;
            s.general_settings_section = crate::state::GeneralSettingsSection::General;
        }
        Scene::SettingsLanguageOpen => {
            s.ensure_demo_profile();
            s.nav = Nav::Settings;
            s.general_settings_section = crate::state::GeneralSettingsSection::General;
            s.lang_select_open = true;
        }
        Scene::SettingsLight => {
            s.ensure_demo_profile();
            s.theme = ThemeId::Light;
            s.nav = Nav::Settings;
        }
        Scene::SettingsOled => {
            s.ensure_demo_profile();
            s.theme = ThemeId::Oled;
            s.nav = Nav::Settings;
        }
        Scene::SettingsInstances
        | Scene::SettingsJava
        | Scene::SettingsUpdates
        | Scene::InstanceSettings
        | Scene::TitlebarUpdateAvailable
        | Scene::TitlebarUpdateDownloading
        | Scene::ReleaseNotesDialog => {}
        Scene::CreateDialog
        | Scene::CreateDialogSelect
        | Scene::CreateDialogLoading
        | Scene::CreateDialogOffline
        | Scene::CreateDialogError => {}
        Scene::AddAccountDialog => {
            s.ensure_demo_profile();
            s.nav = Nav::Accounts;
            s.open_dialog(Dialog::AddAccount);
        }
        Scene::Launching | Scene::LaunchingLight => {
            if scene == Scene::LaunchingLight {
                s.theme = ThemeId::Light;
            }
            s.ensure_demo_profile();
            if let Some(inst) = s.selected_instance().cloned()
                && let Some(update) = s.launch.begin(0.0, &inst)
            {
                s.apply_update(update);
            }
        }
        Scene::Running | Scene::RunningLight => {
            if scene == Scene::RunningLight {
                s.theme = ThemeId::Light;
            }
            s.ensure_demo_profile();
            if let Some(inst) = s.selected_instance().cloned() {
                if let Some(update) = s.launch.begin(0.0, &inst) {
                    s.apply_update(update);
                }
                for update in s.launch.poll(10.0) {
                    s.apply_update(update);
                }
            }
        }
        Scene::MenuOpen => {
            s.ensure_demo_profile();
            s.instance_menu_open = true;
        }
        Scene::EmptyConsole => {
            s.ensure_demo_profile();
            s.nav = Nav::Console;
            s.clear_logs();
        }
        Scene::CompactSidebar => {
            s.ensure_demo_profile();
            s.nav = Nav::Home;
            s.sidebar_compact = true;
        }
        Scene::EditDialog | Scene::EditDialogAdvanced | Scene::EditDialogError => {}
        Scene::DeleteDialog | Scene::DeleteDialogLight => {
            if scene == Scene::DeleteDialogLight {
                s.theme = ThemeId::Light;
            }
            s.ensure_demo_profile();
            s.nav = Nav::Instances;
            let id = s.selected_instance.clone();
            s.open_dialog(Dialog::DeleteInstance(id));
            s.delete_instance_remove_files = true;
        }
        Scene::InstanceActionsMenu => {
            s.ensure_demo_profile();
            s.nav = Nav::Instances;
            let id = s.selected_instance.clone();
            let anchor = format!("instance-more-{id}");
            s.open_instance_actions_menu(&id, &anchor);
        }
        Scene::AccountMenu => {
            s.ensure_demo_profile();
            s.nav = Nav::Instances;
            s.toggle_sidebar_account_menu();
        }
        Scene::AboutDialog => {
            s.ensure_demo_profile();
            s.open_dialog(Dialog::About);
        }
        Scene::LogoutDialog => {
            s.ensure_demo_profile();
            s.open_dialog(Dialog::LogoutConfirm);
        }
        Scene::ProfilePicker => {
            s.ensure_demo_profile();
            s.onboarded = false;
            s.nav = Nav::Home;
        }
        Scene::DeleteProfileDialog => {
            s.ensure_demo_profile();
            s.onboarded = false;
            s.open_dialog(Dialog::DeleteProfile("acc-1".into()));
        }
    }
}
