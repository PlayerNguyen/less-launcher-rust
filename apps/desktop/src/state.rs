//! Application state, actions and timer polling.

mod account_menu;
mod discovery;
mod home_resources;
mod instance_actions;
mod instance_delete;
mod instance_edit;
mod java;
mod launch;
mod playtime;
mod profile;
mod scene_edit;
mod scene_update;
mod scenes;
mod settings;
mod sidebar;
mod update;
mod wizard;

pub use discovery::{
    DiscoveryInstallJob, DiscoverySearchJob, DiscoveryViewMode, setup_image_cache,
};
pub use home_resources::InstanceResource;
pub use instance_edit::{EditErrorField, InstanceEditDraft};
#[cfg(test)]
pub(crate) use scene_update::sample_release_notes;
pub use scenes::apply_scene;
pub use settings::{GeneralSettingsSection, InstanceSettingsSection};
pub use update::{UpdateAvailableInfo, UpdateJob, UpdateJobKind, UpdateJobOutcome, UpdateStatus};
pub use wizard::{WizardErrorField, WizardManifestStatus, WizardPreview};

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use less_core::{
    Account, AccountKind, AppSettings, Instance, JavaProfile, LogEntry, LogFilter, LogLevel, Nav,
    ThemeId,
};
use less_discovery::{ResourceProject, ResourceProvider, ResourceSort, ResourceType};
use less_i18n::{self as i18n, Lang};
use less_launch::{LaunchEndpoints, LaunchSession, MicrosoftAuthConfig};
use rune::{TextEdit, Tx};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub id: u64,
    pub message: String,
    pub kind: ToastKind,
    pub expires_at: f64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dialog {
    None,
    CreateInstance,
    EditInstance(String),
    DeleteInstance(String),
    DeleteProfile(String),
    AddAccount,
    About,
    LogoutConfirm,
    ReleaseNotes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Default,
    Home,
    Onboarding,
    OnboardingError,
    ProfilePicker,
    EmptyHome,
    Instances,
    Discover,
    DiscoverMods,
    DiscoverList,
    DiscoverLoading,
    Accounts,
    Console,
    Settings,
    SettingsLanguageOpen,
    SettingsLight,
    SettingsOled,
    SettingsInstances,
    SettingsJava,
    SettingsUpdates,
    InstanceSettings,
    TitlebarUpdateAvailable,
    TitlebarUpdateDownloading,
    ReleaseNotesDialog,
    CreateDialog,
    CreateDialogSelect,
    CreateDialogLoading,
    CreateDialogOffline,
    CreateDialogError,
    AddAccountDialog,
    Launching,
    Running,
    MenuOpen,
    EmptyConsole,
    CompactSidebar,
    EditDialog,
    EditDialogAdvanced,
    EditDialogError,
    DeleteDialog,
    DeleteProfileDialog,
    InstanceActionsMenu,
    AccountMenu,
    AboutDialog,
    LogoutDialog,
}

/// Number of resources shown on each Discovery page.
pub const DISCOVERY_PAGE_SIZE: u32 = less_discovery::DEFAULT_PAGE_SIZE;

/// Background Minecraft version manifest fetch tracked by the UI state.
pub struct ManifestJob {
    /// Completed result (`Ok(release versions newest first)` or error message).
    pub result: Arc<Mutex<Option<std::result::Result<Vec<String>, String>>>>,
}

/// Background JRE download job tracked by the UI state.
pub struct JavaDownloadJob {
    /// Java profile index that receives the downloaded runtime.
    pub target: usize,
    /// Java major version being downloaded.
    pub major: u32,
    /// Completed result (`Ok(executable path)` or error message), filled by the worker thread.
    pub result: Arc<Mutex<Option<std::result::Result<PathBuf, String>>>>,
    /// Set to `true` to abort the worker download/extraction.
    pub cancel: Arc<AtomicBool>,
    /// Final install directory of the downloaded runtime (removed when cancelled).
    pub install_dir: PathBuf,
}

