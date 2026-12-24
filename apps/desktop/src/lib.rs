//! Less Launcher desktop application (Rune UI).

pub mod state;
pub mod views;
pub mod widgets;

use rune::{AppSpec, Cx, El};

use crate::state::{LessState, Scene, apply_scene};

pub fn view(s: &LessState, cx: &mut Cx<LessState>) -> El {
    views::view(s, cx)
}

pub const SCENES: &[(&str, fn(&mut LessState))] = &[
    ("default", |s| apply_scene(s, Scene::Default)),
    ("onboarding", |s| apply_scene(s, Scene::Onboarding)),
    ("home", |s| apply_scene(s, Scene::Home)),
    ("onboarding-error", |s| apply_scene(s, Scene::OnboardingError)),
    ("instances", |s| apply_scene(s, Scene::Instances)),
    ("discover", |s| apply_scene(s, Scene::Discover)),
    ("accounts", |s| apply_scene(s, Scene::Accounts)),
    ("console", |s| apply_scene(s, Scene::Console)),
    ("settings", |s| apply_scene(s, Scene::Settings)),
    ("create-dialog", |s| apply_scene(s, Scene::CreateDialog)),
    ("add-account-dialog", |s| apply_scene(s, Scene::AddAccountDialog)),
    ("launching", |s| apply_scene(s, Scene::Launching)),
    ("running", |s| apply_scene(s, Scene::Running)),
    ("menu-open", |s| apply_scene(s, Scene::MenuOpen)),
    ("empty-console", |s| apply_scene(s, Scene::EmptyConsole)),
];

pub fn app_spec() -> AppSpec<LessState> {
    AppSpec {
        min_size: Some((1040.0, 700.0)),
        scenes: SCENES,
        poll: Some(state::poll),
        ..AppSpec::new("Less Launcher", (1360.0, 860.0), LessState::default, view)
    }
}

pub fn run() {
    if let Err(err) = less_config::ensure_app_config() {
        eprintln!("[LessLauncher] Could not ensure app config: {err}");
    }
    if let Err(err) = less_profile::ensure_app_profile() {
        eprintln!("[LessLauncher] Could not ensure app profile: {err}");
    }
    rune::run(app_spec());
}

#[cfg(test)]
mod tests {
    use super::*;
    use less_core::{Loader, Nav};
    use less_launch::LaunchPhase;
    use rune::Env;

