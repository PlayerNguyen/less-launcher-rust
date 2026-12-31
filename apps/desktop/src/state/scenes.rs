//! Named UI scenes used for layout snapshots and tests.

use less_core::{Nav, ThemeId};

use super::{Dialog, LessState, Scene};

/// Applies a named scene for snapshots and tests.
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
        Scene::AddAccountMicrosoft => {
            s.ensure_demo_profile();
            s.nav = Nav::Accounts;
            s.open_dialog(Dialog::AddAccount);
            s.draft_account_kind = less_core::AccountKind::Microsoft;
            s.microsoft_login_code = Some(less_launch::DeviceCodeResponse {
                device_code: String::new(),
                user_code: "ABCD-EFGH".into(),
                verification_uri: "https://microsoft.com/link".into(),
                expires_in: 900,
                interval: 5,
                message: String::new(),
            });
            s.microsoft_login = Some(crate::state::MicrosoftLoginJob {
                result: std::sync::Arc::new(std::sync::Mutex::new(None)),
                code: std::sync::Arc::new(std::sync::Mutex::new(None)),
                cancel: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            });
        }
        Scene::Launching => {
            s.ensure_demo_profile();
            if let Some(inst) = s.selected_instance().cloned()
                && let Some(update) = s.launch.begin(0.0, &inst)
            {
                s.apply_update(update);
            }
        }
        Scene::Running => {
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
        Scene::DeleteDialog => {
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