pub struct LessState {
    pub lang: Lang,
    pub lang_select_open: bool,
    pub theme: ThemeId,
    pub theme_select_open: bool,
    pub onboarded: bool,
    pub onboarding_error: Option<String>,
    pub nav: Nav,
    pub sidebar_compact: bool,
    /// Instances owned by the active profile.
    pub instances: Vec<Instance>,
    /// Id of the active profile's selected instance, or empty when it has none.
    pub selected_instance: String,
    /// Instances owned by each profile/account, keyed by account id.
    pub profile_instances: HashMap<String, Vec<Instance>>,
    /// Selected instance id for each profile/account, keyed by account id.
    pub profile_selected_instances: HashMap<String, String>,
    /// Resource category selected in the Play view's instance resource browser.
    pub home_resources_type: ResourceType,
    /// Whether Discovery uses the real Modrinth API instead of the demo catalogue.
    pub real_discovery: bool,
    /// Optional Modrinth API base override for tests and mirrors.
    pub discovery_api_base: Option<String>,
    pub discovery_provider: ResourceProvider,
    pub discovery_type: ResourceType,
    pub discovery_sort: ResourceSort,
    pub discovery_view: DiscoveryViewMode,
    /// Shared image cache used by Discovery cards and icons.
    pub image_cache: Option<rune::ImageCache>,
    pub discovery_query: TextEdit,
    pub discovery_page: u32,
    pub discovery_total_hits: u32,
    pub discovery_results: Vec<ResourceProject>,
    /// Resource shown in the Discovery detail view, when open.
    pub discovery_detail: Option<ResourceProject>,
    /// Active gallery image index in the Discovery detail view.
    pub discovery_detail_image: usize,
    pub discovery_loaded: bool,
    pub discovery_error: Option<String>,
    pub discovery_provider_open: bool,
    pub discovery_sort_open: bool,
    pub discovery_job: Option<DiscoverySearchJob>,
    pub discovery_install_jobs: Vec<DiscoveryInstallJob>,
    /// `instance_id:project_id` keys installed during this session.
    pub discovery_installed: Vec<String>,
    /// Project id whose installed-resource action dropdown is open.
    pub discovery_installed_menu: Option<String>,
    pub(crate) discovery_applied_query: String,
    pub(crate) discovery_query_pending_since: Option<f64>,
    pub(crate) discovery_context: Option<discovery::DiscoveryContext>,
    pub accounts: Vec<Account>,
    pub active_account: usize,
    /// Settings owned by each profile/account, keyed by account id.
    pub profile_settings: HashMap<String, AppSettings>,
    /// Persistent profile store; `None` for in-memory/demo/test states.
    pub profile_store: Option<less_profile::ProfileStore>,
    /// Persistent global launcher config store; `None` for in-memory/demo/test states.
    pub config_store: Option<less_config::ConfigStore>,
    /// Launcher-wide config (language, update preferences).
    pub app_config: less_config::LauncherConfig,
    /// Auto-update state shown in the titlebar and settings.
    pub update_status: UpdateStatus,
    /// Active background update job, if any.
    pub update_job: Option<UpdateJob>,
    /// Optional GitHub API base override for tests and mirrors.
    pub update_api_base: Option<String>,
    /// Whether update jobs use the real network/apply flow.
    pub real_update: bool,
    /// Whether this build may install updates (production builds only).
    pub update_production: bool,
    /// Optional explicit target override for tests.
    pub update_target: Option<less_update::UpdateTarget>,
    /// Version compared against GitHub releases.
    pub app_version: String,
    /// Release notes shown in the post-update popup.
    pub release_notes_popup: Option<less_update::ReleaseNotes>,
    /// Selected section in General settings.
    pub general_settings_section: GeneralSettingsSection,
    /// Selected section in Instance settings.
    pub instance_settings_section: InstanceSettingsSection,
    /// View to return to from Instance settings.
    pub instance_settings_return: Nav,
    /// Active background JRE download, if any.
    pub java_download: Option<JavaDownloadJob>,
    /// Release versions loaded from the Minecraft version manifest, newest first.
    pub wizard_versions: Option<Vec<String>>,
    /// Active background version manifest fetch, if any.
    pub wizard_manifest_job: Option<ManifestJob>,
    /// Error from the last failed version manifest fetch, if any.
    pub wizard_manifest_error: Option<String>,
    /// Whether opening the instance wizard should fetch the Mojang version manifest.
    pub auto_fetch_manifest: bool,
    /// Argument id of the currently open wizard select dropdown, if any.
    pub wizard_select_open: Option<String>,
    pub logs: Vec<LogEntry>,
    pub log_filter: LogFilter,
    /// Incremented when the log buffer is cleared so virtualized rows rekey.
    pub log_epoch: u64,
    pub instance_query: TextEdit,
    pub java_name: TextEdit,
    pub java_path: TextEdit,
    pub jvm_args: TextEdit,
    /// Java runtime profiles of the active player profile.
    pub java_profiles: Vec<JavaProfile>,
    /// Index of the active Java profile used for launches.
    pub active_java_profile: usize,
    /// Index of the Java profile whose popup is open, if any.
    pub java_dialog: Option<usize>,
    pub res_width: TextEdit,
    pub res_height: TextEdit,
    /// Default game window width for new profiles (General settings).
    pub default_width: TextEdit,
    /// Default game window height for new profiles (General settings).
    pub default_height: TextEdit,
    /// Default Java executable path for new profiles (General settings).
    pub default_java_path: TextEdit,
    /// Default JVM arguments for new profiles (General settings).
    pub default_jvm_args: TextEdit,
    pub auto_console: bool,
    /// Whether cached game files are re-hashed on every launch (profile setting, default off).
    pub verify_every_launch: bool,
    pub launch: LaunchSession,
    /// Instance id whose playtime is currently being accumulated, if any.
    pub playing_instance: Option<String>,
    /// Instance id associated with the current or most recent launch attempt.
    pub launch_instance_id: Option<String>,
    /// Playtime in hours at the start of the active play session.
    pub play_start_hours: f64,
    /// Elapsed seconds accumulated during the active play session.
    pub play_elapsed_secs: f64,
    /// Seconds accumulated since the last periodic playtime profile save.
    pub play_unsaved_secs: f64,
    /// Launcher clock value at the previous playtime sample.
    pub play_last_tick: f64,
    /// When true the play button uses the real manifest-driven launch worker.
    /// Demo/test states keep the deterministic simulated flow unless explicitly enabled.
    pub real_launch: bool,
    /// Configurable endpoints for mirrors and tests.
    pub launch_endpoints: LaunchEndpoints,
    /// Microsoft OAuth settings for device-code sign-in.
    pub launch_microsoft: MicrosoftAuthConfig,
    /// Optional AppData root override for real launches (tests/dev).
    pub launch_data_root: Option<PathBuf>,
    pub clock: f64,
    pub toast_seq: u64,
    pub toasts: Vec<Toast>,
    pub instance_menu_open: bool,
    pub dialog: Dialog,
    pub dialog_error: Option<String>,
    /// Field that owns the current inline validation error in the create-instance wizard.
    pub wizard_error_field: Option<WizardErrorField>,
    /// Selected instance provider id inside the instance-creation wizard.
    pub wizard_provider: String,
    /// Current wizard argument values, keyed by provider argument id.
    pub wizard_values: HashMap<String, TextEdit>,
    pub draft_username: TextEdit,
    pub draft_account_kind: AccountKind,
    /// Draft values while the edit-instance dialog is open.
    pub instance_edit: Option<InstanceEditDraft>,
    /// Field that owns the current inline validation error in the edit-instance dialog.
    pub edit_error_field: Option<EditErrorField>,
    /// Whether the delete-instance dialog should also remove the instance folder.
    pub delete_instance_remove_files: bool,
    /// Id of the instance whose actions dropdown is open, if any.
    pub instance_actions_menu: Option<String>,
    /// Element key the actions dropdown is anchored to.
    pub instance_actions_anchor: String,
    /// Id of the onboarding profile whose actions dropdown is open, if any.
    pub onboarding_profile_menu: Option<String>,
    /// Whether the sidebar account menu dropdown is open.
    pub sidebar_account_menu_open: bool,
    pub next_instance_seq: u32,
    pub next_account_seq: u32,
}