    fn runtime() -> rune::Runtime<LessState> {
        let spec = AppSpec {
            init: crate::state::demo_state,
            ..app_spec()
        };
        let mut rt = rune::App::new(spec).headless_runtime((1360.0, 860.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt
    }

    fn onboarding_runtime() -> rune::Runtime<LessState> {
        let mut rt = rune::App::new(app_spec()).headless_runtime((1360.0, 860.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt
    }

    #[test]
    fn fresh_launch_shows_onboarding_before_the_main_shell() {
        let rt = onboarding_runtime();
        assert!(!rt.state.onboarded);
        assert!(rt.state.accounts.is_empty());
        assert!(rt.find("onboarding").is_some());
        assert!(rt.find("onboarding-username").is_some());
        assert!(rt.find("view-home").is_none());
        assert!(rt.find("play-btn").is_none());
    }

    #[test]
    fn onboarding_rejects_invalid_usernames() {
        let mut rt = onboarding_runtime();
        rt.update(|s, _| s.draft_username.replace_text("ab"));
        rt.frame(0.0);
        let (x, y) = rt.find("onboarding-submit").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(!rt.state.onboarded);
        assert!(rt.state.accounts.is_empty());
        assert!(rt.state.onboarding_error.is_some());
        assert!(rt.find("onboarding-error").is_some());
        assert!(rt.find("onboarding").is_some());

        // Submitting a valid username afterwards succeeds and clears the error.
        rt.update(|s, _| s.draft_username.replace_text("Miner_01"));
        rt.frame(0.0);
        let (x, y) = rt.find("onboarding-submit").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.onboarded);
        assert!(rt.state.onboarding_error.is_none());
        assert_eq!(rt.state.active_account().username, "Miner_01");
    }

    #[test]
    fn onboarding_creates_a_profile_with_the_entered_username() {
        let mut rt = onboarding_runtime();
        rt.update(|s, _| s.draft_username.replace_text("  Miner_01  "));
        rt.frame(0.0);
        let (x, y) = rt.find("onboarding-submit").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.onboarded);
        assert_eq!(rt.state.accounts.len(), 1);
        assert_eq!(rt.state.active_account().username, "Miner_01");
        assert_eq!(rt.state.active_account().initials(), "MI");
        assert!(rt.find("onboarding").is_none());
        assert!(rt.find("view-home").is_some());
        assert!(rt.state.logs.iter().any(|l| l.message.contains("Created profile Miner_01")));

        let (x, y) = rt.find("nav-accounts").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.find("account-card-acc-offline-1").is_some());
    }

    #[test]
    fn app_boots_on_home_with_seeded_instances() {
        let rt = runtime();
        assert_eq!(rt.state.nav, Nav::Home);
        assert_eq!(rt.state.instances.len(), 4);
        assert!(rt.find("view-home").is_some());
        assert!(rt.find("play-btn").is_some());
        assert!(rt.find("nav-home").is_some());
        assert!(rt.find("instance-trigger").is_some());
    }

    #[test]
    fn navigation_buttons_switch_views() {
        let mut rt = runtime();
        let (x, y) = rt.find("nav-instances").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.nav, Nav::Instances);
        assert!(rt.find("view-instances").is_some());

        let (x, y) = rt.find("nav-settings").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.nav, Nav::Settings);
        assert!(rt.find("view-settings").is_some());
    }

    #[test]
    fn selecting_an_instance_from_the_picker_updates_hero_and_launch_bar() {
        let mut rt = runtime();
        let (x, y) = rt.find("instance-trigger").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.instance_menu_open);
        assert!(rt.find("instance-menu").is_some());

        let (x, y) = rt.find("menu-instance-fabric-cobblemon").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.selected_instance, "fabric-cobblemon");
        assert!(!rt.state.instance_menu_open);
        assert_eq!(rt.state.selected_instance().ram_gb, 8);
    }

    #[test]
    fn launch_runs_steps_and_stops_back_to_idle() {
        let mut rt = runtime();
        let (x, y) = rt.find("play-btn").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.launch.phase(), LaunchPhase::Preparing);

        for _ in 0..30 {
            rt.frame(0.1);
        }
        assert_eq!(rt.state.launch.phase(), LaunchPhase::Running);
        assert!(rt.state.logs.iter().any(|l| l.message.contains("launched successfully")));

        let (x, y) = rt.find("play-btn").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.launch.phase(), LaunchPhase::Idle);
        assert_eq!(rt.state.launch.progress(), 0);
    }

    #[test]
    fn create_instance_dialog_validates_and_adds_an_instance() {
        let mut rt = runtime();
        rt.update(|s, _| s.open_dialog(crate::state::Dialog::CreateInstance));
        rt.frame(0.0);
        assert!(rt.find("dialog-create-instance").is_some());

        // Empty name is rejected.
        let (x, y) = rt.find("dialog-create").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.dialog_error.is_some());
        assert_eq!(rt.state.instances.len(), 4);

        rt.update(|s, _| {
            s.draft_name.replace_text("Skyblock");
            s.draft_version.replace_text("1.21.4");
            s.draft_loader = Loader::Fabric;
        });
        rt.frame(0.0);
        let (x, y) = rt.find("dialog-create").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.instances.len(), 5);
        assert_eq!(rt.state.selected_instance().name, "Skyblock");
        assert_eq!(rt.state.dialog, crate::state::Dialog::None);
    }

    #[test]
    fn adding_and_switching_accounts_updates_sidebar() {
        let mut rt = runtime();
        rt.update(|s, _| s.nav = Nav::Accounts);
        rt.frame(0.0);
        let (x, y) = rt.find("account-add").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.find("dialog-add-account").is_some());

        rt.update(|s, _| s.draft_username.replace_text("Builder_99"));
        rt.frame(0.0);
        let (x, y) = rt.find("dialog-add-account-submit").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.accounts.len(), 3);
        assert_eq!(rt.state.active_account().username, "Builder_99");
        assert_eq!(rt.state.dialog, crate::state::Dialog::None);

        let (x, y) = rt.find("account-card-acc-1").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.active_account().username, "Steve_VN");
    }

    #[test]
    fn discover_filters_and_install_marks_modpack() {
        let mut rt = runtime();
        rt.update(|s, _| s.nav = Nav::Discover);
        rt.frame(0.0);
        assert!(rt.find("modpack-Fabulously Optimized").is_some());
        let (x, y) = rt.find("filter-Tối ưu FPS").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.find("modpack-Fabulously Optimized").is_some());
        assert!(rt.find("modpack-All the Mods 10").is_none());

        let (x, y) = rt.find("install-Fabulously Optimized").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.installed("Fabulously Optimized"));
        assert!(rt.state.logs.iter().any(|l| l.message.contains("Queued Fabulously Optimized")));
    }

    #[test]
    fn settings_ram_slider_edits_selected_instance() {
        let mut rt = runtime();
        rt.update(|s, _| s.nav = Nav::Settings);
        rt.frame(0.0);
        let (x, y) = rt.find("ram-slider").unwrap();
        rt.pointer_down(x + 180.0, y);
        rt.pointer_up(x + 180.0, y);
        rt.frame(0.0);
        assert!(rt.state.selected_instance().ram_gb > 6);
    }

    #[test]
    fn console_filter_and_clear_work() {
        let mut rt = runtime();
        rt.update(|s, _| s.nav = Nav::Console);
        rt.frame(0.0);
        assert!(rt.find("log-2").is_some());
        let (x, y) = rt.find("log-filter-WARN").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.log_filter, less_core::LogFilter::Warn);
        assert_eq!(rt.state.visible_logs().count(), 1);

        let (x, y) = rt.find("console-clear").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.logs.is_empty());
    }

    #[test]
    fn switching_language_updates_ui_and_seed_content() {
        let mut rt = runtime();
        assert_eq!(rt.state.lang, less_i18n::Lang::Vi);
        rt.update(|s, tx| s.set_lang(less_i18n::Lang::En, tx));
        rt.frame(0.0);
        assert_eq!(rt.state.lang, less_i18n::Lang::En);
        assert!(rt.state.news().iter().any(|n| n.tag == "NEW"));
        assert_eq!(rt.state.selected_instance().last_played, "Today");

        rt.update(|s, _| s.nav = Nav::Discover);
        rt.frame(0.0);
        assert!(rt.find("filter-Performance boost").is_some());
        assert!(rt.find("filter-Tối ưu FPS").is_none());

        // Switching back restores the Vietnamese labels.
        rt.update(|s, tx| s.set_lang(less_i18n::Lang::Vi, tx));
        rt.frame(0.0);
        assert!(rt.find("filter-Tối ưu FPS").is_some());
    }

    #[test]
    fn language_selectbox_picks_english_from_settings() {
        let mut rt = runtime();
        rt.update(|s, _| s.nav = Nav::Settings);
        rt.frame(0.0);
        let (x, y) = rt.find("language-select-trigger").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.lang_select_open);

        let (x, y) = rt.find("language-select-option-en").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.lang, less_i18n::Lang::En);
        assert!(!rt.state.lang_select_open);
        assert!(rt.find("language-select-trigger").is_some());
    }

    #[test]
    fn toast_expires_after_its_deadline() {
        let mut rt = runtime();
        rt.update(|s, tx| {
            s.toast("hello", crate::state::ToastKind::Info);
            s.arm_timers(tx);
        });
        rt.frame(0.0);
        assert!(rt.find("toast-1").is_some());
        rt.frame(3.0);
        assert!(rt.state.toasts.is_empty());
        assert!(rt.find("toast-1").is_none());
    }
}
