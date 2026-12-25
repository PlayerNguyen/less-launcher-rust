//! Less Launcher desktop application (Rune UI).

pub mod state;
pub mod views;
pub mod widgets;

use rune::{AppSpec, Cx, El};

use crate::state::{LessState, Scene, apply_scene};

/// Height of the Rune-drawn title bar shared by the native window chrome and the root view.
pub const TITLEBAR_HEIGHT: f32 = 42.0;

/// Top-left of macOS's native close button. The three traffic lights keep AppKit's 14 pt
/// diameter and 23 pt pitch, so they end 76 pt from the window's left edge.
const MAC_TRAFFIC_LIGHTS: (f32, f32) = (16.0, 14.0);
/// Horizontal room the native macOS traffic lights take in the title bar.
pub const MAC_TRAFFIC_LIGHTS_INSET: f32 = 76.0;

/// The app's window chrome: native traffic lights on macOS, custom caption buttons elsewhere.
pub fn titlebar() -> rune::Titlebar {
    rune::Titlebar::new(TITLEBAR_HEIGHT)
        .traffic_lights(MAC_TRAFFIC_LIGHTS.0, MAC_TRAFFIC_LIGHTS.1)
        .controls(cfg!(target_os = "macos"))
        .own_frame(true)
}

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
    ("create-dialog-select", |s| apply_scene(s, Scene::CreateDialogSelect)),
    ("add-account-dialog", |s| apply_scene(s, Scene::AddAccountDialog)),
    ("launching", |s| apply_scene(s, Scene::Launching)),
    ("running", |s| apply_scene(s, Scene::Running)),
    ("menu-open", |s| apply_scene(s, Scene::MenuOpen)),
    ("empty-console", |s| apply_scene(s, Scene::EmptyConsole)),
    ("compact-sidebar", |s| apply_scene(s, Scene::CompactSidebar)),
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
    let spec = AppSpec {
        init: state::load_persisted_state,
        ..app_spec()
    };
    rune::App::new(spec)
        .titlebar(titlebar())
        .run();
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

    fn click(rt: &mut rune::Runtime<LessState>, key: &str) {
        let (x, y) = rt.find(key).unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
    }

    fn submit_onboarding(rt: &mut rune::Runtime<LessState>, username: &str) {
        rt.update(|s, _| s.draft_username.replace_text(username));
        rt.frame(0.0);
        click(rt, "onboarding-submit");
    }

    fn temp_fake_java(tag: &str) -> (std::path::PathBuf, String) {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "less-launcher-fake-{tag}-{}-{unique}.exe",
            std::process::id()
        ));
        std::fs::write(&path, b"fake").unwrap();
        let text = path.to_string_lossy().into_owned();
        (path, text)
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
        submit_onboarding(&mut rt, "ab");
        assert!(!rt.state.onboarded);
        assert!(rt.state.accounts.is_empty());
        assert!(rt.state.onboarding_error.is_some());
        assert!(rt.find("onboarding-error").is_some());
        assert!(rt.find("onboarding").is_some());

        // Submitting a valid username afterwards succeeds and clears the error.
        submit_onboarding(&mut rt, "Miner_01");
        assert!(rt.state.onboarded);
        assert!(rt.state.onboarding_error.is_none());
        assert_eq!(rt.state.active_account().username, "Miner_01");
    }

    #[test]
    fn onboarding_creates_a_profile_with_the_entered_username() {
        let mut rt = onboarding_runtime();
        submit_onboarding(&mut rt, "  Miner_01  ");
        assert!(rt.state.onboarded);
        assert_eq!(rt.state.accounts.len(), 1);
        assert_eq!(rt.state.active_account().username, "Miner_01");
        assert_eq!(rt.state.active_account().initials(), "MI");
        assert!(rt.find("onboarding").is_none());
        assert!(rt.find("view-home").is_some());
        assert!(rt.state.logs.iter().any(|l| l.message.contains("Created profile Miner_01")));

        click(&mut rt, "nav-accounts");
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
        assert_eq!(rt.state.selected_instance().unwrap().ram_gb, 8);
    }

    #[test]
    fn launch_runs_steps_and_stops_back_to_idle() {
        let mut rt = runtime();
        click(&mut rt, "play-btn");
        assert_eq!(rt.state.launch.phase(), LaunchPhase::Preparing);

        for _ in 0..30 {
            rt.frame(0.1);
        }
        assert_eq!(rt.state.launch.phase(), LaunchPhase::Running);
        assert!(rt.state.logs.iter().any(|l| l.message.contains("launched successfully")));

        click(&mut rt, "play-btn");
        assert_eq!(rt.state.launch.phase(), LaunchPhase::Idle);
        assert_eq!(rt.state.launch.progress(), 0);
    }

    #[test]
    fn real_launch_starts_and_cancels_without_blocking_the_ui_thread() {
        let root = std::env::temp_dir().join(format!(
            "less-launcher-real-launch-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        // Hold the manifest connection open so the worker blocks while the UI thread stays free.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let manifest_url = format!(
            "http://{}/manifest.json",
            listener.local_addr().unwrap()
        );
        let mut rt = runtime();
        rt.update(|s, _| {
            s.real_launch = true;
            s.launch_data_root = Some(root.clone());
            s.launch_endpoints.manifest_url = manifest_url;
        });
        rt.frame(0.0);

        let request = rt.state.build_launch_request(&rt.state.selected_instance().unwrap().clone());
        assert_eq!(request.instance.id, rt.state.selected_instance, "request carries selected instance");
        assert_eq!(request.data_root.as_deref(), Some(root.as_path()));
        assert!(matches!(
            request.auth,
            less_launch::LaunchAuth::MicrosoftDeviceFlow | less_launch::LaunchAuth::Offline { .. }
        ));

        let started = std::time::Instant::now();
        click(&mut rt, "play-btn");
        assert!(
            started.elapsed() < std::time::Duration::from_millis(500),
            "play button must return immediately"
        );
        assert_eq!(rt.state.launch.phase(), less_launch::LaunchPhase::Preparing);
        assert!(rt.state.launch.is_active());

        // The frame timer keeps the UI responsive while the worker waits on I/O.
        let frame_start = std::time::Instant::now();
        rt.frame(0.05);
        assert!(
            frame_start.elapsed() < std::time::Duration::from_millis(500),
            "UI frame blocked during launch"
        );

        // Clicking again cancels the in-progress launch immediately.
        let cancel_start = std::time::Instant::now();
        click(&mut rt, "play-btn");
        assert!(cancel_start.elapsed() < std::time::Duration::from_millis(500));
        assert_eq!(rt.state.launch.phase(), less_launch::LaunchPhase::Idle);
        assert!(
            rt.state
                .logs
                .iter()
                .any(|entry| entry.message.contains("Launch cancelled"))
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn create_instance_wizard_validates_and_adds_a_vanilla_instance() {
        let mut rt = runtime();
        rt.update(|s, _| s.open_dialog(crate::state::Dialog::CreateInstance));
        rt.frame(0.0);
        assert!(rt.find("dialog-create-instance").is_some());
        assert!(rt.find("wizard-provider-vanilla").is_some());
        assert!(rt.find("wizard-arg-name").is_some());
        assert!(rt.find("wizard-arg-minecraft_version-trigger").is_some());
        assert!(rt.find("wizard-arg-minecraft_version-option-1.21.4").is_none());
        assert_eq!(rt.state.wizard_provider, "vanilla");
        assert_eq!(rt.state.wizard_value("minecraft_version"), Some("1.21.4"));
        let default_name = rt.state.wizard_value("name").unwrap().to_string();
        assert_eq!(
            default_name.split(' ').count(),
            2,
            "a random simple name should be prefilled"
        );
        assert!(rt.find("wizard-name-randomize").is_some());

        // Empty name is rejected after clearing the suggestion.
        rt.update(|s, _| s.set_wizard_value("name", ""));
        rt.frame(0.0);
        let (x, y) = rt.find("dialog-create").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.dialog_error.is_some());
        assert_eq!(rt.state.instances.len(), 4);

        rt.update(|s, _| s.set_wizard_value("name", "Skyblock"));
        rt.frame(0.0);
        click(&mut rt, "wizard-arg-minecraft_version-trigger");
        assert_eq!(
            rt.state.wizard_select_open.as_deref(),
            Some("minecraft_version")
        );
        assert!(rt.find("wizard-arg-minecraft_version-option-1.21.4").is_some());
        click(&mut rt, "wizard-arg-minecraft_version-option-1.20.1");
        assert_eq!(rt.state.wizard_value("minecraft_version"), Some("1.20.1"));
        assert_eq!(rt.state.wizard_select_open, None);
        click(&mut rt, "dialog-create");
        assert_eq!(rt.state.instances.len(), 5);
        let selected = rt.state.selected_instance().unwrap();
        assert_eq!(selected.name, "Skyblock");
        assert_eq!(selected.version, "1.20.1");
        assert_eq!(selected.loader, Loader::Vanilla);
        assert_eq!(selected.provider, "vanilla");
        assert_eq!(rt.state.dialog, crate::state::Dialog::None);
    }

    #[test]
    fn wizard_renders_minecraft_versions_from_manifest() {
        let mut rt = runtime();
        rt.update(|s, _| s.open_dialog(crate::state::Dialog::CreateInstance));
        rt.update(|s, _| {
            s.set_wizard_value("name", "Manifest World");
            s.wizard_manifest_job = Some(crate::state::ManifestJob {
                result: std::sync::Arc::new(std::sync::Mutex::new(Some(Ok(vec![
                    "1.23.0".to_string(),
                    "1.22.0".to_string(),
                    "1.21.4".to_string(),
                ])))),
            });
        });
        rt.frame(0.0);

        assert!(rt.state.wizard_manifest_job.is_none());
        assert_eq!(
            rt.state.wizard_versions,
            Some(vec![
                "1.23.0".to_string(),
                "1.22.0".to_string(),
                "1.21.4".to_string()
            ])
        );
        assert_eq!(rt.state.wizard_value("name"), Some("Manifest World"));
        assert_eq!(
            rt.state.wizard_value("minecraft_version"),
            Some("1.23.0"),
            "manifest replaces the fallback list and selects its newest release"
        );

        let wizard = rt.state.wizard_definition().unwrap();
        let version_arg = wizard.argument("minecraft_version").unwrap();
        match &version_arg.kind {
            less_instance::WizardArgumentKind::Select { options } => {
                let values: Vec<&str> = options.iter().map(|o| o.value.as_str()).collect();
                assert_eq!(values, ["1.23.0", "1.22.0", "1.21.4"]);
            }
            other => panic!("expected select input, got {other:?}"),
        }

        click(&mut rt, "wizard-arg-minecraft_version-trigger");
        assert!(rt.find("wizard-arg-minecraft_version-option-1.22.0").is_some());
        assert!(rt.find("wizard-arg-minecraft_version-option-1.21.4").is_some());
        click(&mut rt, "wizard-arg-minecraft_version-option-1.22.0");
        click(&mut rt, "dialog-create");
        let selected = rt.state.selected_instance().unwrap();
        assert_eq!(selected.name, "Manifest World");
        assert_eq!(selected.version, "1.22.0");
    }

    #[test]
    fn manifest_fetch_failure_keeps_fallback_versions_and_reports_status() {
        let mut rt = runtime();
        rt.update(|s, _| s.open_dialog(crate::state::Dialog::CreateInstance));
        rt.update(|s, _| {
            s.wizard_manifest_job = Some(crate::state::ManifestJob {
                result: std::sync::Arc::new(std::sync::Mutex::new(Some(Err(
                    "offline".to_string(),
                )))),
            });
        });
        rt.frame(0.0);
        assert!(rt.state.wizard_manifest_job.is_none());
        assert_eq!(
            rt.state.wizard_manifest_error.as_deref(),
            Some("offline")
        );
        assert_eq!(rt.state.wizard_value("minecraft_version"), Some("1.21.4"));
        assert!(rt.find("wizard-manifest-status").is_some());
        assert!(rt.find("wizard-arg-minecraft_version-trigger").is_some());
    }

    #[test]
    fn wizard_name_input_accepts_typed_text() {
        let mut rt = runtime();
        rt.update(|s, _| {
            s.open_dialog(crate::state::Dialog::CreateInstance);
            s.set_wizard_value("name", "");
        });
        rt.frame(0.0);
        click(&mut rt, "wizard-arg-name");
        rt.paste("Typed World");
        rt.frame(0.0);
        assert_eq!(rt.state.wizard_value("name"), Some("Typed World"));
        click(&mut rt, "dialog-create");
        assert_eq!(rt.state.instances.len(), 5);
        assert_eq!(rt.state.selected_instance().unwrap().name, "Typed World");
    }

    #[test]
    fn wizard_randomizes_instance_name_with_simple_words() {
        let mut rt = runtime();
        rt.update(|s, _| s.open_dialog(crate::state::Dialog::CreateInstance));
        rt.frame(0.0);
        let first = rt.state.wizard_value("name").unwrap().to_string();
        assert_eq!(first.split(' ').count(), 2);
        assert!(!first.trim().is_empty());

        click(&mut rt, "wizard-name-randomize");
        let second = rt.state.wizard_value("name").unwrap().to_string();
        assert_eq!(second.split(' ').count(), 2);
        assert!(second.chars().all(|character| character.is_ascii_alphanumeric() || character == ' '));
    }

    #[test]
    fn wizard_rejects_unsupported_minecraft_versions() {
        let mut rt = runtime();
        rt.update(|s, _| s.open_dialog(crate::state::Dialog::CreateInstance));
        rt.update(|s, _| {
            s.set_wizard_value("name", "Future");
            s.set_wizard_value("minecraft_version", "9.9.9");
        });
        rt.frame(0.0);
        click(&mut rt, "dialog-create");
        assert!(rt.state.dialog_error.is_some());
        assert_eq!(rt.state.instances.len(), 4);
        assert_eq!(rt.state.dialog, crate::state::Dialog::CreateInstance);

        rt.update(|s, _| s.select_wizard_provider("fabric"));
        rt.frame(0.0);
        assert_eq!(rt.state.wizard_provider, "fabric");
        assert_eq!(rt.state.dialog, crate::state::Dialog::CreateInstance);
        click(&mut rt, "dialog-create");
        assert!(matches!(
            rt.state.dialog_error.as_deref(),
            Some(message) if !message.is_empty()
        ));
    }

    #[test]
    fn titlebar_window_buttons_minimize_and_close_the_app() {
        let mut rt = runtime();
        if cfg!(target_os = "macos") {
            // macOS keeps its native traffic lights; the app draws no caption buttons.
            assert!(rt.find("win-min").is_none());
            assert!(rt.find("win-max").is_none());
            assert!(rt.find("win-close").is_none());
            return;
        }
        click(&mut rt, "win-min");
        assert!(rt.host.minimize.field(), "minimize button requests a window minimize");

        click(&mut rt, "win-close");
        assert_eq!(rt.take_shell_request(), Some(rune::Shell::Close));
    }

    #[test]
    fn titlebar_uses_native_traffic_lights_on_macos() {
        let bar = titlebar();
        assert_eq!(bar.has_controls(), cfg!(target_os = "macos"));
        assert_eq!(bar.traffic_lights_origin(), Some(MAC_TRAFFIC_LIGHTS));
        assert_eq!(bar.height(), TITLEBAR_HEIGHT);
    }

    #[test]
    fn sidebar_toggle_compacts_and_expands_the_navigation() {
        let mut rt = runtime();
        let compact_width = if cfg!(target_os = "macos") { 76.0 } else { 64.0 };
        assert_eq!(rt.presented("sidebar").unwrap().0[2], 226.0);
        assert!(rt.find("nav-instances").is_some());
        assert!(rt.find("sidebar-account").is_some());

        click(&mut rt, "sidebar-toggle");
        assert!(rt.state.sidebar_compact);
        assert_eq!(rt.presented("sidebar").unwrap().0[2], compact_width);
        assert!(rt.find("nav-instances").is_some());

        click(&mut rt, "nav-instances");
        assert_eq!(rt.state.nav, Nav::Instances);
        assert!(rt.find("view-instances").is_some());

        click(&mut rt, "sidebar-account");
        assert_eq!(rt.state.nav, Nav::Accounts);

        click(&mut rt, "sidebar-toggle");
        assert!(!rt.state.sidebar_compact);
        assert_eq!(rt.presented("sidebar").unwrap().0[2], 226.0);
    }

    #[test]
    fn titlebar_brand_width_matches_the_sidebar() {
        let mut rt = runtime();
        let assert_aligned = |rt: &rune::Runtime<LessState>| {
            let sidebar = rt.presented("sidebar").unwrap().0;
            let brand = rt.presented("titlebar-brand").unwrap().0;
            assert_eq!(brand[0], sidebar[0]);
            assert_eq!(brand[2], sidebar[2]);
            assert_eq!(brand[0] + brand[2], sidebar[0] + sidebar[2]);
        };
        assert_aligned(&rt);

        click(&mut rt, "sidebar-toggle");
        assert_aligned(&rt);
    }

    #[test]
    fn sidebar_footer_aligns_with_the_launch_bar() {
        let rt = runtime();
        let sidebar = rt.presented("sidebar").unwrap().0;
        let footer = rt.presented("sidebar-footer").unwrap().0;
        let launch = rt.presented("launch-bar").unwrap().0;
        assert_eq!(sidebar[1], 43.0);
        assert_eq!(sidebar[1] + sidebar[3], footer[1] + footer[3]);
        assert_eq!(footer[1] + footer[3], launch[1] + launch[3]);
        assert_eq!(launch[1] - footer[1], 1.0);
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
        assert!(
            rt.state.instances.is_empty(),
            "a newly added profile must not inherit the previous profile's instances"
        );
        assert_eq!(rt.state.selected_instance, "");

        let (x, y) = rt.find("account-card-acc-1").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.active_account().username, "Steve_VN");
        assert_eq!(rt.state.instances.len(), 4);
    }

    #[test]
    fn each_profile_keeps_its_own_instance_list_and_selection() {
        let mut rt = runtime();
        let alex_id = rt.state.accounts[1].id.clone();

        rt.update(|s, _| {
            s.open_dialog(crate::state::Dialog::CreateInstance);
            s.set_wizard_value("name", "Steve New World");
            s.set_wizard_value("minecraft_version", "1.21.1");
        });
        rt.update(|s, tx| s.submit_create_instance(tx));
        rt.frame(0.0);
        assert_eq!(rt.state.instances.len(), 5);
        let steve_new_id = rt.state.selected_instance.clone();
        assert_eq!(rt.state.selected_instance().unwrap().version, "1.21.1");

        rt.update(|s, tx| s.switch_account(1, tx));
        rt.frame(0.0);
        assert_eq!(rt.state.accounts[rt.state.active_account].id, alex_id);
        assert_eq!(rt.state.instances.len(), 2);
        assert_eq!(rt.state.selected_instance, "vanilla-1214");
        assert!(!rt.state.instances.iter().any(|i| i.name == "Steve New World"));

        rt.update(|s, _| {
            s.open_dialog(crate::state::Dialog::CreateInstance);
            s.set_wizard_value("name", "Alex World");
            s.set_wizard_value("minecraft_version", "1.18.2");
        });
        rt.update(|s, tx| s.submit_create_instance(tx));
        rt.frame(0.0);
        assert_eq!(rt.state.instances.len(), 3);
        assert_eq!(rt.state.selected_instance().unwrap().name, "Alex World");
        assert_eq!(rt.state.selected_instance().unwrap().version, "1.18.2");

        rt.update(|s, tx| s.switch_account(0, tx));
        rt.frame(0.0);
        assert_eq!(rt.state.instances.len(), 5);
        assert_eq!(rt.state.selected_instance, steve_new_id);
        assert!(rt.state.instances.iter().any(|i| i.name == "Steve New World"));
        assert!(!rt.state.instances.iter().any(|i| i.name == "Alex World"));
    }

    #[test]
    fn per_profile_instances_persist_and_reload() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "less-launcher-profile-instances-{}-{unique}",
            std::process::id()
        ));
        let store = less_profile::ProfileStore::new(dir.join("profile.json"));

        let mut rt = runtime();
        rt.update(|s, _| s.profile_store = Some(store.clone()));
        rt.update(|s, _| {
            s.open_dialog(crate::state::Dialog::CreateInstance);
            s.set_wizard_value("name", "Steve Saved");
            s.set_wizard_value("minecraft_version", "1.20.6");
        });
        rt.update(|s, tx| s.submit_create_instance(tx));
        rt.frame(0.0);

        rt.update(|s, tx| s.switch_account(1, tx));
        rt.frame(0.0);
        rt.update(|s, _| {
            s.open_dialog(crate::state::Dialog::CreateInstance);
            s.set_wizard_value("name", "Alex Saved");
            s.set_wizard_value("minecraft_version", "1.16.5");
        });
        rt.update(|s, tx| s.submit_create_instance(tx));
        rt.frame(0.0);

        let saved = store.load().unwrap();
        let steve = saved.find("acc-1").unwrap();
        assert_eq!(steve.instances.len(), 5);
        assert_eq!(steve.selected_instance().unwrap().name, "Steve Saved");
        assert_eq!(steve.selected_instance().unwrap().version, "1.20.6");
        let alex = saved.find("acc-2").unwrap();
        assert_eq!(alex.instances.len(), 3);
        assert_eq!(alex.selected_instance().unwrap().name, "Alex Saved");
        assert_eq!(alex.selected_instance().unwrap().version, "1.16.5");
        assert_eq!(saved.active.as_deref(), Some("acc-2"));

        let reopened = crate::state::state_from_profile_data(&saved);
        assert_eq!(reopened.active_account().username, "Alex_Builder");
        assert_eq!(reopened.instances.len(), 3);
        assert_eq!(reopened.selected_instance().unwrap().name, "Alex Saved");

        let mut reopened_rt = runtime();
        reopened_rt.update(|s, _| *s = reopened);
        reopened_rt.frame(0.0);
        reopened_rt.update(|s, tx| s.switch_account(0, tx));
        reopened_rt.frame(0.0);
        assert_eq!(reopened_rt.state.instances.len(), 5);
        assert_eq!(
            reopened_rt.state.selected_instance().unwrap().name,
            "Steve Saved"
        );
        assert_eq!(reopened_rt.state.selected_instance().unwrap().version, "1.20.6");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn new_profile_without_instances_renders_empty_states_safely() {
        let mut rt = onboarding_runtime();
        submit_onboarding(&mut rt, "Miner_01");
        assert!(rt.state.instances.is_empty());
        assert_eq!(rt.state.selected_instance, "");
        assert!(rt.find("view-home").is_some());
        assert!(rt.find("hero-empty").is_some());
        assert!(rt.find("hero-create-instance").is_some());

        click(&mut rt, "play-btn");
        assert_eq!(rt.state.launch.phase(), LaunchPhase::Idle);

        rt.update(|s, _| s.switch_view(Nav::Settings));
        rt.frame(0.0);
        assert!(rt.find("settings-ram").is_some());
        assert!(rt.find("ram-slider").is_none());

        click(&mut rt, "nav-instances");
        assert!(rt.find("empty-state").is_some());
        click(&mut rt, "instance-create");
        assert!(rt.find("dialog-create-instance").is_some());
        rt.update(|s, _| s.set_wizard_value("name", "First World"));
        rt.frame(0.0);
        click(&mut rt, "dialog-create");
        assert_eq!(rt.state.instances.len(), 1);
        assert_eq!(rt.state.selected_instance().unwrap().name, "First World");

        click(&mut rt, "nav-home");
        assert!(rt.find("hero").is_some());
        assert!(rt.find("hero-empty").is_none());
    }

    #[test]
    fn discover_filters_and_install_marks_modpack() {
        let mut rt = runtime();
        rt.update(|s, _| s.nav = Nav::Discover);
        rt.frame(0.0);
        assert!(rt.find("modpack-Fabulously Optimized").is_some());
        let (x, y) = rt.find("filter-Performance boost").unwrap();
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
        assert!(rt.state.selected_instance().unwrap().ram_gb > 6);
    }

    #[test]
    fn console_log_text_is_selectable_and_copyable() {
        use rune::{Key, KeyEvent, Mods};

        let mut rt = runtime();
        rt.update(|s, _| s.nav = Nav::Console);
        rt.frame(0.0);
        let element = rt
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some("log-message-2"))
            .expect("log message text");
        let x = element.rect[0] + 20.0;
        let y = element.rect[1] + element.rect[3] / 2.0;
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.frame(1.0 / 60.0);
        for step in 1..=6 {
            rt.pointer_move(x + 20.0 * step as f32, y);
            rt.frame(1.0 / 60.0);
        }
        rt.pointer_up(x + 120.0, y);
        rt.frame(1.0 / 60.0);
        let selected = rt.selected_text().expect("drag should select log text");
        assert!(!selected.is_empty(), "selected log text was empty");
        assert!(
            rt.state
                .logs
                .iter()
                .any(|entry| entry.message.contains(selected.trim()) || selected.contains(&entry.message)),
            "selected text should come from the logs: {selected:?}"
        );

        rt.key(KeyEvent {
            key: Key::Command('c'),
            mods: Mods {
                cmd: true,
                ..Mods::default()
            },
        });
        rt.frame(0.0);
        assert!(rt.take_copy_request().is_some(), "Cmd+C should copy selected log text");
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
        assert_eq!(rt.state.lang, less_i18n::Lang::En);
        assert!(rt.state.news().iter().any(|n| n.tag == "NEW"));
        assert_eq!(rt.state.selected_instance().unwrap().last_played, "Today");

        rt.update(|s, tx| s.set_lang(less_i18n::Lang::Vi, tx));
        rt.frame(0.0);
        assert_eq!(rt.state.lang, less_i18n::Lang::Vi);
        assert_eq!(rt.state.selected_instance().unwrap().last_played, "Hôm nay");

        rt.update(|s, _| s.nav = Nav::Discover);
        rt.frame(0.0);
        assert!(rt.find("filter-Tối ưu FPS").is_some());
        assert!(rt.find("filter-Performance boost").is_none());

        // Switching back restores the English labels.
        rt.update(|s, tx| s.set_lang(less_i18n::Lang::En, tx));
        rt.frame(0.0);
        assert!(rt.find("filter-Performance boost").is_some());
    }

    #[test]
    fn language_selectbox_picks_vietnamese_from_settings() {
        let mut rt = runtime();
        rt.update(|s, _| s.nav = Nav::Settings);
        rt.frame(0.0);
        let (x, y) = rt.find("language-select-trigger").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.lang_select_open);

        let (x, y) = rt.find("language-select-option-vi").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.lang, less_i18n::Lang::Vi);
        assert!(!rt.state.lang_select_open);
        assert!(rt.find("language-select-trigger").is_some());
    }

    #[test]
    fn each_profile_keeps_its_own_language() {
        let mut rt = runtime();
        let steve_id = rt.state.accounts[0].id.clone();
        let alex_id = rt.state.accounts[1].id.clone();
        assert_eq!(rt.state.lang, less_i18n::Lang::En);

        rt.update(|s, tx| s.set_lang(less_i18n::Lang::Vi, tx));
        rt.frame(0.0);
        assert_eq!(rt.state.settings_for(&steve_id).language, "vi");

        rt.update(|s, tx| s.switch_account(1, tx));
        rt.frame(0.0);
        assert_eq!(rt.state.lang, less_i18n::Lang::En);
        assert_eq!(rt.state.settings_for(&alex_id).language, "en");

        rt.update(|s, tx| s.switch_account(0, tx));
        rt.frame(0.0);
        assert_eq!(rt.state.lang, less_i18n::Lang::Vi);
    }

    #[test]
    fn existing_profile_skips_onboarding_and_opens_main_screen() {
        let mut data = less_profile::ProfileData::default();
        let mut profile = less_profile::Profile::offline(1, "Steve");
        let mut settings = less_core::AppSettings::default();
        settings.language = "vi".into();
        settings.java_path = Some("/jdk/steve/bin/java".into());
        settings.width = 1920;
        profile.settings = settings;
        data.upsert(profile).unwrap();
        let mut rt = onboarding_runtime();
        rt.update(|s, _| *s = crate::state::state_from_profile_data(&data));
        rt.frame(0.0);

        assert!(rt.state.onboarded);
        assert_eq!(rt.state.accounts.len(), 1);
        assert_eq!(rt.state.active_account().username, "Steve");
        assert_eq!(rt.state.java_path.text, "/jdk/steve/bin/java");
        assert_eq!(rt.state.res_width.text, "1920");
        assert_eq!(rt.state.lang, less_i18n::Lang::Vi);
        assert_eq!(rt.state.nav, Nav::Home);
        assert!(rt.find("onboarding").is_none());
        assert!(rt.find("view-home").is_some());
    }

    #[test]
    fn onboarding_persists_profile_and_next_launch_skips_it() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "less-launcher-profile-persist-{}-{unique}",
            std::process::id()
        ));
        let store = less_profile::ProfileStore::new(dir.join("profile.json"));

        let mut rt = onboarding_runtime();
        rt.update(|s, _| s.profile_store = Some(store.clone()));
        rt.frame(0.0);
        assert!(!rt.state.onboarded);
        assert!(rt.find("onboarding").is_some());

        submit_onboarding(&mut rt, "Miner_01");
        assert!(rt.state.onboarded);
        let saved = store.load().unwrap();
        assert_eq!(saved.profiles.len(), 1);
        assert_eq!(saved.profiles[0].username, "Miner_01");
        assert_eq!(saved.profiles[0].settings.language, "en");
        assert_eq!(saved.active.as_deref(), Some(saved.profiles[0].id.as_str()));

        let reopened = crate::state::state_from_profile_data(&saved);
        assert!(reopened.onboarded);
        assert_eq!(reopened.active_account().username, "Miner_01");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn java_profile_popup_downloads_when_missing_and_edits_jvm_args_when_installed() {
        let (fake_java_path, fake_java) = temp_fake_java("java");

        let mut rt = runtime();
        rt.update(|s, _| {
            s.nav = Nav::Settings;
            s.java_profiles[0].path = Some(fake_java.clone());
            s.open_java_profile_dialog(0);
        });
        rt.frame(0.0);
        assert!(rt.find("java-profile-dialog").is_some());
        assert!(rt.find("java-profile-name").is_some());
        assert!(rt.find("java-path-display").is_some());
        assert!(rt.find("java-path-browse").is_some());
        assert!(rt.find("java-detect").is_some());
        assert!(rt.find("java-path").is_none());
        assert!(rt.find("jvm-args").is_some());
        assert!(rt.find("jre-download-table").is_none());

        // Title can be renamed and native picker results update the draft path.
        rt.update(|s, _| s.java_name.replace_text("My Java 21"));
        rt.update(|s, tx| s.set_java_path_from_picker(fake_java.clone().into(), tx));
        rt.frame(0.0);
        click(&mut rt, "java-profile-save");
        assert_eq!(rt.state.java_profiles[0].name, "My Java 21");
        assert_eq!(rt.state.java_profiles[0].path.as_deref(), Some(fake_java.as_str()));
        rt.update(|s, _| s.open_java_profile_dialog(0));
        rt.frame(0.0);

        rt.update(|s, _| {
            s.close_java_profile_dialog();
            s.java_profiles[0].path = None;
            s.open_java_profile_dialog(0);
        });
        rt.frame(0.0);
        assert!(rt.find("jre-download-table").is_some());
        assert!(rt.find("jre-row-21").is_some());
        assert!(rt.find("jre-download-21").is_some());
        assert!(rt.find("jvm-args").is_none());

        let _ = std::fs::remove_file(&fake_java_path);
    }

    #[test]
    fn java_profile_list_opens_popup_and_add_button_creates_profile() {
        let mut rt = runtime();
        click(&mut rt, "nav-settings");
        assert!(rt.find("settings-java").is_some());
        assert!(rt.find("java-profile-java-21").is_some());

        click(&mut rt, "java-profile-java-21");
        assert_eq!(rt.state.java_dialog, Some(0));
        assert!(rt.find("java-profile-dialog").is_some());

        click(&mut rt, "java-profile-cancel");
        assert_eq!(rt.state.java_dialog, None);
        assert!(rt.find("java-profile-dialog").is_none());

        click(&mut rt, "java-profile-add");
        assert_eq!(rt.state.java_profiles.len(), 2);
        assert_eq!(rt.state.java_dialog, Some(1));
        assert!(rt.find("java-profile-dialog").is_some());
        assert!(rt.find("jre-download-table").is_some());

        // Save a JVM argument profile and persist it in the player's settings.
        let (fake_java_path, fake_java) = temp_fake_java("save");
        rt.update(|s, _| {
            s.java_profiles[1].path = Some(fake_java.clone());
            s.close_java_profile_dialog();
            s.open_java_profile_dialog(1);
            s.jvm_args.replace_text("-Xmx4G");
        });
        rt.frame(0.0);
        click(&mut rt, "java-profile-save");
        assert_eq!(rt.state.java_dialog, None);
        let saved = rt.state.settings_for(&rt.state.accounts[0].id.clone());
        assert_eq!(saved.java_profiles.len(), 2);
        assert_eq!(saved.java_profiles[1].jvm_args, "-Xmx4G");
        let _ = std::fs::remove_file(&fake_java_path);
    }

    #[test]
    fn java_profiles_can_be_deleted_and_installed_majors_are_not_offered_for_download() {
        let (fake_java_path, fake_java) = temp_fake_java("delete");

        let mut rt = runtime();
        rt.update(|s, _| {
            s.nav = Nav::Settings;
            s.java_profiles[0].path = Some(fake_java.clone());
        });
        rt.frame(0.0);
        rt.update(|s, tx| s.add_java_profile(tx));
        rt.frame(0.0);
        assert_eq!(rt.state.java_profiles.len(), 2);
        assert_eq!(rt.state.java_dialog, Some(1));
        // Java 21 is already installed by the first profile, so it is not offered again.
        assert!(rt.find("jre-row-21").is_none());
        assert!(rt.find("jre-row-17").is_some());
        assert!(rt.find("jre-download-17").is_some());
        assert!(rt.find("java-profile-major-selector").is_some());

        // Pick a specific major version for the new profile before downloading/detecting.
        click(&mut rt, "java-major-17");
        assert_eq!(rt.state.java_profiles[1].major, 17);
        assert_eq!(rt.state.java_profiles[1].name, "Java 17");
        assert_eq!(rt.state.java_profiles[1].path, None);

        click(&mut rt, "java-profile-delete");
        assert_eq!(rt.state.java_profiles.len(), 1);
        assert_eq!(rt.state.java_dialog, None);
        assert_eq!(rt.state.java_profiles[0].id, "java-21");

        // The last Java profile can be deleted too; the list becomes empty.
        rt.update(|s, _| s.open_java_profile_dialog(0));
        rt.frame(0.0);
        click(&mut rt, "java-profile-delete");
        assert!(rt.state.java_profiles.is_empty());
        assert_eq!(rt.state.java_dialog, None);
        assert!(rt.state.java_path.text.is_empty());
        let saved = rt.state.settings_for(&rt.state.accounts[0].id.clone());
        assert!(saved.java_profiles.is_empty());
        assert_eq!(saved.java_path, None);
        rt.frame(0.0);
        assert!(rt.find("settings-java").is_some());

        let _ = std::fs::remove_file(&fake_java_path);
    }

    #[test]
    fn background_java_download_result_is_applied_on_poll() {
        let (fake_java, _) = temp_fake_java("download");

        let mut rt = runtime();
        rt.update(|s, _| s.nav = Nav::Settings);
        rt.frame(0.0);
        rt.update(|s, tx| s.add_java_profile(tx));
        rt.frame(0.0);
        assert_eq!(rt.state.java_dialog, Some(1));
        assert!(rt.find("jre-download-table").is_some());

        let slot = std::sync::Arc::new(std::sync::Mutex::new(Some(
            Ok::<std::path::PathBuf, String>(fake_java.clone()),
        )));
        rt.update(|s, _| {
            s.java_download = Some(crate::state::JavaDownloadJob {
                target: 1,
                major: 17,
                result: slot.clone(),
                cancel: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                install_dir: std::env::temp_dir().join("less-launcher-unused-install"),
            });
        });
        rt.frame(0.0);
        assert!(rt.state.java_download.is_none());
        assert_eq!(rt.state.java_profiles[1].major, 17);
        assert_eq!(
            rt.state.java_profiles[1].path.as_deref(),
            Some(fake_java.to_string_lossy().as_ref())
        );
        assert!(rt.find("jvm-args").is_some());
        assert!(rt.find("jre-download-table").is_none());
        let _ = std::fs::remove_file(&fake_java);
    }

    #[test]
    fn deleting_profile_while_downloading_cancels_and_removes_downloaded_files() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let install_dir = std::env::temp_dir().join(format!(
            "less-launcher-active-download-{}-{unique}",
            std::process::id()
        ));
        let bin = install_dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("java.exe"), b"partial").unwrap();

        let mut rt = runtime();
        rt.update(|s, _| s.nav = Nav::Settings);
        rt.frame(0.0);
        rt.update(|s, tx| s.add_java_profile(tx));
        rt.frame(0.0);
        assert_eq!(rt.state.java_dialog, Some(1));

        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let cancel_for_state = cancel.clone();
        let dir_for_state = install_dir.clone();
        rt.update(|s, _| {
            s.java_download = Some(crate::state::JavaDownloadJob {
                target: 1,
                major: 17,
                result: std::sync::Arc::new(std::sync::Mutex::new(None)),
                cancel: cancel_for_state.clone(),
                install_dir: dir_for_state.clone(),
            });
        });
        rt.frame(0.0);
        assert!(rt.find("jre-download-progress").is_some());

        click(&mut rt, "java-profile-delete");
        assert!(rt.state.java_download.is_none());
        assert!(cancel.load(std::sync::atomic::Ordering::SeqCst));
        assert_eq!(rt.state.java_profiles.len(), 1);
        assert!(!install_dir.exists());
    }

    #[test]
    fn each_profile_keeps_its_own_settings_when_switching_accounts() {
        let mut rt = runtime();
        let steve_id = rt.state.accounts[0].id.clone();
        let alex_id = rt.state.accounts[1].id.clone();

        rt.update(|s, _| {
            s.java_path.replace_text("/jdk/steve/bin/java");
            s.jvm_args.replace_text("-Xmx8G");
            s.res_width.replace_text("1920");
            s.res_height.replace_text("1080");
            s.auto_console = false;
        });
        rt.frame(0.0);
        rt.update(|s, tx| s.switch_account(1, tx));
        rt.frame(0.0);

        // Alex starts with defaults, not Steve's settings.
        assert_eq!(
            rt.state.java_path.text,
            less_core::AppSettings::default().java_path.unwrap_or_default()
        );
        assert_eq!(rt.state.res_width.text, "1280");
        assert!(rt.state.auto_console);

        rt.update(|s, _| {
            s.java_path.replace_text("/jdk/alex/bin/java");
            s.res_width.replace_text("1600");
        });
        rt.frame(0.0);
        assert_eq!(rt.state.settings_for(&steve_id).jvm_args, "-Xmx8G");
        assert_eq!(
            rt.state.settings_for(&steve_id).java_path.as_deref(),
            Some("/jdk/steve/bin/java")
        );

        rt.update(|s, tx| s.switch_account(0, tx));
        rt.frame(0.0);
        assert_eq!(rt.state.java_path.text, "/jdk/steve/bin/java");
        assert_eq!(rt.state.jvm_args.text, "-Xmx8G");
        assert_eq!(rt.state.res_width.text, "1920");
        assert_eq!(rt.state.res_height.text, "1080");
        assert!(!rt.state.auto_console);
        assert_eq!(
            rt.state.settings_for(&alex_id).java_path.as_deref(),
            Some("/jdk/alex/bin/java")
        );
    }

    #[test]
    fn verify_every_launch_setting_toggles_and_persists_per_profile() {
        let mut rt = runtime();
        rt.update(|s, _| s.switch_view(Nav::Settings));
        rt.frame(0.0);
        assert!(!rt.state.verify_every_launch, "default must be off");
        assert!(rt.find("settings-verify-every-launch").is_some());
        assert!(rt.find("verify-every-launch-switch").is_some());

        let steve_id = rt.state.accounts[rt.state.active_account].id.clone();
        rt.update(|s, tx| s.toggle_verify_every_launch(tx));
        rt.frame(0.0);
        assert!(rt.state.verify_every_launch);
        assert!(rt.state.settings_for(&steve_id).verify_every_launch);
        let request = rt
            .state
            .build_launch_request(&rt.state.selected_instance().unwrap().clone());
        assert!(request.verify_every_launch);
        assert!(
            rt.state
                .logs
                .iter()
                .any(|entry| entry.message.contains("Re-verify game files every launch enabled"))
        );

        // Other profiles keep their own default (off).
        rt.update(|s, tx| s.switch_account(1, tx));
        rt.frame(0.0);
        assert!(!rt.state.verify_every_launch);
        rt.update(|s, tx| s.switch_account(0, tx));
        rt.frame(0.0);
        assert!(rt.state.verify_every_launch);

        rt.update(|s, tx| s.toggle_verify_every_launch(tx));
        rt.frame(0.0);
        assert!(!rt.state.verify_every_launch);
        assert!(!rt.state.settings_for(&steve_id).verify_every_launch);
    }

    #[test]
    fn hero_folder_button_opens_the_selected_instance_folder() {
        let root = std::env::temp_dir().join(format!(
            "less-launcher-folder-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut rt = runtime();
        rt.update(|s, _| {
            s.launch_data_root = Some(root.clone());
            s.nav = Nav::Home;
        });
        rt.frame(0.0);
        let instance_id = rt.state.selected_instance().unwrap().id.clone();
        click(&mut rt, "hero-folder");
        let requests = rt.take_path_requests();
        assert_eq!(requests.len(), 1, "folder button should request one path open");
        let expected = root.join("instances").join(&instance_id);
        assert_eq!(requests[0].path, expected);
        assert!(expected.is_dir(), "instance folder should exist before opening");
        assert!(rt
            .state
            .logs
            .iter()
            .any(|entry| entry.message.contains("Opening instance folder")));
        let _ = std::fs::remove_dir_all(&root);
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