impl Default for LessState {
    /// Creates a default state initialized from default app settings and seed data.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A new `LessState` populated with default settings, Java profiles, seeded logs and modpacks, and the Home view selected.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let state = LessState::default();
    /// assert_eq!(state.nav, less_core::Nav::Home);
    /// ```
    fn default() -> Self {
        let defaults = AppSettings::default();
        let mut java_name = TextEdit::default();
        java_name.replace_text(
            defaults
                .java_profiles
                .first()
                .map(|profile| profile.name.as_str())
                .unwrap_or("Java"),
        );
        let mut java_path = TextEdit::default();
        java_path.replace_text(defaults.java_path.as_deref().unwrap_or(""));
        let mut jvm_args = TextEdit::default();
        jvm_args.replace_text(&defaults.jvm_args);
        let mut res_width = TextEdit::default();
        res_width.replace_text(&defaults.width.to_string());
        let mut res_height = TextEdit::default();
        res_height.replace_text(&defaults.height.to_string());
        let app_config = less_config::LauncherConfig::from_settings(&defaults);
        let mut default_width = TextEdit::default();
        default_width.replace_text(&app_config.width.to_string());
        let mut default_height = TextEdit::default();
        default_height.replace_text(&app_config.height.to_string());
        let mut default_java_path = TextEdit::default();
        default_java_path.replace_text(app_config.java_path.as_deref().unwrap_or(""));
        let mut default_jvm_args = TextEdit::default();
        default_jvm_args.replace_text(&app_config.jvm_args);
        let lang = Lang::from_code(&defaults.language).unwrap_or(Lang::En);
        let theme = defaults.theme;
        let java_profiles = defaults.java_profiles.clone();
        let active_java_profile = defaults
            .active_java_profile
            .as_deref()
            .and_then(|id| java_profiles.iter().position(|profile| profile.id == id))
            .unwrap_or(0);
        LessState {
            lang,
            lang_select_open: false,
            theme,
            theme_select_open: false,
            onboarded: false,
            onboarding_error: None,
            nav: Nav::Home,
            sidebar_compact: false,
            instances: Vec::new(),
            selected_instance: String::new(),
            profile_instances: HashMap::new(),
            profile_selected_instances: HashMap::new(),
            home_resources_type: ResourceType::Mod,
            real_discovery: false,
            discovery_api_base: None,
            discovery_provider: ResourceProvider::Modrinth,
            discovery_type: ResourceType::Mod,
            discovery_sort: ResourceSort::Relevance,
            discovery_view: DiscoveryViewMode::List,
            image_cache: None,
            discovery_query: TextEdit::default(),
            discovery_page: 1,
            discovery_total_hits: 0,
            discovery_results: Vec::new(),
            discovery_detail: None,
            discovery_detail_image: 0,
            discovery_loaded: false,
            discovery_error: None,
            discovery_provider_open: false,
            discovery_sort_open: false,
            discovery_job: None,
            discovery_install_jobs: Vec::new(),
            discovery_installed: Vec::new(),
            discovery_installed_menu: None,
            discovery_applied_query: String::new(),
            discovery_query_pending_since: None,
            discovery_context: None,
            accounts: Vec::new(),
            active_account: 0,
            profile_settings: HashMap::new(),
            profile_store: None,
            config_store: None,
            app_config,
            update_status: UpdateStatus::Idle,
            update_job: None,
            update_api_base: None,
            real_update: false,
            update_production: false,
            update_target: None,
            app_version: less_version::version().to_string(),
            release_notes_popup: None,
            general_settings_section: GeneralSettingsSection::default(),
            instance_settings_section: InstanceSettingsSection::default(),
            instance_settings_return: Nav::Home,
            java_download: None,
            wizard_versions: None,
            wizard_manifest_job: None,
            wizard_manifest_error: None,
            auto_fetch_manifest: false,
            wizard_select_open: None,
            logs: less_core::seed_logs(),
            log_filter: LogFilter::All,
            log_epoch: 0,
            instance_query: TextEdit::default(),
            java_name,
            java_path,
            jvm_args,
            java_profiles,
            active_java_profile,
            java_dialog: None,
            res_width,
            res_height,
            default_width,
            default_height,
            default_java_path,
            default_jvm_args,
            auto_console: defaults.auto_open_console,
            verify_every_launch: defaults.verify_every_launch,
            launch: LaunchSession::new(),
            playing_instance: None,
            launch_instance_id: None,
            play_start_hours: 0.0,
            play_elapsed_secs: 0.0,
            play_unsaved_secs: 0.0,
            play_last_tick: 0.0,
            real_launch: false,
            launch_endpoints: LaunchEndpoints::default(),
            launch_microsoft: MicrosoftAuthConfig::default(),
            launch_data_root: None,
            clock: 0.0,
            toast_seq: 0,
            toasts: Vec::new(),
            instance_menu_open: false,
            dialog: Dialog::None,
            dialog_error: None,
            wizard_error_field: None,
            wizard_provider: String::new(),
            wizard_values: HashMap::new(),
            draft_username: TextEdit::default(),
            draft_account_kind: AccountKind::Offline,
            instance_edit: None,
            edit_error_field: None,
            delete_instance_remove_files: false,
            instance_actions_menu: None,
            instance_actions_anchor: String::new(),
            onboarding_profile_menu: None,
            sidebar_account_menu_open: false,
            next_instance_seq: 1,
            next_account_seq: 1,
        }
    }
}

