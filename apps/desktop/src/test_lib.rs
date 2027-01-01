use super::*;
use less_core::{Loader, LogLevel, Nav, ThemeId};
use less_launch::{LaunchPhase, LaunchSession};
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

fn runtime_with_width(width: f32) -> rune::Runtime<LessState> {
    let spec = AppSpec {
        init: crate::state::demo_state,
        ..app_spec()
    };
    let mut rt = rune::App::new(spec).headless_runtime((width, 860.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt
}

fn open_edit_runtime() -> rune::Runtime<LessState> {
    let mut rt = runtime();
    rt.update(|s, _| {
        let id = s.selected_instance.clone();
        s.open_dialog(crate::state::Dialog::EditInstance(id));
    });
    rt.frame(0.0);
    rt
}

fn open_create_runtime() -> rune::Runtime<LessState> {
    let mut rt = runtime();
    rt.update(|s, _| s.open_dialog(crate::state::Dialog::CreateInstance));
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

fn logout_to_onboarding(rt: &mut rune::Runtime<LessState>) {
    click(rt, "sidebar-account");
    click(rt, "sidebar-account-logout");
    click(rt, "dialog-logout-confirm-submit");
}

fn persisted_runtime(
    data: &less_profile::ProfileData,
    store: &less_profile::ProfileStore,
    root: &std::path::Path,
) -> rune::Runtime<LessState> {
    let mut rt = onboarding_runtime();
    rt.update(|s, _| {
        *s = crate::state::state_from_profile_data(data);
        s.launch_data_root = Some(root.to_path_buf());
        s.profile_store = Some(store.clone());
        s.onboarded = false;
    });
    rt.frame(0.0);
    rt
}

fn temp_dir(prefix: &str) -> std::path::PathBuf {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("{prefix}-{}-{unique}", std::process::id()))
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

fn general_config_fixture(prefix: &str) -> (std::path::PathBuf, less_config::ConfigStore) {
    let root = temp_dir(prefix);
    let store = less_config::ConfigStore::new(root.join("launcher.json"));
    (root, store)
}

fn attach_general_config(
    rt: &mut rune::Runtime<LessState>,
    root: &std::path::Path,
    store: &less_config::ConfigStore,
) {
    rt.update(|s, _| {
        s.launch_data_root = Some(root.to_path_buf());
        s.config_store = Some(store.clone());
    });
    rt.frame(0.0);
}

fn open_general_section(
    rt: &mut rune::Runtime<LessState>,
    section: crate::state::GeneralSettingsSection,
) {
    rt.update(|s, _| {
        s.nav = Nav::Settings;
        s.general_settings_section = section;
    });
    rt.frame(0.0);
}

fn assert_saved_resolution(
    rt: &rune::Runtime<LessState>,
    store: &less_config::ConfigStore,
    width: u32,
    height: u32,
) {
    assert_eq!(rt.state.app_config.width, width);
    assert_eq!(rt.state.app_config.height, height);
    let saved = store.load().unwrap();
    assert_eq!(saved.width, width);
    assert_eq!(saved.height, height);
}

fn assert_seeded_settings(settings: &less_core::AppSettings) {
    assert_eq!(settings.width, 1600);
    assert_eq!(settings.height, 900);
    assert_eq!(settings.java_path.as_deref(), Some("/custom/java/bin/java"));
    assert_eq!(settings.jvm_args, "-Xmx3G");
    assert_eq!(
        settings.java_profiles[0].path.as_deref(),
        Some("/custom/java/bin/java")
    );
    assert_eq!(settings.java_profiles[0].jvm_args, "-Xmx3G");
}

#[test]
fn sidebar_account_menu_opens_about_dialog_with_version() {
    let mut rt = runtime();
    assert!(rt.find("sidebar-account-menu").is_none());
    click(&mut rt, "sidebar-account");
    assert!(rt.find("sidebar-account-menu").is_some());
    assert!(rt.find("sidebar-account-about").is_some());
    assert!(rt.find("sidebar-account-menu-divider").is_some());
    assert!(rt.find("sidebar-account-logout").is_some());

    click(&mut rt, "sidebar-account-about");
    assert!(rt.find("sidebar-account-menu").is_none());
    assert!(rt.find("dialog-about").is_some());
    assert!(rt.find("about-version").is_some());
    assert!(rt.find("about-build-env").is_some());
    assert_eq!(rt.state.dialog, crate::state::Dialog::About);

    click(&mut rt, "dialog-about-close");
    assert!(rt.find("dialog-about").is_none());
    assert_eq!(rt.state.dialog, crate::state::Dialog::None);
}

#[test]
fn logout_keeps_profiles_and_opens_onboarding_profile_picker() {
    let mut rt = runtime();
    assert_eq!(rt.state.accounts.len(), 2);
    let logged_out = rt.state.active_account().username.clone();
    click(&mut rt, "sidebar-account");
    click(&mut rt, "sidebar-account-logout");
    assert!(rt.find("dialog-logout-confirm").is_some());
    assert!(rt.find("logout-confirm-body").is_some());
    assert_eq!(rt.state.accounts.len(), 2);
    click(&mut rt, "dialog-cancel");
    assert!(rt.find("dialog-logout-confirm").is_none());
    assert_eq!(rt.state.accounts.len(), 2);

    logout_to_onboarding(&mut rt);
    assert!(rt.find("sidebar-account-menu").is_none());
    assert_eq!(rt.state.accounts.len(), 2, "logout must keep the profile");
    assert_eq!(rt.state.accounts[0].username, logged_out);
    assert!(!rt.state.onboarded);
    assert!(rt.find("onboarding").is_some());
    assert!(rt.find("sidebar").is_none());
    assert!(rt.find("onboarding-profile-acc-1").is_some());
    assert!(rt.find("onboarding-profile-acc-2").is_some());
    assert!(rt.find("onboarding-profile-more-acc-1").is_some());
    assert!(
        rt.state
            .logs
            .iter()
            .any(|entry| entry.message.contains(&format!("Logged out {logged_out}")))
    );

    // Clicking a profile row enters that profile and opens the launcher UI.
    click(&mut rt, "onboarding-profile-acc-2");
    assert!(rt.state.onboarded);
    assert_eq!(rt.state.active_account().username, "Alex_Builder");
    assert!(rt.find("onboarding").is_none());
    assert!(rt.find("view-home").is_some());
    assert_eq!(rt.state.instances.len(), 2);
}

#[test]
fn logout_last_profile_keeps_it_in_store_and_onboarding_lists_it() {
    let dir = temp_dir("less-launcher-logout");
    let store = less_profile::ProfileStore::new(dir.join("profile.json"));
    let mut rt = onboarding_runtime();
    rt.update(|s, _| s.profile_store = Some(store.clone()));
    submit_onboarding(&mut rt, "Miner_01");
    assert!(rt.state.onboarded);
    assert_eq!(rt.state.accounts.len(), 1);
    let profile_id = rt.state.accounts[0].id.clone();

    click(&mut rt, "sidebar-account");
    click(&mut rt, "sidebar-account-logout");
    assert!(rt.find("dialog-logout-confirm").is_some());
    click(&mut rt, "dialog-logout-confirm-submit");
    assert!(!rt.state.onboarded);
    assert_eq!(rt.state.accounts.len(), 1);
    assert_eq!(rt.state.accounts[0].username, "Miner_01");
    assert!(rt.find("onboarding").is_some());
    assert!(rt.find(&format!("onboarding-profile-{profile_id}")).is_some());
    let saved = store.load().unwrap();
    assert_eq!(saved.profiles.len(), 1);
    assert_eq!(saved.profiles[0].username, "Miner_01");
    assert_eq!(saved.active.as_deref(), Some(profile_id.as_str()));

    click(&mut rt, &format!("onboarding-profile-{profile_id}"));
    assert!(rt.state.onboarded);
    assert!(rt.find("view-home").is_some());
    assert!(rt.find("hero-empty").is_some());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn build_version_is_rendered_in_onboarding() {
    let rt = runtime();
    assert!(rt.find("app-version").is_none());
    let onboarding = onboarding_runtime();
    assert!(onboarding.find("onboarding-version").is_some());
    assert!(less_version::display().starts_with('v'));
    assert_eq!(less_version::display(), less_version::DISPLAY_VERSION);
    assert_eq!(less_version::version(), less_version::APP_VERSION);
    assert_eq!(less_version::build_env(), less_version::BUILD_ENV);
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
fn onboarding_window_has_drag_region_and_caption_controls() {
    let mut rt = onboarding_runtime();
    let band = rt.presented("onboarding-titlebar").unwrap().0;
    assert_eq!(band[0], 0.0);
    assert_eq!(band[1], 0.0);
    assert_eq!(band[2], 1360.0);
    assert_eq!(band[3], TITLEBAR_HEIGHT);

    let (x, y) = rt.find("onboarding-titlebar").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_move(x + 24.0, y + 12.0);
    rt.pointer_up(x + 24.0, y + 12.0);
    rt.frame(0.0);
    assert_eq!(
        rt.take_titlebar_action(),
        Some(rune::TitlebarAction::Drag),
        "pressing and moving the onboarding band must move the window"
    );

    if cfg!(target_os = "macos") {
        assert!(rt.find("win-min").is_none());
        assert!(rt.find("win-max").is_none());
        assert!(rt.find("win-close").is_none());
        return;
    }
    assert!(rt.find("win-min").is_some());
    assert!(rt.find("win-max").is_some());
    assert!(rt.find("win-close").is_some());
    click(&mut rt, "win-min");
    assert!(
        rt.host.minimize.field(),
        "onboarding minimize button requests a window minimize"
    );
    click(&mut rt, "win-close");
    assert_eq!(rt.take_shell_request(), Some(rune::Shell::Close));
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
fn onboarding_rejects_duplicate_offline_usernames() {
    let mut rt = onboarding_runtime();
    submit_onboarding(&mut rt, "Miner_01");
    assert!(rt.state.onboarded);
    logout_to_onboarding(&mut rt);
    assert!(!rt.state.onboarded);
    assert_eq!(rt.state.accounts.len(), 1);

    submit_onboarding(&mut rt, "  miner_01  ");
    assert!(!rt.state.onboarded);
    assert_eq!(rt.state.accounts.len(), 1);
    assert_eq!(
        rt.state.onboarding_error.as_deref(),
        Some(less_i18n::tr(
            rt.state.lang,
            less_i18n::Key::OnboardingUsernameTaken
        ))
    );
    assert!(rt.find("onboarding-error").is_some());
    assert!(rt.find("onboarding").is_some());

    submit_onboarding(&mut rt, "Miner_02");
    assert!(rt.state.onboarded);
    assert_eq!(rt.state.accounts.len(), 2);
    assert!(rt.state.onboarding_error.is_none());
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
    assert!(
        rt.state
            .logs
            .iter()
            .any(|l| l.message.contains("Created profile Miner_01"))
    );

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
    assert!(
        rt.state.toasts.is_empty(),
        "selecting an instance must not show a toast"
    );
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
    assert!(
        rt.state
            .logs
            .iter()
            .any(|l| l.message.contains("launched successfully"))
    );

    click(&mut rt, "play-btn");
    assert_eq!(rt.state.launch.phase(), LaunchPhase::Idle);
    assert_eq!(rt.state.launch.progress(), 0);
}

#[test]
fn running_a_launch_accumulates_playtime_and_persists_last_played() {
    let dir = temp_dir("less-launcher-playtime");
    let store = less_profile::ProfileStore::new(dir.join("profile.json"));
    let mut rt = runtime();
    rt.update(|s, _| {
        s.profile_store = Some(store.clone());
        let inst = s.selected_instance_mut().unwrap();
        inst.playtime_hours = 0.0;
        inst.last_played.clear();
    });
    rt.frame(0.0);
    assert_eq!(
        less_i18n::last_played_label(rt.state.lang, &rt.state.selected_instance().unwrap().last_played),
        "Never played"
    );

    click(&mut rt, "play-btn");
    for _ in 0..30 {
        rt.frame(0.1);
    }
    assert_eq!(rt.state.launch.phase(), LaunchPhase::Running);
    let id = rt.state.selected_instance.clone();
    let started_at = rt
        .state
        .instances
        .iter()
        .find(|inst| inst.id == id)
        .unwrap()
        .last_played
        .clone();
    assert!(less_date::parse_unix(&started_at).is_some());
    assert_eq!(
        less_i18n::last_played_label(rt.state.lang, &started_at),
        "just now"
    );

    // One simulated hour of running adds one hour to the selected instance.
    rt.update(|s, _| {
        s.clock += 3600.0;
        s.tick_playtime(s.clock);
    });
    rt.frame(0.0);
    let inst = rt.state.instances.iter().find(|inst| inst.id == id).unwrap();
    assert!((inst.playtime_hours - 1.0).abs() < 0.01, "played {}", inst.playtime_hours);

    click(&mut rt, "play-btn");
    assert_eq!(rt.state.launch.phase(), LaunchPhase::Idle);
    let saved = store.load().unwrap();
    let saved_inst = saved
        .find("acc-1")
        .unwrap()
        .instances
        .iter()
        .find(|inst| inst.id == id)
        .unwrap();
    assert!((saved_inst.playtime_hours - 1.0).abs() < 0.01);
    assert_eq!(saved_inst.last_played, started_at);
    let _ = std::fs::remove_dir_all(&dir);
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
    assert!(
        rt.find("wizard-arg-minecraft_version-option-1.21.4")
            .is_none()
    );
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
    assert!(
        rt.find("wizard-arg-minecraft_version-option-1.21.4")
            .is_some()
    );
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
    assert!(
        rt.find("wizard-arg-minecraft_version-option-1.22.0")
            .is_some()
    );
    assert!(
        rt.find("wizard-arg-minecraft_version-option-1.21.4")
            .is_some()
    );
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
            result: std::sync::Arc::new(std::sync::Mutex::new(Some(Err("offline".to_string())))),
        });
    });
    rt.frame(0.0);
    assert!(rt.state.wizard_manifest_job.is_none());
    assert_eq!(rt.state.wizard_manifest_error.as_deref(), Some("offline"));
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
    assert!(
        second
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == ' ')
    );
}

#[test]
fn create_instance_wizard_groups_providers_and_disables_coming_soon() {
    let mut rt = open_create_runtime();
    assert!(rt.find("wizard-provider-rail").is_some());
    assert!(rt.find("wizard-provider-vanilla").is_some());
    for id in ["fabric", "neoforge", "optifine"] {
        assert!(rt.find(&format!("wizard-provider-{id}")).is_some());
    }
    rt.update(|s, _| s.set_wizard_value("name", "Keep Me"));
    rt.frame(0.0);
    click(&mut rt, "wizard-provider-fabric");
    assert_eq!(rt.state.wizard_provider, "fabric");
    assert!(rt.find("wizard-arg-fabric_loader_version").is_some());
    let fabric_name = rt.state.wizard_value("name").unwrap().to_string();
    assert_eq!(fabric_name.split(' ').count(), 2);
    click(&mut rt, "wizard-provider-vanilla");
    assert_eq!(rt.state.wizard_provider, "vanilla");
    assert_eq!(rt.state.wizard_value("name").map(str::to_string).map(|n| n.split(' ').count()), Some(2));
}

#[test]
fn create_instance_wizard_preview_tracks_draft() {
    let mut rt = open_create_runtime();
    assert!(rt.find("wizard-preview-card").is_some());
    rt.update(|s, _| {
        s.set_wizard_value("name", "Preview World");
        s.set_wizard_value("minecraft_version", "1.20.1");
    });
    rt.frame(0.0);
    let preview = rt.state.wizard_preview();
    assert_eq!(preview.provider_id, "vanilla");
    assert_eq!(preview.loader, Loader::Vanilla);
    assert_eq!(preview.name, "Preview World");
    assert_eq!(preview.version, "1.20.1");
    assert_eq!(preview.ram_gb, less_core::DEFAULT_RAM_GB);
}

#[test]
fn create_instance_wizard_manifest_status_tracks_loading_and_offline() {
    let mut rt = open_create_runtime();
    rt.update(|s, _| {
        s.wizard_manifest_job = Some(crate::state::ManifestJob {
            result: std::sync::Arc::new(std::sync::Mutex::new(None)),
        });
    });
    rt.frame(0.0);
    assert_eq!(
        rt.state.manifest_status(),
        crate::state::WizardManifestStatus::Loading
    );
    assert!(rt.find("wizard-manifest-status").is_some());
    rt.update(|s, _| {
        s.wizard_manifest_job = None;
        s.wizard_versions = None;
        s.wizard_manifest_error = Some("offline".to_string());
    });
    rt.frame(0.0);
    assert_eq!(
        rt.state.manifest_status(),
        crate::state::WizardManifestStatus::Offline {
            count: less_instance::MINECRAFT_VERSIONS.len()
        }
    );
    assert!(rt.find("wizard-manifest-status").is_some());
    assert!(rt.find("wizard-arg-minecraft_version-trigger").is_some());
}

#[test]
fn create_instance_wizard_responsive_layout_switches_modes() {
    let mut rt = open_create_runtime();
    assert!(rt.find("wizard-provider-rail").is_some());
    assert!(rt.find("wizard-provider-strip").is_none());

    rt.set_viewport((1040.0, 700.0), 1.0);
    rt.frame(0.0);
    assert!(rt.find("wizard-provider-rail").is_some());
    assert!(rt.find("wizard-rail-scroll").is_some());
    assert!(rt.find("wizard-main-scroll").is_some());
    assert!(rt.find("wizard-provider-strip").is_none());
    assert!(rt.find("dialog-create").is_some());

    rt.set_viewport((860.0, 700.0), 1.0);
    rt.frame(0.0);
    assert!(rt.find("wizard-provider-strip").is_some());
    assert!(rt.find("wizard-provider-rail").is_none());
    assert!(rt.find("wizard-arg-minecraft_version-trigger").is_some());
    assert!(rt.find("dialog-create").is_some());
}

#[test]
fn create_instance_wizard_shows_inline_error_and_clears_on_edit() {
    let mut rt = open_create_runtime();
    rt.update(|s, _| s.set_wizard_value("name", ""));
    rt.frame(0.0);
    let before = rt.state.instances.len();
    click(&mut rt, "dialog-create");
    assert!(rt.find("wizard-error-name").is_some());
    assert_eq!(rt.state.dialog, crate::state::Dialog::CreateInstance);
    assert_eq!(rt.state.instances.len(), before);
    rt.update(|s, _| s.set_wizard_value("name", "Fixed Name"));
    rt.frame(0.0);
    assert!(rt.find("wizard-error-name").is_none());
    click(&mut rt, "dialog-create");
    assert_eq!(rt.state.dialog, crate::state::Dialog::None);
    assert_eq!(rt.state.selected_instance().unwrap().name, "Fixed Name");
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
    rt.update(|s, _| {
        s.set_wizard_value("name", "Future Fabric");
        s.set_wizard_value("minecraft_version", "9.9.9");
    });
    click(&mut rt, "dialog-create");
    assert!(matches!(
        rt.state.dialog_error.as_deref(),
        Some(message) if !message.is_empty()
    ));
    assert_eq!(rt.state.instances.len(), 4);
}

#[test]
fn create_instance_wizard_creates_fabric_instance_with_loader_version() {
    let mut rt = open_create_runtime();
    click(&mut rt, "wizard-provider-fabric");
    rt.update(|s, _| {
        s.set_wizard_value("name", "Fabric Test");
        s.set_wizard_value("minecraft_version", "1.20.1");
        s.set_wizard_value("fabric_loader_version", "0.16.9");
    });
    rt.frame(0.0);
    click(&mut rt, "dialog-create");
    let instance = rt.state.selected_instance().unwrap();
    assert_eq!(instance.name, "Fabric Test");
    assert_eq!(instance.version, "1.20.1");
    assert_eq!(instance.loader, Loader::Fabric);
    assert_eq!(instance.provider, "fabric");
    assert_eq!(instance.loader_version.as_deref(), Some("0.16.9"));
    assert_eq!(rt.state.dialog, crate::state::Dialog::None);
    assert!(rt
        .state
        .logs
        .iter()
        .any(|log| log.message.contains("Minecraft 1.20.1, Fabric, provider fabric")));
}

#[test]
fn create_instance_wizard_creates_forge_and_neoforge_instances() {
    let mut rt = open_create_runtime();
    click(&mut rt, "wizard-provider-forge");
    rt.update(|s, _| {
        s.set_wizard_value("name", "Forge Test");
        s.set_wizard_value("minecraft_version", "1.20.1");
        s.set_wizard_value("forge_loader_version", "47.4.32");
    });
    rt.frame(0.0);
    assert!(rt.find("wizard-arg-forge_loader_version").is_some());
    click(&mut rt, "dialog-create");
    let forge = rt.state.selected_instance().unwrap();
    assert_eq!(forge.name, "Forge Test");
    assert_eq!(forge.loader, Loader::Forge);
    assert_eq!(forge.provider, "forge");
    assert_eq!(forge.loader_version.as_deref(), Some("47.4.32"));

    rt.update(|s, _| s.open_dialog(crate::state::Dialog::CreateInstance));
    rt.frame(0.0);
    click(&mut rt, "wizard-provider-neoforge");
    rt.update(|s, _| {
        s.set_wizard_value("name", "Neo Test");
        s.set_wizard_value("minecraft_version", "1.21.1");
        s.set_wizard_value("neoforge_loader_version", "21.1.269");
    });
    rt.frame(0.0);
    assert!(rt.find("wizard-arg-neoforge_loader_version").is_some());
    click(&mut rt, "dialog-create");
    let neoforge = rt.state.selected_instance().unwrap();
    assert_eq!(neoforge.name, "Neo Test");
    assert_eq!(neoforge.loader, Loader::NeoForge);
    assert_eq!(neoforge.provider, "neoforge");
    assert_eq!(neoforge.loader_version.as_deref(), Some("21.1.269"));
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
    assert!(
        rt.host.minimize.field(),
        "minimize button requests a window minimize"
    );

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
    let compact_width = if cfg!(target_os = "macos") {
        76.0
    } else {
        64.0
    };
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
    assert!(rt.find("sidebar-account-menu").is_some());
    assert_eq!(rt.state.nav, Nav::Instances);
    assert!(rt.state.sidebar_account_menu_open);
    click(&mut rt, "sidebar-account-menu-scrim");
    assert!(rt.find("sidebar-account-menu").is_none());

    click(&mut rt, "sidebar-toggle");
    assert!(!rt.state.sidebar_compact);
    assert_eq!(rt.presented("sidebar").unwrap().0[2], 226.0);
}

#[test]
fn compact_sidebar_controls_align_with_nav_items() {
    let mut rt = runtime();
    click(&mut rt, "sidebar-toggle");
    assert!(rt.state.sidebar_compact);

    let center_x = |rt: &rune::Runtime<LessState>, key: &str| {
        let bounds = rt.presented(key).unwrap().0;
        bounds[0] + bounds[2] / 2.0
    };
    let sidebar = rt.presented("sidebar").unwrap().0;
    let sidebar_center = sidebar[0] + sidebar[2] / 2.0;
    let toggle = center_x(&rt, "sidebar-toggle");
    assert_eq!(toggle, sidebar_center);
    assert_eq!(toggle, center_x(&rt, "nav-instances"));
    assert_eq!(toggle, center_x(&rt, "nav-home"));
    assert_eq!(toggle, center_x(&rt, "sidebar-account"));
}

#[test]
fn sidebar_compact_state_persists_in_launcher_config() {
    let root = temp_dir("less-config-sidebar");
    let store = less_config::ConfigStore::new(root.join("launcher.json"));
    let mut rt = runtime();
    rt.update(|s, _| s.config_store = Some(store.clone()));
    click(&mut rt, "sidebar-toggle");
    assert!(rt.state.sidebar_compact);
    assert!(store.load().unwrap().sidebar_compact);

    let mut reopened = crate::state::demo_state();
    reopened.apply_app_config(store.clone(), store.load().unwrap());
    assert!(reopened.sidebar_compact);

    click(&mut rt, "sidebar-toggle");
    assert!(!rt.state.sidebar_compact);
    assert!(!store.load().unwrap().sidebar_compact);
    let _ = std::fs::remove_dir_all(&root);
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
    assert!(
        !rt.state
            .instances
            .iter()
            .any(|i| i.name == "Steve New World")
    );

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
    assert!(
        rt.state
            .instances
            .iter()
            .any(|i| i.name == "Steve New World")
    );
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
    assert_eq!(
        reopened_rt.state.selected_instance().unwrap().version,
        "1.20.6"
    );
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

    rt.update(|s, _| s.open_instance_settings());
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
fn discover_adapts_to_instance_content_and_shows_compatibility() {
    let mut rt = runtime();
    rt.update(|s, _| s.nav = Nav::Discover);
    rt.frame(0.0);
    assert_eq!(
        rt.state.discovery_type,
        less_discovery::ResourceType::Resourcepack
    );
    assert!(rt.find("resource-fresh-animations").is_some());

    click(&mut rt, "discover-type-mod");
    assert_eq!(rt.state.discovery_type, less_discovery::ResourceType::Mod);
    assert!(rt.find("resource-sodium").is_some());
    assert!(rt.find("resource-fabric-api").is_some());
    assert!(rt.find("compat-fabric-api").is_some());
    assert!(rt.find("loader-fabric-fabric-api").is_some());
    assert!(
        !rt.state
            .discovery_results
            .iter()
            .find(|project| project.id == "fabric-api")
            .unwrap()
            .is_compatible(Loader::Vanilla)
    );
    assert!(rt.find("install-fabric-api").is_none());

    rt.update(|s, _| s.selected_instance = "atm10".into());
    rt.frame(0.0);
    assert_eq!(rt.state.discovery_type, less_discovery::ResourceType::Mod);
    let sodium = rt
        .state
        .discovery_results
        .iter()
        .find(|project| project.id == "sodium")
        .unwrap();
    assert!(sodium.is_compatible(Loader::NeoForge));
    let fabric_api = rt
        .state
        .discovery_results
        .iter()
        .find(|project| project.id == "fabric-api")
        .unwrap();
    assert!(!fabric_api.is_compatible(Loader::NeoForge));
    assert!(rt.find("install-sodium").is_some());
    assert!(rt.find("install-fabric-api").is_none());
}

#[test]
fn discover_filters_sorts_searches_paginates_and_switches_provider() {
    let mut rt = runtime();
    rt.update(|s, _| {
        s.nav = Nav::Discover;
        s.selected_instance = "fabric-cobblemon".into();
    });
    rt.frame(0.0);
    assert_eq!(rt.state.discovery_type, less_discovery::ResourceType::Mod);
    assert_eq!(rt.state.discovery_total_hits, 16);
    assert_eq!(rt.state.discovery_results.len(), 12);
    assert!(rt.find("discover-next").is_some());
    rt.update(|_, tx| tx.scroll_to_y("content-scroll", 400.0));
    rt.frame(0.0);
    let (_, scrolled) = rt
        .scroll_offset_f64("content-scroll")
        .expect("content viewport offset");
    assert!(scrolled > 0.0, "discover results should scroll: {scrolled}");
    rt.update(|s, tx| s.set_discovery_page(2, tx));
    rt.frame(0.0);
    let (_, top) = rt
        .scroll_offset_f64("content-scroll")
        .expect("content viewport offset");
    assert_eq!(top, 0.0, "new page should start at the top");
    assert_eq!(rt.state.discovery_page, 2);
    assert_eq!(rt.state.discovery_results.len(), 4);

    click(&mut rt, "discover-type-shader");
    assert_eq!(
        rt.state.discovery_type,
        less_discovery::ResourceType::Shader
    );
    assert_eq!(rt.state.discovery_page, 1);
    assert_eq!(rt.state.discovery_total_hits, 6);
    assert!(rt.find("resource-complementary").is_some());

    click(&mut rt, "discover-sort-trigger");
    assert!(rt.state.discovery_sort_open);
    click(&mut rt, "discover-sort-option-downloads");
    assert_eq!(rt.state.discovery_sort, less_discovery::ResourceSort::Downloads);
    assert_eq!(rt.state.discovery_results[0].id, "complementary");

    rt.update(|s, _| s.discovery_query.replace_text("photon"));
    rt.frame(0.0);
    assert_eq!(rt.state.discovery_total_hits, 1);
    assert_eq!(rt.state.discovery_results[0].id, "photon");
    assert!(rt.find("resource-photon").is_some());

    click(&mut rt, "discover-provider-trigger");
    assert!(rt.state.discovery_provider_open);
    click(&mut rt, "discover-provider-option-curseforge");
    assert_eq!(
        rt.state.discovery_provider,
        less_discovery::ResourceProvider::CurseForge
    );
    assert!(rt.state.discovery_results.is_empty());
    assert!(rt.find("empty-state").is_some());

    click(&mut rt, "discover-provider-trigger");
    click(&mut rt, "discover-provider-option-modrinth");
    assert_eq!(
        rt.state.discovery_provider,
        less_discovery::ResourceProvider::Modrinth
    );
    assert_eq!(rt.state.discovery_total_hits, 1);
    assert!(rt.find("resource-photon").is_some());
}

#[test]
fn discover_grid_columns_list_view_and_skeleton_states() {
    let mut rt = runtime();
    rt.update(|s, _| {
        s.nav = Nav::Discover;
        s.selected_instance = "fabric-cobblemon".into();
        s.discovery_view = crate::state::DiscoveryViewMode::Grid;
    });
    rt.frame(0.0);
    let sodium = rt.find("resource-sodium").unwrap();
    let create = rt.find("resource-create").unwrap();
    let lithium = rt.find("resource-lithium").unwrap();
    let jei = rt.find("resource-jei").unwrap();
    let fabric_api = rt.find("resource-fabric-api").unwrap();
    assert!((sodium.1 - create.1).abs() < 1.0);
    assert!((sodium.1 - lithium.1).abs() < 1.0);
    assert!((sodium.1 - jei.1).abs() < 1.0);
    assert!(fabric_api.1 > sodium.1 + 50.0);
    assert!(rt.find("discover-skeleton-shimmer-band").is_none());

    click(&mut rt, "discover-view-list");
    assert_eq!(
        rt.state.discovery_view,
        crate::state::DiscoveryViewMode::List
    );
    assert!(rt.find("discover-list").is_some());
    assert!(rt.find("resource-sodium").is_some());

    rt.update(|s, _| {
        s.discovery_loaded = false;
        s.discovery_results.clear();
        s.discovery_job = Some(crate::state::DiscoverySearchJob {
            result: std::sync::Arc::new(std::sync::Mutex::new(None)),
        });
    });
    rt.frame(0.0);
    assert!(rt.find("discover-skeleton").is_some());
    assert!(rt.find("discover-skeleton-row-0").is_some());
    assert!(rt.find("discover-skeleton-shimmer-band").is_some());
    rt.update(|s, _| s.discovery_view = crate::state::DiscoveryViewMode::Grid);
    rt.frame(0.0);
    assert!(rt.find("discover-skeleton-card-0").is_some());
    assert!(rt.find("discover-skeleton-shimmer-band").is_some());

    let mut narrow = runtime_with_width(1100.0);
    narrow.update(|s, _| {
        s.nav = Nav::Discover;
        s.selected_instance = "fabric-cobblemon".into();
        s.discovery_view = crate::state::DiscoveryViewMode::Grid;
    });
    narrow.frame(0.0);
    let first = narrow.find("resource-sodium").unwrap();
    let second = narrow.find("resource-create").unwrap();
    let third = narrow.find("resource-lithium").unwrap();
    let fourth = narrow.find("resource-jei").unwrap();
    assert!((first.1 - second.1).abs() < 1.0);
    assert!((first.1 - third.1).abs() < 1.0);
    assert!(fourth.1 > first.1 + 50.0);
}

#[test]
fn discover_install_marks_resource_installed_per_instance() {
    let mut rt = runtime();
    rt.update(|s, _| {
        s.nav = Nav::Discover;
        s.selected_instance = "fabric-cobblemon".into();
    });
    rt.frame(0.0);
    click(&mut rt, "install-sodium");
    assert!(rt.state.discovery_is_installed("sodium"));
    assert!(rt.find("resource-sodium").is_some());
    assert!(
        rt.state
            .logs
            .iter()
            .any(|entry| entry.message.contains("Installed Sodium"))
    );
    rt.update(|s, _| s.selected_instance = "atm10".into());
    rt.frame(0.0);
    assert!(!rt.state.discovery_is_installed("sodium"));
}

#[test]
fn discover_real_search_uses_modrinth_and_marks_unsupported_cards() {
    let mut query = less_discovery::ResourceQuery::new(less_discovery::ResourceType::Mod);
    query.loader = Some(Loader::Fabric);
    query.game_version = Some("1.20.1".into());
    query.page = 1;
    query.page_size = less_discovery::DEFAULT_PAGE_SIZE;
    let path = less_discovery::modrinth_search_url("", &query);
    let server = less_update::test_support::MockServer::start(move |base| {
        let body = serde_json::json!({
            "hits": [
                {
                    "project_id": "AANobbMI",
                    "slug": "sodium",
                    "title": "Sodium",
                    "author": "jellysquid3",
                    "description": "Fast renderer",
                    "categories": ["fabric", "neoforge"],
                    "versions": ["1.20.1"],
                    "downloads": 1234,
                    "follows": 56,
                    "icon_url": format!("{base}/icon.svg"),
                    "featured_gallery": format!("{base}/cover.svg"),
                    "date_created": "2021-01-03T00:53:34Z",
                    "date_modified": "2026-12-08T17:00:43Z"
                },
                {
                    "project_id": "forgeonly",
                    "slug": "forge-only",
                    "title": "Forge Only",
                    "author": "someone",
                    "description": "Forge only mod",
                    "categories": ["forge"],
                    "versions": ["1.20.1"],
                    "downloads": 100,
                    "follows": 1,
                    "date_created": "2024-01-03T00:53:34Z",
                    "date_modified": "2026-01-08T17:00:43Z"
                }
            ],
            "offset": 0,
            "limit": 9,
            "total_hits": 2
        })
        .to_string();
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64"><rect width="64" height="64" fill="#f80"/></svg>"##;
        let mut routes = std::collections::HashMap::new();
        routes.insert(
            path.clone(),
            less_update::test_support::MockRoute::ok(body.into_bytes()),
        );
        routes.insert(
            "/icon.svg".into(),
            less_update::test_support::MockRoute::ok(svg.to_vec()),
        );
        routes.insert(
            "/cover.svg".into(),
            less_update::test_support::MockRoute::ok(svg.to_vec()),
        );
        routes
    });
    let mut rt = runtime();
    let base = server.base_url().to_string();
    rt.update(|s, _| {
        s.real_discovery = true;
        s.discovery_api_base = Some(base.clone());
        s.selected_instance = "fabric-cobblemon".into();
        s.nav = Nav::Discover;
    });
    rt.frame(0.0);
    wait_for(&mut rt, |s| {
        s.discovery_loaded && s.discovery_job.is_none() && !s.discovery_results.is_empty()
    });
    for _ in 0..400 {
        let requested = server.requests();
        if requested.iter().any(|request| request.contains("/icon.svg"))
            && requested.iter().any(|request| request.contains("/cover.svg"))
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let requests = server.requests();
    assert!(requests.iter().any(|request| request.contains("/icon.svg")));
    assert!(requests.iter().any(|request| request.contains("/cover.svg")));
    rt.frame(0.0);
    assert!(rt.find("discover-cover-loading-AANobbMI").is_some());
    assert_eq!(rt.state.discovery_total_hits, 2);
    assert_eq!(rt.state.discovery_results[0].title, "Sodium");
    assert!(
        rt.state.discovery_results[0]
            .cover_url
            .as_deref()
            .is_some_and(|url| url.ends_with("/cover.svg"))
    );
    assert!(rt.find("resource-AANobbMI").is_some());
    assert!(rt.find("install-AANobbMI").is_some());
    assert!(rt.find("resource-forgeonly").is_some());
    assert!(rt.find("install-forgeonly").is_none());
    let requests = server.requests();
    assert!(requests.iter().any(|request| request.contains("/search?")));
}

#[test]
fn discover_real_install_downloads_file_into_instance_mods_folder() {
    let root = temp_dir("less-launcher-discovery-install");
    let payload = b"sodium jar bytes";
    let digest = less_hasher::sha1_bytes(payload);
    let server = less_update::test_support::MockServer::start(move |base| {
        let versions = serde_json::json!([{
            "id": "v1",
            "name": "Sodium 1",
            "version_number": "1.0.0",
            "game_versions": ["1.20.1"],
            "loaders": ["fabric"],
            "date_published": "2026-01-01T00:00:00Z",
            "files": [{
                "filename": "sodium.jar",
                "url": format!("{base}/files/sodium.jar"),
                "primary": true,
                "size": payload.len(),
                "hashes": {"sha1": digest}
            }]
        }])
        .to_string();
        let mut routes = std::collections::HashMap::new();
        routes.insert(
            "/project/sodium/version?loaders=%5B%22fabric%22%5D&game_versions=%5B%221.20.1%22%5D".into(),
            less_update::test_support::MockRoute::ok(versions.into_bytes()),
        );
        routes.insert(
            "/files/sodium.jar".into(),
            less_update::test_support::MockRoute::ok(payload.to_vec()),
        );
        routes
    });
    let mut rt = runtime();
    let base = server.base_url().to_string();
    rt.update(|s, _| {
        s.selected_instance = "fabric-cobblemon".into();
        s.nav = Nav::Discover;
    });
    rt.frame(0.0);
    rt.update(|s, _| {
        s.real_discovery = true;
        s.discovery_api_base = Some(base);
        s.launch_data_root = Some(root.clone());
    });
    click(&mut rt, "install-sodium");
    assert!(rt.find("resource-sodium").is_some());
    wait_for(&mut rt, |s| {
        s.discovery_is_installed("sodium") && s.discovery_install_jobs.is_empty()
    });
    let target = root
        .join("instances")
        .join("fabric-cobblemon")
        .join("mods")
        .join("sodium.jar");
    assert_eq!(std::fs::read(&target).unwrap(), payload);
    assert!(
        rt.state
            .logs
            .iter()
            .any(|entry| entry.message.contains("Installed Sodium"))
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn settings_ram_slider_edits_selected_instance() {
    let mut rt = runtime();
    rt.update(|s, _| s.open_instance_settings());
    rt.frame(0.0);
    let (x, y) = rt.find("ram-slider").unwrap();
    rt.pointer_down(x + 180.0, y);
    rt.pointer_up(x + 180.0, y);
    rt.frame(0.0);
    assert!(rt.state.selected_instance().unwrap().ram_gb > 6);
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
    let seeded_last_played = rt.state.selected_instance().unwrap().last_played.clone();
    assert!(less_date::parse_unix(&seeded_last_played).is_some());
    assert_eq!(
        less_i18n::last_played_label(less_i18n::Lang::En, &seeded_last_played),
        "just now"
    );

    rt.update(|s, tx| s.set_lang(less_i18n::Lang::Vi, tx));
    rt.frame(0.0);
    assert_eq!(rt.state.lang, less_i18n::Lang::Vi);
    assert_eq!(
        rt.state.selected_instance().unwrap().last_played,
        seeded_last_played,
        "switching language must not overwrite the last-played timestamp"
    );
    assert_eq!(
        less_i18n::last_played_label(less_i18n::Lang::Vi, &seeded_last_played),
        "vừa xong"
    );

    rt.update(|s, _| s.nav = Nav::Discover);
    rt.frame(0.0);
    assert_eq!(
        less_i18n::tr(less_i18n::Lang::Vi, less_i18n::Key::DiscoverTitle),
        "Khám phá"
    );
    assert_eq!(
        less_i18n::tr(less_i18n::Lang::Vi, less_i18n::Key::DiscoverTypeMod),
        "Mod"
    );
    assert!(rt.find("discover-type-mod").is_some());

    // Switching back restores the English labels.
    rt.update(|s, tx| s.set_lang(less_i18n::Lang::En, tx));
    rt.frame(0.0);
    assert_eq!(
        less_i18n::tr(less_i18n::Lang::En, less_i18n::Key::DiscoverTitle),
        "Discover"
    );
    assert!(rt.find("discover-type-mod").is_some());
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
fn language_is_global_across_profiles() {
    let mut rt = runtime();
    assert_eq!(rt.state.lang, less_i18n::Lang::En);

    rt.update(|s, tx| s.set_lang(less_i18n::Lang::Vi, tx));
    rt.frame(0.0);
    assert_eq!(rt.state.app_config.language, "vi");

    rt.update(|s, tx| s.switch_account(1, tx));
    rt.frame(0.0);
    assert_eq!(rt.state.lang, less_i18n::Lang::Vi);

    rt.update(|s, tx| s.switch_account(0, tx));
    rt.frame(0.0);
    assert_eq!(rt.state.lang, less_i18n::Lang::Vi);
}

#[test]
fn theme_selectbox_switches_and_persists_per_profile() {
    let mut rt = runtime();
    let steve_id = rt.state.accounts[0].id.clone();
    rt.update(|s, _| s.nav = Nav::Settings);
    rt.frame(0.0);
    assert!(rt.find("settings-theme").is_some());

    click(&mut rt, "theme-select-trigger");
    assert!(rt.state.theme_select_open);
    click(&mut rt, "theme-select-option-light");
    assert_eq!(rt.state.theme, ThemeId::Light);
    assert!(!rt.state.theme_select_open);
    assert_eq!(rt.state.settings_for(&steve_id).theme, ThemeId::Light);
    assert!(rt.find("theme-select-trigger").is_some());

    rt.update(|s, tx| s.switch_account(1, tx));
    rt.frame(0.0);
    assert_eq!(rt.state.theme, ThemeId::Oled);
    rt.update(|s, _| s.set_theme(ThemeId::Dark));
    rt.frame(0.0);
    assert_eq!(rt.state.theme, ThemeId::Dark);
    assert_eq!(
        rt.state
            .settings_for(&rt.state.accounts[1].id)
            .theme,
        ThemeId::Dark
    );

    rt.update(|s, tx| s.switch_account(0, tx));
    rt.frame(0.0);
    assert_eq!(rt.state.theme, ThemeId::Light);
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
    rt.update(|s, tx| {
        *s = crate::state::state_from_profile_data(&data);
        s.set_lang(less_i18n::Lang::Vi, tx);
    });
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
        s.open_instance_settings();
        s.instance_settings_section = crate::state::InstanceSettingsSection::Java;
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
    assert_eq!(
        rt.state.java_profiles[0].path.as_deref(),
        Some(fake_java.as_str())
    );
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
    rt.update(|s, _| {
        s.open_instance_settings();
        s.instance_settings_section = crate::state::InstanceSettingsSection::Java;
    });
    rt.frame(0.0);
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
        s.open_instance_settings();
        s.instance_settings_section = crate::state::InstanceSettingsSection::Java;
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
    rt.update(|s, _| {
        s.open_instance_settings();
        s.instance_settings_section = crate::state::InstanceSettingsSection::Java;
    });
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
    rt.update(|s, _| {
        s.open_instance_settings();
        s.instance_settings_section = crate::state::InstanceSettingsSection::Java;
    });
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
        less_core::AppSettings::default()
            .java_path
            .unwrap_or_default()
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
    let manifest_url = format!("http://{}/manifest.json", listener.local_addr().unwrap());
    let mut rt = runtime();
    rt.update(|s, _| {
        s.real_launch = true;
        s.launch_data_root = Some(root.clone());
        s.launch_endpoints.manifest_url = manifest_url;
    });
    rt.frame(0.0);

    let request = rt
        .state
        .build_launch_request(&rt.state.selected_instance().unwrap().clone());
    assert_eq!(
        request.instance.id, rt.state.selected_instance,
        "request carries selected instance"
    );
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
            .any(|entry| entry.message.contains(selected.trim())
                || selected.contains(&entry.message)),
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
    assert!(
        rt.take_copy_request().is_some(),
        "Cmd+C should copy selected log text"
    );
}

#[test]
fn verify_every_launch_setting_toggles_and_persists_per_profile() {
    let mut rt = runtime();
    rt.update(|s, _| {
        s.open_instance_settings();
        s.instance_settings_section = crate::state::InstanceSettingsSection::Launch;
    });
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
    assert!(rt.state.logs.iter().any(|entry| {
        entry
            .message
            .contains("Re-verify game files every launch enabled")
    }));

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
    assert_eq!(
        requests.len(),
        1,
        "folder button should request one path open"
    );
    let expected = root.join("instances").join(&instance_id);
    assert_eq!(requests[0].path, expected);
    assert!(
        expected.is_dir(),
        "instance folder should exist before opening"
    );
    assert!(
        rt.state
            .logs
            .iter()
            .any(|entry| entry.message.contains("Opening instance folder"))
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn more_menu_opens_instance_folder() {
    let root = std::env::temp_dir().join(format!(
        "less-launcher-more-folder-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut rt = runtime();
    rt.update(|s, _| s.launch_data_root = Some(root.clone()));
    rt.frame(0.0);
    let instance_id = rt.state.selected_instance().unwrap().id.clone();
    click(&mut rt, "hero-more");
    click(&mut rt, "instance-actions-open-folder");
    let requests = rt.take_path_requests();
    assert_eq!(requests.len(), 1);
    let expected = root.join("instances").join(&instance_id);
    assert_eq!(requests[0].path, expected);
    assert!(expected.is_dir());
    assert!(rt.find("instance-actions-menu").is_none());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn instances_grid_uses_three_columns_at_minimum_window_width() {
    let mut rt = runtime();
    rt.update(|s, _| s.nav = Nav::Instances);
    rt.frame(0.0);
    assert!(
        rt.find("grid-row-1").is_none(),
        "wide grid should fit 4 cards in one row"
    );
    rt.set_viewport((1040.0, 700.0), 1.0);
    rt.frame(0.0);
    assert!(
        rt.find("grid-row-1").is_some(),
        "minimum width grid should use 3 columns so the 4th card wraps"
    );
}

#[test]
fn player_stdout_lines_do_not_spam_launch_toasts() {
    let mut state = LessState::default();
    state.accounts = vec![less_core::Account::offline(1, "Steve")];
    state.onboarded = true;
    state.launch = LaunchSession::new();
    state.apply_update(less_launch::LaunchUpdate::started(
        less_launch::LaunchPhase::Running,
        "[Client] Minecraft 26.4.1 (Vanilla) launched successfully!",
    ));
    assert_eq!(state.toasts.len(), 1);
    for index in 0..10 {
        state.apply_update(less_launch::LaunchUpdate::log(
            less_launch::LaunchPhase::Running,
            LogLevel::Info,
            format!("[Game] player log line {index}"),
        ));
    }
    assert_eq!(state.toasts.len(), 1, "game output must not toast again");
    assert!(
        state
            .logs
            .iter()
            .any(|log| log.message.contains("player log line 9"))
    );
}

#[test]
fn edit_instance_dialog_validates_and_updates_metadata() {
    let mut rt = runtime();
    assert!(rt.find("hero-more").is_some());
    assert!(rt.find("hero-edit").is_none());
    click(&mut rt, "hero-more");
    assert!(rt.find("instance-actions-menu").is_some());
    assert!(rt.find("instance-actions-edit").is_some());
    assert!(rt.find("instance-actions-open-folder").is_some());
    assert!(rt.find("instance-actions-delete").is_some());
    click(&mut rt, "instance-actions-edit");
    assert!(rt.find("dialog-edit-instance").is_some());
    assert!(rt.find("edit-instance-aside").is_some());
    assert!(rt.find("edit-instance-preview").is_some());
    assert!(rt.find("edit-instance-name").is_some());
    assert!(rt.find("edit-instance-description").is_some());
    assert!(rt.find("edit-instance-version-trigger").is_some());
    assert!(rt.find("edit-instance-ram").is_some());
    assert!(rt.find("edit-instance-advanced-toggle").is_some());
    assert!(rt.find("edit-instance-jvm-args").is_none());
    assert!(rt.find("edit-instance-game-args").is_none());
    assert!(rt.find("edit-instance-warning").is_none());
    click(&mut rt, "edit-instance-advanced-toggle");
    assert!(rt.find("edit-instance-jvm-args").is_some());
    assert!(rt.find("edit-instance-game-args").is_some());

    rt.update(|s, _| {
        s.instance_edit.as_mut().unwrap().name.replace_text("   ");
    });
    rt.frame(0.0);
    click(&mut rt, "dialog-edit-submit");
    assert!(rt.find("dialog-edit-instance").is_some());
    assert!(rt.state.dialog_error.is_some());
    assert_eq!(
        rt.state.selected_instance().unwrap().name,
        "Vanilla SMP 1.21.4"
    );

    rt.update(|s, _| {
        let draft = s.instance_edit.as_mut().unwrap();
        draft.name.replace_text("Renamed");
        s.set_edit_version("9.9.9");
    });
    rt.frame(0.0);
    assert!(rt.find("edit-instance-warning").is_some());
    click(&mut rt, "dialog-edit-submit");
    assert!(rt.find("dialog-edit-instance").is_some());
    assert_eq!(
        rt.state.selected_instance().unwrap().name,
        "Vanilla SMP 1.21.4"
    );

    rt.update(|s, _| {
        s.set_edit_version("1.20.1");
        let draft = s.instance_edit.as_mut().unwrap();
        draft.description.replace_text("Updated description");
        draft.jvm_args.replace_text("-XX:+UseG1GC");
        draft.game_args.replace_text("--fullscreen");
        s.set_edit_ram(10.0);
    });
    rt.frame(0.0);
    click(&mut rt, "dialog-edit-submit");
    assert_eq!(rt.state.dialog, crate::state::Dialog::None);
    let inst = rt.state.selected_instance().unwrap();
    assert_eq!(inst.name, "Renamed");
    assert_eq!(inst.version, "1.20.1");
    assert_eq!(inst.ram_gb, 10);
    assert_eq!(inst.description, "Updated description");
    assert_eq!(inst.jvm_args, "-XX:+UseG1GC");
    assert_eq!(inst.game_args, "--fullscreen");
    assert!(rt.state.verify_every_launch);
    assert!(rt.find("dialog-edit-instance").is_none());
    assert!(
        rt.state
            .logs
            .iter()
            .any(|entry| entry.message.contains("Updated instance Renamed"))
    );
}

#[test]
fn edit_instance_dialog_advanced_collapses_and_responsive_layout_switches() {
    let mut rt = open_edit_runtime();
    assert!(rt.find("edit-instance-advanced-toggle").is_some());
    assert!(rt.find("edit-instance-jvm-args").is_none());
    click(&mut rt, "edit-instance-advanced-toggle");
    assert!(rt.find("edit-instance-jvm-args").is_some());
    click(&mut rt, "edit-instance-advanced-toggle");
    assert!(rt.find("edit-instance-jvm-args").is_none());

    rt.set_viewport((1040.0, 700.0), 1.0);
    rt.frame(0.0);
    assert!(rt.find("edit-instance-aside").is_some());
    assert!(rt.find("edit-instance-main-scroll").is_some());
    rt.set_viewport((860.0, 700.0), 1.0);
    rt.frame(0.0);
    assert!(rt.find("edit-instance-aside").is_none());
    assert!(rt.find("edit-instance-body").is_some());
    assert!(rt.find("edit-instance-preview").is_some());
    assert!(rt.find("dialog-edit-submit").is_some());
}

#[test]
fn edit_instance_dialog_shows_inline_name_error_and_clears_on_edit() {
    let mut rt = open_edit_runtime();
    rt.update(|s, _| {
        if let Some(draft) = &mut s.instance_edit {
            draft.name.replace_text("   ");
        }
    });
    rt.frame(0.0);
    click(&mut rt, "dialog-edit-submit");
    assert!(rt.find("edit-error-name").is_some());
    assert!(rt.find("dialog-edit-instance").is_some());
    rt.update(|s, _| {
        if let Some(draft) = &mut s.instance_edit {
            draft.name.replace_text("Fixed Name");
        }
        s.dialog_error = None;
        s.edit_error_field = None;
    });
    rt.frame(0.0);
    assert!(rt.find("edit-error-name").is_none());
    click(&mut rt, "dialog-edit-submit");
    assert_eq!(rt.state.dialog, crate::state::Dialog::None);
}

#[test]
fn edit_instance_loader_change_from_instances_view_warns_and_verifies() {
    let mut rt = runtime();
    rt.update(|s, tx| s.select_instance("fabric-cobblemon", tx));
    rt.frame(0.0);
    click(&mut rt, "nav-instances");
    assert!(rt.find("instance-edit-fabric-cobblemon").is_none());
    assert!(rt.find("instance-more-fabric-cobblemon").is_some());
    click(&mut rt, "instance-more-fabric-cobblemon");
    assert!(rt.find("instance-actions-menu").is_some());
    click(&mut rt, "instance-actions-edit");
    assert!(rt.find("dialog-edit-instance").is_some());
    click(&mut rt, "edit-instance-loader-vanilla");
    assert_eq!(
        rt.state.instance_edit.as_ref().unwrap().loader,
        Loader::Vanilla
    );
    assert!(rt.find("edit-instance-warning").is_some());
    click(&mut rt, "dialog-edit-submit");
    let inst = rt
        .state
        .instances
        .iter()
        .find(|item| item.id == "fabric-cobblemon")
        .unwrap();
    assert_eq!(inst.loader, Loader::Vanilla);
    assert_eq!(inst.provider, "vanilla");
    assert!(rt.state.verify_every_launch);
}

#[test]
fn edited_instance_persists_per_profile_and_reloads() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "less-launcher-edit-instance-{}-{unique}",
        std::process::id()
    ));
    let store = less_profile::ProfileStore::new(dir.join("profile.json"));
    let mut rt = runtime();
    rt.update(|s, _| s.profile_store = Some(store.clone()));

    rt.update(|s, _| {
        s.open_dialog(crate::state::Dialog::EditInstance("vanilla-1214".into()));
        let draft = s.instance_edit.as_mut().unwrap();
        draft.name.replace_text("Steve Edited");
        draft.jvm_args.replace_text("-XX:+UseG1GC");
        draft.game_args.replace_text("--demo");
        s.set_edit_version("1.20.6");
    });
    rt.update(|s, tx| s.submit_edit_instance(tx));
    rt.frame(0.0);
    let saved = store.load().unwrap();
    assert_eq!(
        saved
            .find("acc-1")
            .unwrap()
            .instance("vanilla-1214")
            .unwrap()
            .name,
        "Steve Edited"
    );
    assert_eq!(
        saved
            .find("acc-1")
            .unwrap()
            .instance("vanilla-1214")
            .unwrap()
            .jvm_args,
        "-XX:+UseG1GC"
    );
    assert_eq!(
        saved
            .find("acc-1")
            .unwrap()
            .instance("vanilla-1214")
            .unwrap()
            .game_args,
        "--demo"
    );
    assert_eq!(
        saved
            .find("acc-2")
            .unwrap()
            .instance("vanilla-1214")
            .unwrap()
            .name,
        "Vanilla SMP 1.21.4"
    );

    rt.update(|s, tx| s.switch_account(1, tx));
    rt.frame(0.0);
    rt.update(|s, _| {
        s.open_dialog(crate::state::Dialog::EditInstance("vanilla-1214".into()));
        let draft = s.instance_edit.as_mut().unwrap();
        draft.name.replace_text("Alex Edited");
        s.set_edit_version("1.18.2");
    });
    rt.update(|s, tx| s.submit_edit_instance(tx));
    rt.frame(0.0);
    let saved = store.load().unwrap();
    assert_eq!(
        saved
            .find("acc-1")
            .unwrap()
            .instance("vanilla-1214")
            .unwrap()
            .name,
        "Steve Edited"
    );
    assert_eq!(
        saved
            .find("acc-2")
            .unwrap()
            .instance("vanilla-1214")
            .unwrap()
            .name,
        "Alex Edited"
    );
    let reopened = crate::state::state_from_profile_data(&saved);
    assert_eq!(reopened.selected_instance().unwrap().name, "Alex Edited");
    assert_eq!(reopened.selected_instance().unwrap().version, "1.18.2");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn delete_instance_confirmation_cancel_cleanup_and_fallback() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "less-launcher-delete-instance-{}-{unique}",
        std::process::id()
    ));
    let folder = root.join("instances").join("vanilla-1214");
    let sibling = root.join("instances").join("fabric-cobblemon");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::create_dir_all(&sibling).unwrap();
    std::fs::write(folder.join("save.dat"), b"save").unwrap();
    std::fs::write(sibling.join("keep.dat"), b"keep").unwrap();
    let shared = root.join("assets").join("shared.txt");
    std::fs::create_dir_all(shared.parent().unwrap()).unwrap();
    std::fs::write(&shared, b"shared").unwrap();

    let mut rt = runtime();
    rt.update(|s, _| s.launch_data_root = Some(root.clone()));
    click(&mut rt, "hero-more");
    click(&mut rt, "instance-actions-delete");
    assert!(rt.find("dialog-delete-instance").is_some());
    assert!(rt.find("delete-instance-remove-files").is_some());
    click(&mut rt, "dialog-cancel");
    assert!(rt.find("dialog-delete-instance").is_none());
    assert!(rt.state.instances.iter().any(|i| i.id == "vanilla-1214"));
    assert!(folder.exists(), "cancel must leave the folder untouched");

    click(&mut rt, "hero-more");
    click(&mut rt, "instance-actions-delete");
    click(&mut rt, "delete-instance-remove-files");
    assert!(rt.state.delete_instance_remove_files);
    click(&mut rt, "dialog-delete-confirm");
    assert!(rt.find("dialog-delete-instance").is_none());
    assert!(!rt.state.instances.iter().any(|i| i.id == "vanilla-1214"));
    assert_eq!(rt.state.selected_instance, "fabric-cobblemon");
    assert!(
        !folder.exists(),
        "confirmed delete should remove instance folder"
    );
    assert!(sibling.join("keep.dat").exists());
    assert!(shared.exists(), "shared assets must be kept");
    assert!(
        rt.state
            .logs
            .iter()
            .any(|entry| entry.message.contains("Deleted instance Vanilla SMP"))
    );

    rt.update(|s, tx| s.switch_account(1, tx));
    rt.frame(0.0);
    assert!(
        rt.state.instances.iter().any(|i| i.id == "vanilla-1214"),
        "other profiles keep their own instances"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn delete_instance_without_files_leaves_empty_state_and_is_safe() {
    let mut rt = onboarding_runtime();
    submit_onboarding(&mut rt, "Miner_01");
    rt.update(|s, _| {
        s.open_dialog(crate::state::Dialog::CreateInstance);
        s.set_wizard_value("name", "Only World");
    });
    rt.update(|s, tx| s.submit_create_instance(tx));
    rt.frame(0.0);
    let id = rt.state.selected_instance.clone();
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "less-launcher-delete-missing-{}-{unique}",
        std::process::id()
    ));
    rt.update(|s, _| {
        s.launch_data_root = Some(root.clone());
        s.open_dialog(crate::state::Dialog::DeleteInstance(id.clone()));
        s.delete_instance_remove_files = true;
    });
    rt.update(|s, tx| s.confirm_delete_instance(tx));
    rt.frame(0.0);
    assert!(rt.state.instances.is_empty());
    assert_eq!(rt.state.selected_instance, "");
    assert!(rt.find("hero-empty").is_some());
    click(&mut rt, "play-btn");
    assert_eq!(rt.state.launch.phase(), LaunchPhase::Idle);
}

#[test]
fn delete_instance_rejects_traversal_and_reports_errors() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "less-launcher-delete-traversal-{}-{unique}",
        std::process::id()
    ));
    let outside = root.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    let marker = outside.join("marker.txt");
    std::fs::write(&marker, b"keep").unwrap();

    let mut rt = runtime();
    rt.update(|s, _| {
        s.launch_data_root = Some(root.clone());
        s.instances.push(less_core::Instance {
            id: "../outside".into(),
            name: "Evil".into(),
            version: "1.21.4".into(),
            ..Default::default()
        });
        s.open_dialog(crate::state::Dialog::DeleteInstance("../outside".into()));
        s.delete_instance_remove_files = true;
    });
    rt.update(|s, tx| s.confirm_delete_instance(tx));
    rt.frame(0.0);
    assert!(
        marker.exists(),
        "path traversal must never delete outside folders"
    );
    assert!(!rt.state.instances.iter().any(|i| i.id == "../outside"));
    assert!(
        rt.state
            .logs
            .iter()
            .any(|entry| entry.level == LogLevel::Error)
    );
    assert!(
        rt.state
            .toasts
            .iter()
            .any(|toast| toast.kind == crate::state::ToastKind::Warning)
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn launch_request_includes_instance_jvm_and_game_overrides() {
    let mut rt = runtime();
    let selected = rt.state.selected_instance.clone();
    rt.update(|s, _| {
        let inst = s
            .instances
            .iter_mut()
            .find(|item| item.id == selected)
            .unwrap();
        inst.jvm_args = "-XX:+UseZGC -Dfoo=bar".into();
        inst.game_args = "--fullscreen --demo".into();
    });
    rt.frame(0.0);
    let request = rt
        .state
        .build_launch_request(&rt.state.selected_instance().unwrap().clone());
    assert!(request.jvm_args.contains(&"-XX:+UseZGC".to_string()));
    assert!(request.jvm_args.contains(&"-Dfoo=bar".to_string()));
    assert_eq!(
        request.extra_game_args,
        vec!["--fullscreen".to_string(), "--demo".to_string()]
    );
}

fn wait_for<F: Fn(&LessState) -> bool>(rt: &mut rune::Runtime<LessState>, condition: F) {
    for _ in 0..400 {
        rt.frame(0.0);
        if condition(&rt.state) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("timed out waiting for update state");
}

#[test]
fn general_settings_sections_and_instance_settings_navigation() {
    let mut rt = runtime();
    click(&mut rt, "nav-settings");
    assert_eq!(rt.state.nav, Nav::Settings);
    assert!(rt.find("settings-section-general").is_some());
    assert!(rt.find("settings-section-updates").is_some());
    assert!(rt.find("settings-section-about").is_some());
    assert!(rt.find("settings-language").is_some());

    click(&mut rt, "settings-section-updates");
    assert!(rt.find("settings-updates-status").is_some());
    assert!(rt.find("updates-check-now").is_some());
    assert!(rt.find("settings-updates-auto-check").is_some());

    click(&mut rt, "settings-section-about");
    assert!(rt.find("settings-about").is_some());
    assert!(rt.find("settings-about-repo").is_some());

    click(&mut rt, "nav-home");
    click(&mut rt, "hero-customize");
    assert_eq!(rt.state.nav, Nav::InstanceSettings);
    assert!(rt.find("titlebar-instance-nav").is_some());
    assert!(rt.find("titlebar-instance-back").is_some());
    assert!(rt.find("settings-ram").is_some());
    assert!(rt.find("settings-section-performance").is_some());

    click(&mut rt, "settings-section-java");
    assert!(rt.find("settings-java").is_some());
    click(&mut rt, "settings-section-display");
    assert!(rt.find("settings-resolution").is_some());
    click(&mut rt, "settings-section-launch");
    assert!(rt.find("settings-verify-every-launch").is_some());

    click(&mut rt, "titlebar-instance-back");
    assert_eq!(rt.state.nav, Nav::Home);
    assert!(rt.find("titlebar-instance-nav").is_none());
}

#[test]
fn update_check_shows_pill_and_click_downloads_to_restart() {
    let root = temp_dir("less-update-flow");
    let payload = b"fake-update-archive".to_vec();
    let digest = less_hasher::sha256_bytes(&payload);
    let archive_name = "less-launcher-v0.2.0-windows-x64.zip";
    let base_payload = payload.clone();
    let server = less_update::test_support::MockServer::start(|base| {
        let mut routes = std::collections::HashMap::new();
        let releases = serde_json::json!([{
            "tag_name": "v0.2.0",
            "name": "v0.2.0",
            "draft": false,
            "prerelease": false,
            "assets": [
                { "name": archive_name, "browser_download_url": format!("{base}/download/win.zip"), "size": base_payload.len() },
                { "name": "release-notes.json", "browser_download_url": format!("{base}/download/notes.json"), "size": 100 },
                { "name": "SHA256SUMS.txt", "browser_download_url": format!("{base}/download/sums.txt"), "size": 100 }
            ]
        }])
        .to_string();
        let notes = serde_json::json!({
            "version": "0.2.0",
            "areas": [{ "title": "Launcher Updates", "items": ["Check for updates"] }]
        })
        .to_string();
        routes.insert(
            "/repos/PlayerNguyen/less-launcher-rust/releases?per_page=100".to_string(),
            less_update::test_support::MockRoute::ok(releases.into_bytes()),
        );
        routes.insert(
            "/download/win.zip".to_string(),
            less_update::test_support::MockRoute::ok(payload.clone()),
        );
        routes.insert(
            "/download/notes.json".to_string(),
            less_update::test_support::MockRoute::ok(notes.into_bytes()),
        );
        routes.insert(
            "/download/sums.txt".to_string(),
            less_update::test_support::MockRoute::ok(
                format!("{digest}  {archive_name}\n").into_bytes(),
            ),
        );
        routes
    });

    let mut rt = runtime();
    rt.update(|s, _| {
        s.launch_data_root = Some(root.clone());
        s.update_api_base = Some(server.base_url().to_string());
        s.update_target = Some(less_update::UpdateTarget::WindowsX64);
        s.update_production = true;
        s.real_update = false;
        s.app_version = "0.0.1".into();
    });
    rt.frame(0.0);
    rt.update(|s, tx| s.check_for_updates(tx));
    wait_for(&mut rt, |s| {
        matches!(s.update_status, crate::state::UpdateStatus::Available(_))
    });
    rt.frame(0.0);
    assert!(rt.find("titlebar-update-available").is_some());

    click(&mut rt, "titlebar-update-available");
    wait_for(&mut rt, |s| {
        matches!(s.update_status, crate::state::UpdateStatus::Restarting)
    });
    rt.frame(0.0);
    assert!(rt.find("titlebar-update-progress").is_some());
    assert!(rt.find("titlebar-update-available").is_none());
    assert!(
        root.join("cache/updates/0.2.0")
            .join(archive_name)
            .is_file()
    );
    let pending = root.join("updates/pending-notes.json");
    assert!(pending.is_file());
    let notes =
        less_update::ReleaseNotes::parse(&std::fs::read_to_string(&pending).unwrap()).unwrap();
    assert_eq!(notes.areas[0].title, "Launcher Updates");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn titlebar_progress_ring_replaces_pill_without_text() {
    let mut rt = runtime();
    rt.update(|s, _| {
        s.update_status = crate::state::UpdateStatus::Downloading { progress: 0.42 };
    });
    rt.frame(0.0);
    rt.presented("titlebar-update-progress")
        .expect("progress ring should render");
    assert!(rt.find("titlebar-update-available").is_none());

    rt.update(|s, _| {
        s.update_status = crate::state::UpdateStatus::Installing;
    });
    rt.frame(0.0);
    assert!(rt.find("titlebar-update-progress").is_some());
}

#[test]
fn release_notes_popup_appears_after_update_and_marks_seen() {
    let root = temp_dir("less-update-popup");
    std::fs::create_dir_all(root.join("updates")).unwrap();
    let store = less_config::ConfigStore::new(root.join("launcher.json"));
    let mut config = less_config::LauncherConfig::default();
    config.updates.last_seen_version = "0.0.1".into();
    store.save(&config).unwrap();
    let notes = crate::state::sample_release_notes();
    std::fs::write(
        root.join("updates/pending-notes.json"),
        serde_json::to_string_pretty(&notes).unwrap(),
    )
    .unwrap();

    let mut rt = runtime();
    rt.update(|s, _| {
        s.launch_data_root = Some(root.clone());
        s.app_version = "0.2.0".into();
        s.apply_app_config(store.clone(), config.clone());
    });
    rt.frame(0.0);
    assert_eq!(rt.state.dialog, crate::state::Dialog::ReleaseNotes);
    assert!(rt.find("dialog-release-notes").is_some());
    assert!(rt.find("release-notes-got-it").is_some());

    click(&mut rt, "release-notes-got-it");
    assert_eq!(rt.state.dialog, crate::state::Dialog::None);
    assert!(rt.state.release_notes_popup.is_none());
    assert!(!root.join("updates/pending-notes.json").exists());
    assert_eq!(store.load().unwrap().updates.last_seen_version, "0.2.0");

    // Fresh configs never show a popup on first launch.
    let fresh_store = less_config::ConfigStore::new(root.join("fresh.json"));
    let mut fresh = less_config::LauncherConfig::default();
    fresh.updates.last_seen_version = String::new();
    let mut fresh_state = crate::state::demo_state();
    fresh_state.launch_data_root = Some(root.clone());
    fresh_state.app_version = "0.2.0".into();
    fresh_state.apply_app_config(fresh_store.clone(), fresh);
    assert_eq!(fresh_state.dialog, crate::state::Dialog::None);
    assert!(fresh_state.release_notes_popup.is_none());
    assert_eq!(
        fresh_store.load().unwrap().updates.last_seen_version,
        "0.2.0"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn global_language_persists_in_launcher_config() {
    let root = temp_dir("less-config-language");
    let store = less_config::ConfigStore::new(root.join("launcher.json"));
    let mut rt = runtime();
    rt.update(|s, _| s.config_store = Some(store.clone()));
    rt.update(|s, tx| s.set_lang(less_i18n::Lang::Vi, tx));
    rt.frame(0.0);
    assert_eq!(store.load().unwrap().language, "vi");

    let mut reopened = crate::state::demo_state();
    reopened.apply_app_config(store.clone(), store.load().unwrap());
    assert_eq!(reopened.lang, less_i18n::Lang::Vi);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn general_settings_instances_and_java_sections_render_controls() {
    let mut rt = runtime();
    click(&mut rt, "nav-settings");
    assert!(rt.find("settings-section-general").is_some());
    assert!(rt.find("settings-section-instances").is_some());
    assert!(rt.find("settings-section-java").is_some());
    assert!(rt.find("settings-section-updates").is_some());
    assert!(rt.find("settings-section-about").is_some());

    click(&mut rt, "settings-section-instances");
    assert_eq!(
        rt.state.general_settings_section,
        crate::state::GeneralSettingsSection::Instances
    );
    assert!(rt.find("settings-instances-default-ram").is_some());
    assert!(rt.find("general-default-ram-slider").is_some());
    assert!(rt.find("settings-instances-default-resolution").is_some());
    assert!(rt.find("settings-instances-width").is_some());
    assert!(rt.find("settings-instances-height").is_some());

    click(&mut rt, "settings-section-java");
    assert_eq!(
        rt.state.general_settings_section,
        crate::state::GeneralSettingsSection::Java
    );
    assert!(rt.find("settings-java-path").is_some());
    assert!(rt.find("settings-java-path-detect").is_some());
    assert!(rt.find("settings-java-jvm-args").is_some());
}

#[test]
fn general_instances_default_ram_persists_and_seeds_new_instances() {
    let (root, store) = general_config_fixture("less-general-ram");
    let mut rt = runtime();
    attach_general_config(&mut rt, &root, &store);
    let existing: Vec<(String, u8)> = rt
        .state
        .instances
        .iter()
        .map(|instance| (instance.id.clone(), instance.ram_gb))
        .collect();

    rt.update(|s, _| s.set_default_ram(12.0));
    rt.frame(0.0);
    assert_eq!(rt.state.app_config.default_ram_gb, 12);
    assert_eq!(store.load().unwrap().default_ram_gb, 12);

    rt.update(|s, _| s.set_default_ram(99.0));
    rt.frame(0.0);
    assert_eq!(rt.state.app_config.default_ram_gb, less_core::MAX_RAM_GB);
    rt.update(|s, _| s.set_default_ram(12.0));
    rt.frame(0.0);

    rt.update(|s, _| {
        s.open_dialog(crate::state::Dialog::CreateInstance);
        s.set_wizard_value("name", "Default Ram World");
        s.set_wizard_value("minecraft_version", "1.21.4");
    });
    rt.frame(0.0);
    assert_eq!(rt.state.wizard_preview().ram_gb, 12);
    rt.update(|s, tx| s.submit_create_instance(tx));
    rt.frame(0.0);
    assert_eq!(rt.state.selected_instance().unwrap().ram_gb, 12);
    for (id, ram) in existing {
        let instance = rt.state.instances.iter().find(|i| i.id == id).unwrap();
        assert_eq!(instance.ram_gb, ram, "existing instance {id} must keep its RAM");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn general_instances_resolution_persists_and_ignores_invalid_edits() {
    let (root, store) = general_config_fixture("less-general-resolution");
    let mut rt = runtime();
    attach_general_config(&mut rt, &root, &store);
    open_general_section(&mut rt, crate::state::GeneralSettingsSection::Instances);
    assert!(rt.find("settings-instances-width").is_some());

    rt.update(|s, _| {
        s.default_width.replace_text("1600");
        s.default_height.replace_text("900");
    });
    rt.frame(0.0);
    assert_saved_resolution(&rt, &store, 1600, 900);

    rt.update(|s, _| {
        s.default_width.replace_text("");
        s.default_height.replace_text("0");
    });
    rt.frame(0.0);
    assert_saved_resolution(&rt, &store, 1600, 900);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn general_java_defaults_persist_and_detect_updates_config() {
    let (root, store) = general_config_fixture("less-general-java");
    let mut rt = runtime();
    attach_general_config(&mut rt, &root, &store);
    open_general_section(&mut rt, crate::state::GeneralSettingsSection::Java);
    assert!(rt.find("settings-java-path").is_some());
    assert!(rt.find("settings-java-path-detect").is_some());
    assert!(rt.find("settings-java-jvm-args").is_some());

    rt.update(|s, _| {
        s.default_java_path.replace_text("/custom/java/bin/java");
        s.default_jvm_args.replace_text("-Xmx3G");
    });
    rt.frame(0.0);
    assert_eq!(
        rt.state.app_config.java_path.as_deref(),
        Some("/custom/java/bin/java")
    );
    assert_eq!(rt.state.app_config.jvm_args, "-Xmx3G");
    let saved = store.load().unwrap();
    assert_eq!(saved.java_path.as_deref(), Some("/custom/java/bin/java"));
    assert_eq!(saved.jvm_args, "-Xmx3G");

    let extra_roots = [root.join("runtime").join("jre")];
    let expected = less_jre::find_java_for_major_in(21, &extra_roots)
        .map(|path| path.to_string_lossy().into_owned())
        .or_else(less_jre::find_java_path);
    click(&mut rt, "settings-java-path-detect");
    if let Some(expected) = expected {
        assert_eq!(rt.state.default_java_path.text, expected);
        assert_eq!(
            rt.state.app_config.java_path.as_deref(),
            Some(expected.as_str())
        );
        assert_eq!(
            store.load().unwrap().java_path.as_deref(),
            Some(expected.as_str())
        );
    } else {
        assert!(
            rt.state
                .toasts
                .iter()
                .any(|toast| toast.kind == crate::state::ToastKind::Warning)
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn general_defaults_seed_new_profiles_without_touching_existing() {
    let (root, store) = general_config_fixture("less-general-seed");
    let mut config = less_config::LauncherConfig::default();
    config.width = 1600;
    config.height = 900;
    config.java_path = Some("/custom/java/bin/java".into());
    config.jvm_args = "-Xmx3G".into();
    config.default_ram_gb = 10;
    config.updates.last_seen_version = less_version::version().to_string();
    store.save(&config).unwrap();

    let mut rt = onboarding_runtime();
    rt.update(|s, _| {
        s.launch_data_root = Some(root.clone());
        s.apply_app_config(store.clone(), config.clone());
    });
    rt.frame(0.0);
    submit_onboarding(&mut rt, "Seeded_01");
    let account_id = rt.state.active_account().id.clone();
    assert_seeded_settings(&rt.state.settings_for(&account_id));
    assert_eq!(rt.state.res_width.text, "1600");
    assert_eq!(rt.state.java_path.text, "/custom/java/bin/java");
    assert_eq!(rt.state.jvm_args.text, "-Xmx3G");

    let mut rt = runtime();
    rt.update(|s, _| {
        s.launch_data_root = Some(root.clone());
        s.apply_app_config(store.clone(), config.clone());
        s.open_dialog(crate::state::Dialog::AddAccount);
        s.draft_username.replace_text("Seeded_02");
    });
    rt.frame(0.0);
    rt.update(|s, tx| s.submit_add_account(tx));
    rt.frame(0.0);
    let added_id = rt.state.active_account().id.clone();
    assert_seeded_settings(&rt.state.settings_for(&added_id));

    let mut data = less_profile::ProfileData::default();
    let mut profile = less_profile::Profile::offline(1, "Existing");
    let mut existing = less_core::AppSettings::default();
    existing.width = 1920;
    existing.height = 1080;
    existing.java_path = Some("/existing/java".into());
    existing.jvm_args = "-Xmx6G".into();
    existing.java_profiles[0].path = Some("/existing/java".into());
    existing.java_profiles[0].jvm_args = "-Xmx6G".into();
    profile.settings = existing;
    data.upsert(profile).unwrap();
    let mut existing_state = crate::state::state_from_profile_data(&data);
    existing_state.apply_app_config(store.clone(), config.clone());
    let existing_id = existing_state.accounts[0].id.clone();
    let kept = existing_state.settings_for(&existing_id);
    assert_eq!(kept.width, 1920);
    assert_eq!(kept.height, 1080);
    assert_eq!(kept.java_path.as_deref(), Some("/existing/java"));
    assert_eq!(kept.jvm_args, "-Xmx6G");
    assert_eq!(existing_state.res_width.text, "1920");
    assert_eq!(existing_state.java_path.text, "/existing/java");
    assert_eq!(existing_state.jvm_args.text, "-Xmx6G");

    let mut fallback = crate::state::demo_state();
    fallback.apply_app_config(store.clone(), config.clone());
    fallback.profile_settings.clear();
    fallback.load_active_settings();
    assert_eq!(fallback.res_width.text, "1600");
    assert_eq!(fallback.res_height.text, "900");
    assert_eq!(fallback.java_path.text, "/custom/java/bin/java");
    assert_eq!(fallback.jvm_args.text, "-Xmx3G");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn logout_preserves_profile_data_and_instance_folders() {
    let dir = temp_dir("less-launcher-logout-store");
    let root = temp_dir("less-launcher-logout-root");
    let folder = root.join("instances").join("vanilla-1214");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("save.dat"), b"keep").unwrap();
    let store = less_profile::ProfileStore::new(dir.join("profile.json"));
    let mut rt = runtime();
    rt.update(|s, _| {
        s.profile_store = Some(store.clone());
        s.launch_data_root = Some(root.clone());
    });
    rt.update(|s, _| {
        s.java_path.replace_text("/jdk/logout/bin/java");
        s.sync_active_settings();
        s.persist_profiles();
    });
    rt.frame(0.0);

    logout_to_onboarding(&mut rt);

    assert!(!rt.state.onboarded);
    assert_eq!(rt.state.accounts.len(), 2);
    assert!(folder.join("save.dat").exists(), "logout must keep instance folders");
    assert_eq!(rt.state.profile_instances.get("acc-1").unwrap().len(), 4);
    let saved = store.load().unwrap();
    assert_eq!(saved.profiles.len(), 2);
    let steve = saved.find("acc-1").unwrap();
    assert_eq!(steve.instances.len(), 4);
    assert_eq!(
        steve.settings.java_path.as_deref(),
        Some("/jdk/logout/bin/java")
    );
    assert_eq!(saved.find("acc-2").unwrap().instances.len(), 2);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn onboarding_create_profile_keeps_existing_profiles() {
    let dir = temp_dir("less-launcher-create-with-existing");
    let store = less_profile::ProfileStore::new(dir.join("profile.json"));
    let mut rt = runtime();
    rt.update(|s, _| s.profile_store = Some(store.clone()));
    rt.frame(0.0);

    logout_to_onboarding(&mut rt);
    assert!(!rt.state.onboarded);
    assert_eq!(rt.state.accounts.len(), 2);

    rt.update(|s, _| s.draft_username.replace_text("Third_User"));
    click(&mut rt, "onboarding-submit");
    assert!(rt.state.onboarded);
    assert_eq!(rt.state.accounts.len(), 3);
    assert_eq!(rt.state.active_account().username, "Third_User");
    let new_id = rt.state.active_account().id.clone();
    assert_eq!(rt.state.instances.len(), 0);

    let saved = store.load().unwrap();
    assert_eq!(saved.profiles.len(), 3);
    assert_eq!(saved.find("acc-1").unwrap().instances.len(), 4);
    assert_eq!(saved.find("acc-2").unwrap().instances.len(), 2);
    assert_eq!(saved.find(&new_id).unwrap().instances.len(), 0);
    assert_eq!(saved.active.as_deref(), Some(new_id.as_str()));

    logout_to_onboarding(&mut rt);
    assert_eq!(rt.state.accounts.len(), 3);
    assert!(rt.find(&format!("onboarding-profile-{new_id}")).is_some());
    click(&mut rt, "onboarding-profile-acc-1");
    assert!(rt.state.onboarded);
    assert_eq!(rt.state.instances.len(), 4);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn delete_profile_confirms_and_cleans_owned_data() {
    let root = temp_dir("less-launcher-delete-profile");
    let dir = temp_dir("less-launcher-delete-profile-store");
    let write = |rel: &str, data: &[u8]| {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, data).unwrap();
    };
    write("instances/better-mc-4/save.dat", b"save");
    write("instances/atm10/mods/mod.jar", b"mod");
    write("instances/vanilla-1214/shared.dat", b"shared");
    write("instances/fabric-cobblemon/shared.dat", b"shared");
    write("instances/acc-1/profile.dat", b"profile");
    write("instances/acc-2/profile.dat", b"keep");
    write("assets/shared.txt", b"assets");
    write("libraries/lib.jar", b"lib");
    write("versions/1.21/version.json", b"version");
    write("runtime/jre/bin/java", b"java");

    let store = less_profile::ProfileStore::new(dir.join("profile.json"));
    let mut rt = runtime();
    rt.update(|s, _| {
        s.launch_data_root = Some(root.clone());
        s.profile_store = Some(store.clone());
        s.persist_profiles();
    });
    rt.frame(0.0);

    logout_to_onboarding(&mut rt);
    assert!(rt.find("onboarding-profile-more-acc-1").is_some());

    click(&mut rt, "onboarding-profile-more-acc-1");
    assert!(rt.find("onboarding-profile-menu").is_some());
    assert!(rt.find("onboarding-profile-delete").is_some());
    click(&mut rt, "onboarding-profile-menu-scrim");
    assert!(rt.find("onboarding-profile-menu").is_none());

    click(&mut rt, "onboarding-profile-more-acc-1");
    click(&mut rt, "onboarding-profile-delete");
    assert_eq!(
        rt.state.dialog,
        crate::state::Dialog::DeleteProfile("acc-1".into())
    );
    assert!(rt.find("dialog-delete-profile").is_some());
    assert!(rt.find("delete-profile-body").is_some());
    click(&mut rt, "dialog-cancel");
    assert!(rt.find("dialog-delete-profile").is_none());
    assert_eq!(rt.state.accounts.len(), 2);
    assert!(root.join("instances/better-mc-4/save.dat").exists());
    assert!(root.join("instances/acc-1/profile.dat").exists());

    click(&mut rt, "onboarding-profile-more-acc-1");
    click(&mut rt, "onboarding-profile-delete");
    click(&mut rt, "dialog-delete-profile-confirm");
    assert!(rt.find("dialog-delete-profile").is_none());
    assert_eq!(rt.state.accounts.len(), 1);
    assert_eq!(rt.state.accounts[0].id, "acc-2");
    assert_eq!(rt.state.active_account().id, "acc-2");
    assert!(!rt.state.onboarded);
    assert!(rt.find("onboarding").is_some());
    assert!(rt.find("onboarding-profile-acc-1").is_none());
    assert!(rt.find("onboarding-profile-acc-2").is_some());
    assert!(!root.join("instances/better-mc-4").exists());
    assert!(!root.join("instances/atm10").exists());
    assert!(!root.join("instances/acc-1").exists());
    assert!(root.join("instances/vanilla-1214/shared.dat").exists());
    assert!(root.join("instances/fabric-cobblemon/shared.dat").exists());
    assert!(root.join("instances/acc-2/profile.dat").exists());
    for shared in [
        "assets/shared.txt",
        "libraries/lib.jar",
        "versions/1.21/version.json",
        "runtime/jre/bin/java",
    ] {
        assert!(root.join(shared).exists(), "must keep shared {shared}");
    }
    let saved = store.load().unwrap();
    assert_eq!(saved.profiles.len(), 1);
    assert_eq!(saved.profiles[0].id, "acc-2");
    assert_eq!(saved.active.as_deref(), Some("acc-2"));
    assert!(
        rt.state
            .logs
            .iter()
            .any(|entry| entry.message.contains("Deleted profile Steve_VN (acc-1)"))
    );
    assert!(
        rt.state
            .toasts
            .iter()
            .any(|toast| toast.kind == crate::state::ToastKind::Success
                && toast.message.contains("Deleted profile Steve_VN"))
    );

    // Deleting the last profile leaves the picker in its empty state.
    click(&mut rt, "onboarding-profile-more-acc-2");
    click(&mut rt, "onboarding-profile-delete");
    click(&mut rt, "dialog-delete-profile-confirm");
    assert!(rt.state.accounts.is_empty());
    assert!(!rt.state.onboarded);
    assert!(rt.find("onboarding").is_some());
    assert!(rt.find("onboarding-profiles-empty").is_some());
    assert!(rt.find("onboarding-username").is_some());
    assert!(!root.join("instances/acc-2").exists());
    assert!(!root.join("instances/vanilla-1214").exists());
    assert!(!root.join("instances/fabric-cobblemon").exists());
    assert!(root.join("assets/shared.txt").exists());
    let saved = store.load().unwrap();
    assert!(saved.profiles.is_empty());
    assert_eq!(saved.active, None);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn delete_profile_removes_valid_custom_instances_dir() {
    let root = temp_dir("less-launcher-delete-custom");
    let dir = temp_dir("less-launcher-delete-custom-store");
    let custom = root.join("instances").join("custom-profile");
    std::fs::create_dir_all(&custom).unwrap();
    std::fs::write(custom.join("save.dat"), b"save").unwrap();
    let store = less_profile::ProfileStore::new(dir.join("profile.json"));
    let mut data = less_profile::ProfileData::default();
    let mut profile = less_profile::Profile::offline(1, "Custom");
    profile.instances_dir = Some(custom.clone());
    data.upsert(profile).unwrap();
    store.save(&data).unwrap();

    let mut rt = persisted_runtime(&data, &store, &root);
    rt.update(|s, _| s.open_dialog(crate::state::Dialog::DeleteProfile("acc-offline-1".into())));
    rt.frame(0.0);
    click(&mut rt, "dialog-delete-profile-confirm");
    assert!(rt.state.accounts.is_empty());
    assert!(!custom.exists());
    assert!(store.load().unwrap().profiles.is_empty());
    assert!(
        !rt.state
            .logs
            .iter()
            .any(|entry| entry.level == LogLevel::Error)
    );
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn delete_profile_rejects_traversal_and_reports_cleanup_errors() {
    let root = temp_dir("less-launcher-delete-traversal");
    let dir = temp_dir("less-launcher-delete-traversal-store");
    for name in ["outside", "outside2", "escape"] {
        std::fs::create_dir_all(root.join(name)).unwrap();
        std::fs::write(root.join(name).join("marker.txt"), b"keep").unwrap();
    }
    let store = less_profile::ProfileStore::new(dir.join("profile.json"));
    let mut data = less_profile::ProfileData::default();
    let mut custom = less_profile::Profile::offline(1, "CustomEvil");
    custom.id = "custom-evil".into();
    custom.instances_dir = Some(root.join("instances").join("..").join("outside"));
    custom.instances.push(less_core::Instance {
        id: "../outside2".into(),
        name: "Bad".into(),
        version: "1.21.4".into(),
        ..Default::default()
    });
    data.upsert(custom).unwrap();
    let mut escape = less_profile::Profile::offline(2, "EscapeEvil");
    escape.id = "../escape".into();
    data.upsert(escape).unwrap();
    store.save(&data).unwrap();

    let mut rt = persisted_runtime(&data, &store, &root);
    rt.update(|s, _| s.open_dialog(crate::state::Dialog::DeleteProfile("custom-evil".into())));
    rt.frame(0.0);
    click(&mut rt, "dialog-delete-profile-confirm");
    let markers_kept = ["outside", "outside2"]
        .iter()
        .all(|name| root.join(name).join("marker.txt").exists());
    let error_reported = rt
        .state
        .logs
        .iter()
        .any(|entry| entry.level == LogLevel::Error);
    let warning_shown = rt
        .state
        .toasts
        .iter()
        .any(|toast| toast.kind == crate::state::ToastKind::Warning);
    assert!(markers_kept, "path traversal must not delete outside folders");
    assert!(error_reported && warning_shown, "cleanup errors must surface");

    rt.update(|s, _| s.open_dialog(crate::state::Dialog::DeleteProfile("../escape".into())));
    rt.frame(0.0);
    click(&mut rt, "dialog-delete-profile-confirm");
    assert!(root.join("escape/marker.txt").exists());
    assert!(rt.state.accounts.is_empty());
    assert!(store.load().unwrap().profiles.is_empty());
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn delete_profile_handles_missing_profile_and_folders_gracefully() {
    let root = temp_dir("less-launcher-delete-missing-folders");
    let mut rt = runtime();
    rt.update(|s, _| {
        s.launch_data_root = Some(root.clone());
        s.onboarded = false;
    });
    rt.frame(0.0);
    rt.update(|s, _| s.open_dialog(crate::state::Dialog::DeleteProfile("ghost".into())));
    rt.frame(0.0);
    assert_eq!(rt.state.dialog, crate::state::Dialog::None);
    assert!(rt.find("dialog-delete-profile").is_none());
    assert!(
        rt.state
            .toasts
            .iter()
            .any(|toast| toast.kind == crate::state::ToastKind::Warning)
    );

    click(&mut rt, "onboarding-profile-more-acc-1");
    click(&mut rt, "onboarding-profile-delete");
    click(&mut rt, "dialog-delete-profile-confirm");
    assert_eq!(rt.state.accounts.len(), 1);
    assert!(
        !rt.state
            .logs
            .iter()
            .any(|entry| entry.level == LogLevel::Error),
        "missing folders must not report cleanup errors"
    );
    assert!(
        rt.state
            .toasts
            .iter()
            .any(|toast| toast.kind == crate::state::ToastKind::Success)
    );
}

#[test]
fn discover_layout_fits_narrow_windows_without_overflow() {
    for width in [800.0_f32, 950.0, 1040.0, 1200.0, 1360.0] {
        let mut rt = runtime_with_width(width);
        rt.update(|s, _| {
            s.nav = Nav::Discover;
            s.selected_instance = "fabric-cobblemon".into();
        });
        rt.frame(0.0);
        let overflow = rt
            .elements()
            .into_iter()
            .find(|e| e.rect[0] + e.rect[2] > width + 0.5)
            .map(|e| (e.key.unwrap_or_default(), e.rect));
        assert!(
            overflow.is_none(),
            "Discover content overflows at width {width}: {overflow:?}"
        );
    }
}

#[test]
fn discover_card_opens_detail_view_with_titlebar_breadcrumb() {
    let mut rt = runtime();
    rt.update(|s, _| {
        s.nav = Nav::Discover;
        s.selected_instance = "fabric-cobblemon".into();
    });
    rt.frame(0.0);
    assert!(rt.find("discover-toolbar").is_some());
    click(&mut rt, "resource-sodium");
    assert!(rt.state.discovery_detail.is_some());
    assert!(rt.find("discover-detail").is_some());
    assert!(rt.find("titlebar-discover-nav").is_some());
    assert!(rt.find("discover-toolbar").is_none());
    assert!(rt.find("discover-gallery-sodium").is_some());
    assert!(rt.find("discover-gallery-thumb-sodium-1").is_some());
    click(&mut rt, "discover-gallery-thumb-sodium-1");
    assert_eq!(rt.state.discovery_detail_image, 1);
    click(&mut rt, "titlebar-discover-back");
    assert!(rt.state.discovery_detail.is_none());
    assert!(rt.find("discover-toolbar").is_some());
    assert!(rt.find("titlebar-discover-nav").is_none());
}

#[test]
fn discover_card_install_button_does_not_open_detail() {
    let mut rt = runtime();
    rt.update(|s, _| {
        s.nav = Nav::Discover;
        s.selected_instance = "fabric-cobblemon".into();
    });
    rt.frame(0.0);
    click(&mut rt, "install-sodium");
    assert!(rt.state.discovery_install_jobs.is_empty());
    assert!(rt
        .state
        .discovery_installed
        .iter()
        .any(|item| item.ends_with(":sodium")));
    assert!(rt.state.discovery_detail.is_none());
    assert!(rt.find("discover-detail").is_none());
}

#[test]
fn discover_detail_fits_narrow_windows_without_overflow() {
    for width in [800.0_f32, 950.0, 1040.0, 1360.0] {
        let mut rt = runtime_with_width(width);
        rt.update(|s, _| {
            s.nav = Nav::Discover;
            s.selected_instance = "fabric-cobblemon".into();
        });
        rt.frame(0.0);
        let project = rt.state.discovery_results[0].clone();
        rt.update(|s, tx| s.open_discovery_detail(&project, tx));
        rt.frame(0.0);
        assert!(rt.find("discover-detail").is_some());
        let overflow = rt
            .elements()
            .into_iter()
            .find(|e| e.rect[0] + e.rect[2] > width + 0.5)
            .map(|e| (e.key.unwrap_or_default(), e.rect));
        assert!(
            overflow.is_none(),
            "Discover detail overflows at width {width}: {overflow:?}"
        );
    }
}

#[test]
fn discover_defaults_to_list_view() {
    let mut rt = runtime();
    rt.update(|s, _| {
        s.nav = Nav::Discover;
        s.selected_instance = "fabric-cobblemon".into();
    });
    rt.frame(0.0);
    assert_eq!(
        rt.state.discovery_view,
        crate::state::DiscoveryViewMode::List
    );
    assert!(rt.find("discover-list").is_some());
    assert!(rt.find("discover-skeleton-card-0").is_none());
}

#[test]
fn home_resource_browser_lists_categories_and_deletes_files() {
    let root = temp_dir("less-launcher-home-resources");
    let write = |relative: &str, data: &[u8]| {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, data).unwrap();
    };
    write("instances/fabric-cobblemon/mods/sodium.jar", b"123456");
    write("instances/fabric-cobblemon/mods/create.jar", b"1234");
    write("instances/fabric-cobblemon/resourcepacks/faithful.zip", b"12345678");
    let mut rt = runtime();
    rt.update(|s, _| {
        s.launch_data_root = Some(root.clone());
        s.selected_instance = "fabric-cobblemon".into();
        s.nav = Nav::Home;
    });
    rt.frame(0.0);
    assert!(rt.find("home-resources").is_some());
    assert!(rt.find("home-resources-tab-mod").is_some());
    assert!(rt.find("home-resources-tab-resourcepack").is_some());
    assert!(rt.find("home-resource-mod-sodium.jar").is_some());
    assert!(rt.find("home-resource-mod-create.jar").is_some());

    click(&mut rt, "home-resources-tab-resourcepack");
    assert_eq!(
        rt.state.home_resources_type,
        less_discovery::ResourceType::Resourcepack
    );
    assert!(rt.find("home-resource-resourcepack-faithful.zip").is_some());
    assert!(rt.find("home-resource-mod-sodium.jar").is_none());

    click(&mut rt, "home-resource-delete-resourcepack-faithful.zip");
    assert!(!root
        .join("instances/fabric-cobblemon/resourcepacks/faithful.zip")
        .exists());
    assert!(rt.find("home-resource-resourcepack-faithful.zip").is_none());

    click(&mut rt, "home-resources-tab-mod");
    click(&mut rt, "home-resource-delete-mod-sodium.jar");
    assert!(!root
        .join("instances/fabric-cobblemon/mods/sodium.jar")
        .exists());
    assert!(
        root.join("instances/fabric-cobblemon/mods/create.jar")
            .exists()
    );
    assert!(rt.find("home-resource-mod-sodium.jar").is_none());
    assert!(rt.find("home-resource-mod-create.jar").is_some());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn discover_detail_uses_9_3_grid_on_wide_windows() {
    let mut rt = runtime();
    rt.update(|s, _| {
        s.nav = Nav::Discover;
        s.selected_instance = "fabric-cobblemon".into();
    });
    rt.frame(0.0);
    let project = rt.state.discovery_results[0].clone();
    rt.update(|s, tx| s.open_discovery_detail(&project, tx));
    rt.frame(0.0);
    let hero = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("discover-detail-hero"))
        .map(|e| e.rect)
        .unwrap();
    let info = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("discover-detail-information"))
        .map(|e| e.rect)
        .unwrap();
    let banner = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("discover-gallery-banner"))
        .map(|e| e.rect)
        .unwrap();
    assert!(
        ((banner[2] / banner[3]) - 16.0 / 9.0).abs() < 0.05,
        "gallery preview should use 16:9 aspect, got {:?}",
        banner
    );
    assert!(
        (banner[2] - hero[2]).abs() < 1.0,
        "gallery preview should fill hero width: banner={banner:?} hero={hero:?}"
    );
    assert!(info[0] > hero[0] + hero[2], "info card must sit right of preview");
    let ratio = hero[2] / info[2];
    assert!(
        (ratio - 3.0).abs() < 0.05,
        "preview should be 9/12 and info 3/12, got ratio {ratio}"
    );

    let mut narrow = runtime_with_width(1040.0);
    narrow.update(|s, _| {
        s.nav = Nav::Discover;
        s.selected_instance = "fabric-cobblemon".into();
    });
    narrow.frame(0.0);
    let project = narrow.state.discovery_results[0].clone();
    narrow.update(|s, tx| s.open_discovery_detail(&project, tx));
    narrow.frame(0.0);
    let hero = narrow
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("discover-detail-hero"))
        .map(|e| e.rect)
        .unwrap();
    let info = narrow
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("discover-detail-information"))
        .map(|e| e.rect)
        .unwrap();
    assert!(
        info[1] > hero[1] + hero[3],
        "narrow layout should stack information below preview"
    );
}

#[test]
fn discover_existing_resource_file_shows_installed_and_uninstalls() {
    let root = temp_dir("less-launcher-discover-installed");
    let mods = root.join("instances/fabric-cobblemon/mods");
    std::fs::create_dir_all(&mods).unwrap();
    let sodium_file = mods.join("sodium-fabric-0.5.8.jar");
    std::fs::write(&sodium_file, b"jar").unwrap();
    std::fs::write(mods.join("create-1.0.jar"), b"jar").unwrap();

    let mut rt = runtime();
    rt.update(|s, _| {
        s.launch_data_root = Some(root.clone());
        s.nav = Nav::Discover;
        s.selected_instance = "fabric-cobblemon".into();
    });
    rt.frame(0.0);
    assert!(rt.state.discovery_is_installed("sodium"));
    assert!(rt.find("install-sodium").is_none());
    assert!(rt.find("discover-installed-actions-sodium").is_some());

    click(&mut rt, "discover-installed-actions-sodium");
    assert!(rt.find("discover-installed-menu-sodium").is_some());
    assert!(rt.find("discover-website-sodium").is_some());
    assert!(rt.find("discover-uninstall-sodium").is_some());
    click(&mut rt, "discover-website-sodium");
    assert_eq!(
        rt.take_url_requests(),
        vec!["https://modrinth.com/mod/sodium".to_string()]
    );
    assert!(rt.find("discover-installed-menu-sodium").is_none());
    click(&mut rt, "discover-installed-actions-sodium");
    click(&mut rt, "discover-uninstall-sodium");
    assert!(!sodium_file.exists());
    assert!(mods.join("create-1.0.jar").exists());
    assert!(!rt.state.discovery_is_installed("sodium"));
    assert!(rt.find("discover-installed-menu-sodium").is_none());
    assert!(rt.find("install-sodium").is_some());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn discover_detail_back_gesture_and_mouse_back_return_to_results() {
    let open_detail = || {
        let mut rt = runtime();
        rt.update(|s, _| {
            s.nav = Nav::Discover;
            s.selected_instance = "fabric-cobblemon".into();
        });
        rt.frame(0.0);
        let project = rt.state.discovery_results[0].clone();
        rt.update(|s, tx| s.open_discovery_detail(&project, tx));
        rt.frame(0.0);
        assert!(rt.find("discover-detail").is_some());
        rt
    };

    let mut rt = open_detail();
    rt.button_down(400.0, 300.0, rune::PointerButton::Back);
    rt.button_up(400.0, 300.0, rune::PointerButton::Back);
    rt.frame(0.0);
    assert!(rt.state.discovery_detail.is_none());
    assert!(rt.find("discover-detail").is_none());
    assert!(rt.find("discover-toolbar").is_some());

    let mut gesture_rt = open_detail();
    assert!(gesture_rt.back_gesture(rune::BackGestureEvent::Started {
        touch_y: 200.0,
        edge: rune::BackSwipeEdge::Left,
    }));
    assert!(gesture_rt.back_gesture(rune::BackGestureEvent::Committed));
    gesture_rt.frame(0.0);
    assert!(gesture_rt.state.discovery_detail.is_none());
    assert!(gesture_rt.find("discover-toolbar").is_some());
}
