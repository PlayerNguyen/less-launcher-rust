//! Less Launcher desktop application (Rune UI).

pub mod components;
pub mod state;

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
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A `rune::Titlebar` configured with the title bar height, traffic light position, platform
/// control style and an owned frame.
///
/// # Examples
///
/// ```rust,ignore
/// let titlebar = titlebar();
/// ```
pub fn titlebar() -> rune::Titlebar {
    rune::Titlebar::new(TITLEBAR_HEIGHT)
        .traffic_lights(MAC_TRAFFIC_LIGHTS.0, MAC_TRAFFIC_LIGHTS.1)
        .controls(cfg!(target_os = "macos"))
        .own_frame(true)
}

/// Renders the root application view for the current state.
///
/// # Arguments
///
/// * `s` - Current launcher state.
/// * `cx` - Rune context used for callbacks, timers and effects.
///
/// # Returns
///
/// The root UI element for the entire launcher window.
///
/// # Examples
///
/// ```rust,ignore
/// let element = view(&state, &mut cx);
/// ```
pub fn view(s: &LessState, cx: &mut Cx<LessState>) -> El {
    components::view(s, cx)
}

pub const SCENES: &[(&str, fn(&mut LessState))] = &[
    ("default", |s| apply_scene(s, Scene::Default)),
    ("onboarding", |s| apply_scene(s, Scene::Onboarding)),
    ("onboarding-error", |s| {
        apply_scene(s, Scene::OnboardingError)
    }),
    ("profile-picker", |s| apply_scene(s, Scene::ProfilePicker)),
    ("home", |s| apply_scene(s, Scene::Home)),
    ("home-empty", |s| apply_scene(s, Scene::EmptyHome)),
    ("instances", |s| apply_scene(s, Scene::Instances)),
    ("discover", |s| apply_scene(s, Scene::Discover)),
    ("discover-mods", |s| apply_scene(s, Scene::DiscoverMods)),
    ("discover-list", |s| apply_scene(s, Scene::DiscoverList)),
    ("discover-loading", |s| {
        apply_scene(s, Scene::DiscoverLoading)
    }),
    ("accounts", |s| apply_scene(s, Scene::Accounts)),
    ("console", |s| apply_scene(s, Scene::Console)),
    ("settings", |s| apply_scene(s, Scene::Settings)),
    ("settings-language-select", |s| {
        apply_scene(s, Scene::SettingsLanguageOpen)
    }),
    ("settings-light", |s| apply_scene(s, Scene::SettingsLight)),
    ("settings-oled", |s| apply_scene(s, Scene::SettingsOled)),
    ("settings-instances", |s| {
        apply_scene(s, Scene::SettingsInstances)
    }),
    ("settings-java", |s| apply_scene(s, Scene::SettingsJava)),
    ("settings-updates", |s| {
        apply_scene(s, Scene::SettingsUpdates)
    }),
    ("instance-settings", |s| {
        apply_scene(s, Scene::InstanceSettings)
    }),
    ("titlebar-update-available", |s| {
        apply_scene(s, Scene::TitlebarUpdateAvailable)
    }),
    ("titlebar-update-downloading", |s| {
        apply_scene(s, Scene::TitlebarUpdateDownloading)
    }),
    ("release-notes-dialog", |s| {
        apply_scene(s, Scene::ReleaseNotesDialog)
    }),
    ("create-dialog", |s| apply_scene(s, Scene::CreateDialog)),
    ("create-dialog-select", |s| {
        apply_scene(s, Scene::CreateDialogSelect)
    }),
    ("create-dialog-loading", |s| {
        apply_scene(s, Scene::CreateDialogLoading)
    }),
    ("create-dialog-offline", |s| {
        apply_scene(s, Scene::CreateDialogOffline)
    }),
    ("create-dialog-error", |s| {
        apply_scene(s, Scene::CreateDialogError)
    }),
    ("add-account-dialog", |s| {
        apply_scene(s, Scene::AddAccountDialog)
    }),
    ("launching", |s| apply_scene(s, Scene::Launching)),
    ("launching-light", |s| {
        apply_scene(s, Scene::LaunchingLight)
    }),
    ("running", |s| apply_scene(s, Scene::Running)),
    ("running-light", |s| apply_scene(s, Scene::RunningLight)),
    ("menu-open", |s| apply_scene(s, Scene::MenuOpen)),
    ("empty-console", |s| apply_scene(s, Scene::EmptyConsole)),
    ("compact-sidebar", |s| apply_scene(s, Scene::CompactSidebar)),
    ("edit-dialog", |s| apply_scene(s, Scene::EditDialog)),
    ("edit-dialog-advanced", |s| {
        apply_scene(s, Scene::EditDialogAdvanced)
    }),
    ("edit-dialog-error", |s| {
        apply_scene(s, Scene::EditDialogError)
    }),
    ("delete-dialog", |s| apply_scene(s, Scene::DeleteDialog)),
    ("delete-dialog-light", |s| {
        apply_scene(s, Scene::DeleteDialogLight)
    }),
    ("instance-actions-menu", |s| {
        apply_scene(s, Scene::InstanceActionsMenu)
    }),
    ("account-menu", |s| apply_scene(s, Scene::AccountMenu)),
    ("about-dialog", |s| apply_scene(s, Scene::AboutDialog)),
    ("logout-dialog", |s| apply_scene(s, Scene::LogoutDialog)),
    ("delete-profile-dialog", |s| {
        apply_scene(s, Scene::DeleteProfileDialog)
    }),
];

/// Builds the Rune application specification for the launcher.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// An `AppSpec<LessState>` with the minimum size, snapshot scenes, state poller, default state
/// loader and root view configured.
///
/// # Examples
///
/// ```rust,ignore
/// let spec = app_spec();
/// ```
pub fn app_spec() -> AppSpec<LessState> {
    AppSpec {
        min_size: Some((1040.0, 700.0)),
        scenes: SCENES,
        setup: Some(state::setup_image_cache),
        poll: Some(state::poll),
        ..AppSpec::new("Less Launcher", (1360.0, 860.0), LessState::default, view)
    }
}

/// Ensures app data directories exist and launches the desktop application event loop.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// Nothing is returned; the function runs the Rune application until the window exits.
///
/// # Examples
///
/// ```rust,ignore
/// run();
/// ```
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
    rune::App::new(spec).titlebar(titlebar()).run();
}

#[cfg(test)]
mod test_lib;