/// State used by demo scenes and tests: already onboarded with the sample accounts.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A `LessState` with demo profiles, accounts, instances and settings seeded for scenes and tests.
///
/// # Examples
///
/// ```rust,ignore
/// let state = demo_state();
/// assert!(!state.accounts.is_empty());
/// ```
pub fn demo_state() -> LessState {
    let mut state = LessState::default();
    state.ensure_demo_profile();
    state
}

/// Builds state from persisted profile data; existing profiles skip onboarding.
///
/// # Arguments
///
/// * `data` - Persisted profile data containing accounts, profiles, settings and instances.
///
/// # Returns
///
/// A `LessState` populated from `data` with the real launch flow enabled.
///
/// # Examples
///
/// ```rust,ignore
/// let state = state_from_profile_data(&profile_data);
/// assert!(state.onboarded || state.accounts.is_empty());
/// ```
pub fn state_from_profile_data(data: &less_profile::ProfileData) -> LessState {
    let mut state = LessState::default();
    state.apply_profile_data(data);
    state.real_launch = true;
    state
}

/// Loads `profile.json` from app data and builds the initial state.
///
/// When saved profiles exist the app starts onboarded on the main screen; otherwise the
/// onboarding flow is shown. The returned state keeps the store so later profile changes persist.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A `LessState` loaded from the app data directory with profile/config stores attached, or a default onboarding state with an error message when loading fails.
///
/// # Examples
///
/// ```rust,ignore
/// let state = load_persisted_state();
/// assert!(state.real_launch);
/// ```
pub fn load_persisted_state() -> LessState {
    match less_profile::ensure_app_profile() {
        Ok((store, data)) => {
            let mut state = state_from_profile_data(&data);
            state.profile_store = Some(store);
            state.auto_fetch_manifest = true;
            state.real_launch = true;
            state.real_update = true;
            state.real_discovery = true;
            state.update_production = less_version::build_env() == "production";
            state.app_version = less_version::version().to_string();
            match less_config::ensure_app_config() {
                Ok((config_store, config)) => {
                    state.apply_app_config(config_store, config);
                }
                Err(err) => {
                    eprintln!("[LessLauncher] Could not load config: {err}");
                }
            }
            state.cleanup_update_backups();
            state
        }
        Err(err) => {
            eprintln!("[LessLauncher] Could not load profile: {err}");
            let mut state = LessState::default();
            state.real_launch = true;
            let message = format!("Cannot access LessLauncher app data directory: {err}");
            state.onboarding_error = Some(message.clone());
            state.add_log(LogLevel::Error, format!("[Launcher] {message}"));
            state
        }
    }
}

