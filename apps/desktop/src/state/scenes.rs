//! Named UI scenes used for layout snapshots and tests.

use less_core::Nav;

use super::{Dialog, LessState, Scene};

/// Applies a named scene for snapshots and tests.
pub fn apply_scene(s: &mut LessState, scene: Scene) {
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
        }
        Scene::SettingsLanguageOpen => {
            s.ensure_demo_profile();
            s.nav = Nav::Settings;
            s.lang_select_open = true;
        }
        Scene::CreateDialog => {
            s.ensure_demo_profile();
            s.nav = Nav::Instances;
            s.open_dialog(Dialog::CreateInstance);
        }
        Scene::CreateDialogSelect => {
            s.ensure_demo_profile();
            s.nav = Nav::Instances;
            s.auto_fetch_manifest = false;
            s.wizard_versions = None;
            s.wizard_manifest_job = None;
            s.open_dialog(Dialog::CreateInstance);
            s.wizard_select_open = Some(less_instance::ARG_MINECRAFT_VERSION.to_string());
        }
        Scene::AddAccountDialog => {
            s.ensure_demo_profile();
            s.nav = Nav::Accounts;
            s.open_dialog(Dialog::AddAccount);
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
        Scene::EditDialog => {
            s.ensure_demo_profile();
            s.nav = Nav::Instances;
            let id = s.selected_instance.clone();
            s.open_dialog(Dialog::EditInstance(id));
        }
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
    }
}