impl LessState {
    /// Finds the index of the currently selected instance in the active instance list.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `Some(index)` when `selected_instance` matches an instance id, otherwise `None`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// if let Some(index) = state.selected_index() {
    ///     println!("selected: {}", state.instances[index].name);
    /// }
    /// ```
    pub fn selected_index(&self) -> Option<usize> {
        self.instances
            .iter()
            .position(|instance| instance.id == self.selected_instance)
    }

    /// Returns a shared reference to the currently selected instance, if any.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `Some(&Instance)` for the selected instance, or `None` when no instance is selected or it is missing.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let name = state.selected_instance().map(|instance| instance.name.clone());
    /// ```
    pub fn selected_instance(&self) -> Option<&Instance> {
        self.selected_index()
            .and_then(|index| self.instances.get(index))
    }

    /// Returns a mutable reference to the currently selected instance, if any.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `Some(&mut Instance)` for the selected instance, or `None` when no instance is selected or it is missing.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// if let Some(instance) = state.selected_instance_mut() {
    ///     instance.name = "Renamed".to_string();
    /// }
    /// ```
    pub fn selected_instance_mut(&mut self) -> Option<&mut Instance> {
        let index = self.selected_index()?;
        self.instances.get_mut(index)
    }

    /// Returns the active account, clamping the active index to the available accounts.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A shared reference to the active `Account`; panics if the account list is empty.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let account = state.active_account();
    /// println!("Active profile: {}", account.username);
    /// ```
    pub fn active_account(&self) -> &Account {
        &self.accounts[self
            .active_account
            .min(self.accounts.len().saturating_sub(1))]
    }

    /// Formats the simulated launcher clock as `HH:MM:SS`.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A string containing the current simulated time starting at 17:01:02 plus elapsed `clock` seconds.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let label = state.clock_label();
    /// assert_eq!(label.len(), 8);
    /// ```
    pub fn clock_label(&self) -> String {
        let base = 17 * 3600 + 1 * 60 + 2;
        let total = base + self.clock.max(0.0) as u64;
        format!(
            "{:02}:{:02}:{:02}",
            (total / 3600) % 24,
            (total / 60) % 60,
            total % 60
        )
    }

    /// Appends a log entry stamped with the current simulated clock label.
    ///
    /// # Arguments
    ///
    /// * `level` - Severity of the log entry.
    /// * `message` - Log message text, converted into a `String`.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the entry is pushed to `self.logs`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.add_log(LogLevel::Info, "Launcher started");
    /// ```
    pub fn add_log(&mut self, level: LogLevel, message: impl Into<String>) {
        let time = self.clock_label();
        self.logs.push(LogEntry {
            level,
            time,
            message: message.into(),
        });
    }

    /// Shows a transient toast notification and trims the queue to the five newest toasts.
    ///
    /// # Arguments
    ///
    /// * `message` - Toast message text, converted into a `String`.
    /// * `kind` - Visual style of the toast (`Info`, `Success`, or `Warning`).
    ///
    /// # Returns
    ///
    /// Nothing is returned; the toast is added to `self.toasts` with an expiry of 2.6 simulated seconds.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.toast("Instance saved", ToastKind::Success);
    /// ```
    pub fn toast(&mut self, message: impl Into<String>, kind: ToastKind) {
        self.toast_seq = self.toast_seq.wrapping_add(1);
        let id = self.toast_seq;
        let toast = Toast {
            id,
            message: message.into(),
            kind,
            expires_at: self.clock + 2.6,
        };
        self.toasts.push(toast);
        if self.toasts.len() > 5 {
            let excess = self.toasts.len() - 5;
            self.toasts.drain(0..excess);
        }
    }

    /// Registers wake-up times on the rune transaction for active launcher work and toasts.
    ///
    /// # Arguments
    ///
    /// * `tx` - Rune transaction used to schedule timer wake-ups.
    ///
    /// # Returns
    ///
    /// Nothing is returned; wake-up requests are recorded on `tx` for launch steps, toast expiry, background jobs, and update checks.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.arm_timers(&mut tx);
    /// ```
    pub fn arm_timers(&self, tx: &mut Tx) {
        if let Some(due) = self.launch.next_due() {
            tx.wake_at(due);
        }
        if let Some(expiry) = self.toasts.iter().map(|t| t.expires_at).reduce(f64::min) {
            tx.wake_at(expiry);
        }
        if self.launch.is_active()
            || !self.toasts.is_empty()
            || self.java_download.is_some()
            || self.wizard_manifest_job.is_some()
            || self.update_job.is_some()
            || self.discovery_job.is_some()
            || !self.discovery_install_jobs.is_empty()
            || self.discovery_query_pending_since.is_some()
        {
            let delay = if self.launch.is_active() && !self.launch.phase().is_running() {
                Duration::from_millis(80)
            } else {
                Duration::from_millis(100)
            };
            tx.wake_after(delay);
        }
        if let Some(remaining) = self.update_check_delay_secs() {
            tx.wake_after(Duration::from_secs(remaining.clamp(1, 3600)));
        }
    }

    /// Switches the active navigation view and closes any open dropdown menus.
    ///
    /// # Arguments
    ///
    /// * `nav` - Destination navigation destination to show.
    ///
    /// # Returns
    ///
    /// Nothing is returned; `nav` and the dropdown/menu flags are updated.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.switch_view(Nav::Settings);
    /// assert_eq!(state.nav, Nav::Settings);
    /// ```
    pub fn switch_view(&mut self, nav: Nav) {
        self.nav = nav;
        self.discovery_detail = None;
        self.discovery_installed_menu = None;
        self.instance_menu_open = false;
        self.instance_actions_menu = None;
        self.sidebar_account_menu_open = false;
    }

    /// Selects the instance with `id`, closing open menus and re-arming timers.
    ///
    /// # Arguments
    ///
    /// * `id` - Instance id to select; ignored when no matching instance exists.
    /// * `tx` - Rune transaction used to schedule timer wake-ups after selection changes.
    ///
    /// # Returns
    ///
    /// Nothing is returned; `selected_instance` is updated and menu state is cleared when the instance exists.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.select_instance("instance-1", &mut tx);
    /// ```
    pub fn select_instance(&mut self, id: &str, tx: &mut Tx) {
        let Some(inst) = self.instances.iter().find(|i| i.id == id) else {
            return;
        };
        self.selected_instance = inst.id.clone();
        self.discovery_detail = None;
        self.discovery_installed_menu = None;
        self.instance_menu_open = false;
        self.instance_actions_menu = None;
        self.sidebar_account_menu_open = false;
        self.arm_timers(tx);
    }

    /// Toggles the instance dropdown menu flag.
    ///
    /// # Arguments
    ///
    /// * `tx` - Rune transaction reserved for future timer updates; currently unused.
    ///
    /// # Returns
    ///
    /// Nothing is returned; `instance_menu_open` is inverted.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.toggle_instance_menu(&mut tx);
    /// ```
    pub fn toggle_instance_menu(&mut self, tx: &mut Tx) {
        self.instance_menu_open = !self.instance_menu_open;
        let _ = tx;
    }

    /// Clears the log buffer and bumps the log epoch so virtualized rows rekey.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; `logs` is emptied and `log_epoch` is incremented with wrapping.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.clear_logs();
    /// assert!(state.logs.is_empty());
    /// ```
    pub fn clear_logs(&mut self) {
        self.logs.clear();
        self.log_epoch = self.log_epoch.wrapping_add(1);
    }

    /// Iterates over log entries accepted by the active log filter.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A lazy iterator yielding references to log entries whose level matches `self.log_filter`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let count = state.visible_logs().count();
    /// ```
    pub fn visible_logs(&self) -> impl Iterator<Item = &LogEntry> {
        self.logs
            .iter()
            .filter(|l| self.log_filter.accepts(l.level))
    }

    /// Filters active instances by the current search query across name, loader, and version.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A vector of references to instances matching `instance_query` (case-insensitive); all instances are returned when the query is blank.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let matches = state.filtered_instances();
    /// ```
    pub fn filtered_instances(&self) -> Vec<&Instance> {
        let needle = self.instance_query.text.trim().to_lowercase();
        self.instances
            .iter()
            .filter(|i| {
                needle.is_empty()
                    || i.name.to_lowercase().contains(&needle)
                    || i.loader.label().to_lowercase().contains(&needle)
                    || i.version.to_lowercase().contains(&needle)
            })
            .collect()
    }

    /// Returns localized seed news items for the current language.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A vector of `NewsItem` entries generated from the seed data for `self.lang`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let items = state.news();
    /// ```
    pub fn news(&self) -> Vec<less_core::NewsItem> {
        i18n::seed_news(self.lang)
    }

}

/// Refreshes localized display fields of instances from matching localized seed instances.
///
/// # Arguments
///
/// * `instances` - Mutable instances whose name and description fields are updated.
/// * `localized` - Localized seed instances matched by id.
///
/// # Returns
///
/// Nothing is returned; matching entries in `instances` are updated in place.
///
/// # Examples
///
/// ```rust,ignore
/// refresh_seed_instances(&mut state.instances, &seed_instances);
/// ```
fn refresh_seed_instances(instances: &mut [Instance], localized: &[Instance]) {
    for instance in instances {
        if let Some(seed) = localized.iter().find(|seed| seed.id == instance.id) {
            instance.name = seed.name.clone();
            instance.description = seed.description.clone();
        }
    }
}

/// Takes a completed background job result from its shared slot, if any.
///
/// # Arguments
///
/// * `slot` - Shared mutex-protected result slot filled by a background worker thread.
///
/// # Returns
///
/// `Some(result)` with the worker's `Result<T, String>` when present, or `None` when no result has been stored.
///
/// # Examples
///
/// ```rust,ignore
/// let slot = Arc::new(Mutex::new(Some(Ok(42))));
/// assert_eq!(take_worker_result(&slot), Some(Ok(42)));
/// ```
pub(super) fn take_worker_result<T>(
    slot: &Arc<Mutex<Option<std::result::Result<T, String>>>>,
) -> Option<std::result::Result<T, String>> {
    let mut guard = match slot.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    guard.take()
}

/// Called at the start of every frame. Returns true only when visible state changed.
///
/// # Arguments
///
/// * `s` - Mutable application state to update for the current frame.
/// * `t` - Current frame time in seconds used for the clock and launch polling.
/// * `tx` - Rune transaction used to schedule wake-ups for timers and background work.
///
/// # Returns
///
/// `true` when background job completions, launch updates, or expiring toasts changed visible state, otherwise `false`.
///
/// # Examples
///
/// ```rust,ignore
/// let changed = poll(&mut state, 12.5, &mut tx);
/// if changed {
///     render(&state);
/// }
/// ```
pub fn poll(s: &mut LessState, t: f64, tx: &mut Tx) -> bool {
    s.clock = t;
    s.sync_general_config();
    let mut dirty = false;
    if s.poll_java_download() {
        dirty = true;
    }
    if s.poll_manifest_fetch() {
        dirty = true;
    }
    if s.poll_update(tx) {
        dirty = true;
    }
    if s.poll_discovery(tx) {
        dirty = true;
    }
    let updates = s.launch.poll(t);
    if !updates.is_empty() {
        for update in updates {
            s.apply_update(update);
        }
        dirty = true;
    }
    if s.tick_playtime(t) {
        dirty = true;
    }
    let before = s.toasts.len();
    s.toasts.retain(|toast| toast.expires_at > t);
    if s.toasts.len() != before {
        dirty = true;
    }
    s.arm_timers(tx);
    dirty
}
