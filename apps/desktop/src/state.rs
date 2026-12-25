//! Application state, actions and timer polling.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use less_core::{
    Account, AccountKind, AppSettings, DEFAULT_RAM_GB, Instance, JavaProfile, LogEntry, LogFilter,
    LogLevel, Modpack, ModpackFilter, Nav, seed_accounts, seed_logs, validate_username,
};
use less_i18n::{self as i18n, Key, Lang};
use less_instance::{
    ARG_INSTANCE_NAME, InstanceProvider, InstanceWizard, VANILLA_PROVIDER_ID,
    VanillaMinecraftInstanceProvider, WizardValues,
};
use less_launch::{
    LaunchEndpoints, LaunchRequest, LaunchSession, LaunchUpdateKind, MicrosoftAuthConfig,
    auth_for_account,
};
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialog {
    None,
    CreateInstance,
    AddAccount,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Default,
    Home,
    Onboarding,
    OnboardingError,
    Instances,
    Discover,
    Accounts,
    Console,
    Settings,
    CreateDialog,
    CreateDialogSelect,
    AddAccountDialog,
    Launching,
    Running,
    MenuOpen,
    EmptyConsole,
    CompactSidebar,
}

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
    pub modpacks: Vec<Modpack>,
    pub installed_packs: Vec<String>,
    pub modpack_filter: ModpackFilter,
    pub modpack_query: TextEdit,
    pub accounts: Vec<Account>,
    pub active_account: usize,
    /// Settings owned by each profile/account, keyed by account id.
    pub profile_settings: HashMap<String, AppSettings>,
    /// Persistent profile store; `None` for in-memory/demo/test states.
    pub profile_store: Option<less_profile::ProfileStore>,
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
    pub auto_console: bool,
    /// Whether cached game files are re-hashed on every launch (profile setting, default off).
    pub verify_every_launch: bool,
    pub launch: LaunchSession,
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
    /// Selected instance provider id inside the instance-creation wizard.
    pub wizard_provider: String,
    /// Current wizard argument values, keyed by provider argument id.
    pub wizard_values: HashMap<String, TextEdit>,
    pub draft_username: TextEdit,
    pub draft_account_kind: AccountKind,
    pub next_instance_seq: u32,
    pub next_account_seq: u32,
}

impl Default for LessState {
    fn default() -> Self {
        let defaults = less_core::AppSettings::default();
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
        let lang = Lang::from_code(&defaults.language).unwrap_or(Lang::En);
        let java_profiles = defaults.java_profiles.clone();
        let active_java_profile = defaults
            .active_java_profile
            .as_deref()
            .and_then(|id| java_profiles.iter().position(|profile| profile.id == id))
            .unwrap_or(0);
        LessState {
            lang,
            lang_select_open: false,
            onboarded: false,
            onboarding_error: None,
            nav: Nav::Home,
            sidebar_compact: false,
            instances: Vec::new(),
            selected_instance: String::new(),
            profile_instances: HashMap::new(),
            profile_selected_instances: HashMap::new(),
            modpacks: i18n::seed_modpacks(lang),
            installed_packs: Vec::new(),
            modpack_filter: ModpackFilter::All,
            modpack_query: TextEdit::default(),
            accounts: Vec::new(),
            active_account: 0,
            profile_settings: HashMap::new(),
            profile_store: None,
            java_download: None,
            wizard_versions: None,
            wizard_manifest_job: None,
            wizard_manifest_error: None,
            auto_fetch_manifest: false,
            wizard_select_open: None,
            logs: seed_logs(),
            log_filter: LogFilter::All,
            instance_query: TextEdit::default(),
            java_name,
            java_path,
            jvm_args,
            java_profiles,
            active_java_profile,
            java_dialog: None,
            res_width,
            res_height,
            auto_console: defaults.auto_open_console,
            verify_every_launch: defaults.verify_every_launch,
            launch: LaunchSession::new(),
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
            wizard_provider: String::new(),
            wizard_values: HashMap::new(),
            draft_username: TextEdit::default(),
            draft_account_kind: AccountKind::Offline,
            next_instance_seq: 1,
            next_account_seq: 1,
        }
    }
}

/// State used by demo scenes and tests: already onboarded with the sample accounts.
pub fn demo_state() -> LessState {
    let mut state = LessState::default();
    state.ensure_demo_profile();
    state
}

/// Builds state from persisted profile data; existing profiles skip onboarding.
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
pub fn load_persisted_state() -> LessState {
    match less_profile::ensure_app_profile() {
        Ok((store, data)) => {
            let mut state = state_from_profile_data(&data);
            state.profile_store = Some(store);
            state.auto_fetch_manifest = true;
            state.real_launch = true;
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
    /// Applies persisted profile data to the in-memory accounts, settings and instances.
    pub fn apply_profile_data(&mut self, data: &less_profile::ProfileData) {
        self.accounts = data.profiles.iter().map(less_profile::Profile::to_account).collect();
        self.profile_settings = data
            .profiles
            .iter()
            .map(|profile| (profile.id.clone(), profile.settings.clone()))
            .collect();
        self.profile_instances = data
            .profiles
            .iter()
            .map(|profile| (profile.id.clone(), profile.instances.clone()))
            .collect();
        self.profile_selected_instances = data
            .profiles
            .iter()
            .map(|profile| {
                (
                    profile.id.clone(),
                    profile.selected_instance.clone().unwrap_or_default(),
                )
            })
            .collect();
        self.active_account = data
            .active
            .as_deref()
            .and_then(|id| self.accounts.iter().position(|account| account.id == id))
            .unwrap_or(0);
        self.onboarded = !self.accounts.is_empty();
        self.next_account_seq = self.accounts.len() as u32 + 1;
        if self.onboarded {
            self.load_active_instances();
            self.load_active_settings();
            self.next_instance_seq = self.instances.len() as u32 + 1;
            self.onboarding_error = None;
            self.nav = Nav::Home;
        } else {
            self.instances.clear();
            self.selected_instance.clear();
        }
    }

    /// Writes the current accounts, active profile, per-profile settings and per-profile
    /// instances back to `profile.json`.
    ///
    /// No-op for in-memory states without a profile store.
    pub fn persist_profiles(&mut self) {
        let Some(store) = self.profile_store.clone() else {
            return;
        };
        self.ensure_valid_selection();
        let existing = store.load().unwrap_or_default();
        let active_id = self
            .accounts
            .get(self.active_account)
            .map(|account| account.id.clone());
        let profiles = self
            .accounts
            .iter()
            .map(|account| {
                let mut profile = less_profile::Profile::from_account(account);
                profile.settings = self
                    .profile_settings
                    .get(&account.id)
                    .cloned()
                    .unwrap_or_default();
                let is_active = active_id.as_deref() == Some(account.id.as_str());
                profile.instances = if is_active {
                    self.instances.clone()
                } else {
                    self.profile_instances
                        .get(&account.id)
                        .cloned()
                        .unwrap_or_default()
                };
                let selected = if is_active {
                    self.selected_instance.clone()
                } else {
                    self.profile_selected_instances
                        .get(&account.id)
                        .cloned()
                        .unwrap_or_default()
                };
                profile.selected_instance =
                    (!selected.trim().is_empty()).then_some(selected);
                profile.normalize_instances();
                profile.instances_dir = existing
                    .profiles
                    .iter()
                    .find(|saved| saved.id == account.id)
                    .and_then(|saved| saved.instances_dir.clone());
                profile
            })
            .collect();
        let data = less_profile::ProfileData {
            active: active_id,
            profiles,
        };
        if let Err(err) = store.save(&data) {
            eprintln!("[LessLauncher] Could not save profile: {err}");
        }
    }

    /// Ensures `selected_instance` points to an existing instance of the active profile.
    pub fn ensure_valid_selection(&mut self) {
        if self.instances.iter().any(|instance| instance.id == self.selected_instance) {
            return;
        }
        self.selected_instance = self
            .instances
            .first()
            .map(|instance| instance.id.clone())
            .unwrap_or_default();
    }

    /// Copies the active profile's instance list and selection into its per-profile map entry.
    pub fn sync_active_instances(&mut self) {
        self.ensure_valid_selection();
        let Some(account_id) = self
            .accounts
            .get(self.active_account)
            .map(|account| account.id.clone())
        else {
            return;
        };
        self.profile_instances
            .insert(account_id.clone(), self.instances.clone());
        self.profile_selected_instances
            .insert(account_id, self.selected_instance.clone());
    }

    /// Loads the active profile's instances and selected instance into working state.
    pub fn load_active_instances(&mut self) {
        let Some(account_id) = self
            .accounts
            .get(self.active_account)
            .map(|account| account.id.clone())
        else {
            self.instances.clear();
            self.selected_instance.clear();
            return;
        };
        self.instances = self
            .profile_instances
            .get(&account_id)
            .cloned()
            .unwrap_or_default();
        self.selected_instance = self
            .profile_selected_instances
            .get(&account_id)
            .cloned()
            .unwrap_or_default();
        self.ensure_valid_selection();
    }

    /// Gives demo/test states the sample accounts and per-profile instances without onboarding.
    pub fn ensure_demo_profile(&mut self) {
        if self.onboarded {
            return;
        }
        self.accounts = seed_accounts();
        self.active_account = 0;
        self.next_account_seq = 3;
        self.onboarded = true;
        self.onboarding_error = None;
        self.profile_settings.clear();
        self.profile_instances.clear();
        self.profile_selected_instances.clear();

        let seeds = i18n::seed_instances(self.lang);
        if let Some(steve) = self.accounts.first() {
            let selected = seeds
                .first()
                .map(|instance| instance.id.clone())
                .unwrap_or_default();
            self.profile_instances.insert(steve.id.clone(), seeds.clone());
            self.profile_selected_instances
                .insert(steve.id.clone(), selected);
        }
        if let Some(alex) = self.accounts.get(1) {
            let alex_instances: Vec<Instance> = seeds.iter().take(2).cloned().collect();
            let selected = alex_instances
                .first()
                .map(|instance| instance.id.clone())
                .unwrap_or_default();
            self.profile_instances
                .insert(alex.id.clone(), alex_instances);
            self.profile_selected_instances
                .insert(alex.id.clone(), selected);
        }
        self.load_active_instances();
        self.next_instance_seq = self.instances.len() as u32 + 1;
    }

    pub fn submit_onboarding(&mut self, tx: &mut Tx) {
        let username = self.draft_username.text.trim().to_string();
        if let Err(error) = validate_username(&username) {
            self.onboarding_error = Some(i18n::username_error(self.lang, error).to_string());
            return;
        }
        let id = self.next_account_seq;
        self.next_account_seq += 1;
        let account = Account::offline(id, &username);
        self.accounts = vec![account];
        self.active_account = 0;
        self.onboarded = true;
        self.onboarding_error = None;
        self.nav = Nav::Home;
        self.profile_settings.clear();
        self.profile_instances.clear();
        self.profile_selected_instances.clear();
        self.instances.clear();
        self.selected_instance.clear();
        self.next_instance_seq = 1;
        self.sync_active_settings();
        self.sync_active_instances();
        self.persist_profiles();
        self.add_log(LogLevel::Info, format!("[Auth] Created profile {username} (Offline)"));
        self.toast(
            i18n::tf(self.lang, Key::ToastWelcome, &[("name", &username)]),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }

    /// Commits the shared Java draft controls into `java_profiles[index]`.
    fn commit_java_draft_to(&mut self, index: usize) {
        let name = self.java_name.text.trim().to_string();
        let path = self.java_path.text.trim().to_string();
        let jvm_args = self.jvm_args.text.clone();
        if let Some(profile) = self.java_profiles.get_mut(index) {
            if !name.is_empty() {
                profile.name = name;
            }
            profile.path = (!path.is_empty()).then_some(path);
            profile.jvm_args = jvm_args;
        }
    }

    /// Commits the draft into the open dialog profile, or the active one when closed.
    fn commit_java_draft(&mut self) {
        let index = self.java_dialog.unwrap_or(self.active_java_profile);
        self.commit_java_draft_to(index);
    }

    /// Updates a Java profile's major version and auto-renames default profile names.
    ///
    /// Returns the new name when it was renamed.
    fn assign_java_major(&mut self, target: usize, major: u32) -> Option<String> {
        let profile = self.java_profiles.get_mut(target)?;
        profile.major = major;
        if profile.name.trim().is_empty() || profile.name.starts_with("Java profile") {
            profile.name = format!("Java {major}");
            Some(profile.name.clone())
        } else {
            None
        }
    }

    /// Loads a Java profile into the shared draft controls.
    fn load_java_draft(&mut self, index: usize) {
        let Some(profile) = self.java_profiles.get(index) else {
            return;
        };
        let name = profile.name.clone();
        let path = profile.path.clone().unwrap_or_default();
        let jvm_args = profile.jvm_args.clone();
        self.java_name.replace_text(name);
        self.java_path.replace_text(path);
        self.jvm_args.replace_text(jvm_args);
    }

    /// Captures the current settings controls as an [`AppSettings`] value.
    fn capture_settings(&mut self) -> AppSettings {
        self.commit_java_draft();
        let defaults = AppSettings::default();
        let active_index = self
            .active_java_profile
            .min(self.java_profiles.len().saturating_sub(1));
        let active = self.java_profiles.get(active_index);
        AppSettings {
            language: self.lang.code().to_string(),
            java_path: active.and_then(|profile| profile.path.clone()),
            width: self
                .res_width
                .text
                .trim()
                .parse::<u32>()
                .ok()
                .filter(|w| *w > 0)
                .unwrap_or(defaults.width),
            height: self
                .res_height
                .text
                .trim()
                .parse::<u32>()
                .ok()
                .filter(|h| *h > 0)
                .unwrap_or(defaults.height),
            jvm_args: active.map(|profile| profile.jvm_args.clone()).unwrap_or_default(),
            auto_open_console: self.auto_console,
            verify_every_launch: self.verify_every_launch,
            java_profiles: self.java_profiles.clone(),
            active_java_profile: active.map(|profile| profile.id.clone()),
        }
    }

    /// Copies settings into the settings view controls.
    fn apply_settings(&mut self, settings: &AppSettings) {
        if let Some(lang) = Lang::from_code(&settings.language)
            && self.lang != lang
        {
            self.lang = lang;
            self.lang_select_open = false;
            self.refresh_localized_content();
        }
        self.java_profiles = if settings.java_profiles.is_empty() {
            vec![JavaProfile {
                id: "java-21".into(),
                name: "Java 21".into(),
                major: 21,
                path: settings.java_path.clone(),
                jvm_args: settings.jvm_args.clone(),
            }]
        } else {
            settings.java_profiles.clone()
        };
        self.active_java_profile = settings
            .active_java_profile
            .as_deref()
            .and_then(|id| self.java_profiles.iter().position(|profile| profile.id == id))
            .unwrap_or(0);
        // Legacy or manually-built settings may only set top-level java fields.
        if let Some(active) = self.java_profiles.get_mut(self.active_java_profile) {
            active.path = settings.java_path.clone();
            active.jvm_args = settings.jvm_args.clone();
        }
        self.java_dialog = None;
        self.load_java_draft(self.active_java_profile);
        self.res_width.replace_text(&settings.width.to_string());
        self.res_height.replace_text(&settings.height.to_string());
        self.auto_console = settings.auto_open_console;
        self.verify_every_launch = settings.verify_every_launch;
    }

    /// Saves the settings view controls into the active profile's settings.
    pub fn sync_active_settings(&mut self) {
        let Some(account_id) = self
            .accounts
            .get(self.active_account)
            .map(|account| account.id.clone())
        else {
            return;
        };
        let settings = self.capture_settings();
        self.profile_settings.insert(account_id, settings);
    }

    /// Loads the active profile's settings into the settings view controls.
    pub fn load_active_settings(&mut self) {
        let Some(account) = self.accounts.get(self.active_account) else {
            return;
        };
        let settings = self
            .profile_settings
            .get(&account.id)
            .cloned()
            .unwrap_or_default();
        self.apply_settings(&settings);
    }

    /// Returns the stored settings for a profile id, or defaults when none were saved.
    pub fn settings_for(&self, account_id: &str) -> AppSettings {
        self.profile_settings
            .get(account_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Refreshes localized seed content for `lang` without touching persistence.
    fn refresh_localized_content(&mut self) {
        let lang = self.lang;
        let localized = i18n::seed_instances(lang);
        for instances in self.profile_instances.values_mut() {
            refresh_seed_instances(instances, &localized);
        }
        refresh_seed_instances(&mut self.instances, &localized);
        self.modpacks = i18n::seed_modpacks(lang);
    }

    /// Switches the interface language and refreshes localized seed content.
    pub fn set_lang(&mut self, lang: Lang, tx: &mut Tx) {
        if self.lang == lang {
            return;
        }
        self.lang = lang;
        self.lang_select_open = false;
        self.refresh_localized_content();
        self.sync_active_settings();
        self.persist_profiles();
        self.toast(i18n::tr(lang, Key::ToastLanguageChanged), ToastKind::Success);
        self.arm_timers(tx);
    }

    pub fn selected_index(&self) -> Option<usize> {
        self.instances
            .iter()
            .position(|instance| instance.id == self.selected_instance)
    }

    pub fn selected_instance(&self) -> Option<&Instance> {
        self.selected_index().and_then(|index| self.instances.get(index))
    }

    pub fn selected_instance_mut(&mut self) -> Option<&mut Instance> {
        let index = self.selected_index()?;
        self.instances.get_mut(index)
    }

    pub fn active_account(&self) -> &Account {
        &self.accounts[self.active_account.min(self.accounts.len().saturating_sub(1))]
    }

    pub fn clock_label(&self) -> String {
        let base = 17 * 3600 + 1 * 60 + 2;
        let total = base + self.clock.max(0.0) as u64;
        format!("{:02}:{:02}:{:02}", (total / 3600) % 24, (total / 60) % 60, total % 60)
    }

    pub fn add_log(&mut self, level: LogLevel, message: impl Into<String>) {
        let time = self.clock_label();
        self.logs.push(LogEntry {
            level,
            time,
            message: message.into(),
        });
    }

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
        {
            let delay = if self.launch.is_active() && !self.launch.phase().is_running() {
                Duration::from_millis(80)
            } else {
                Duration::from_millis(100)
            };
            tx.wake_after(delay);
        }
    }

    pub fn switch_view(&mut self, nav: Nav) {
        self.nav = nav;
        self.instance_menu_open = false;
    }

    pub fn select_instance(&mut self, id: &str, tx: &mut Tx) {
        let Some(inst) = self.instances.iter().find(|i| i.id == id) else {
            return;
        };
        self.selected_instance = inst.id.clone();
        let name = inst.name.clone();
        self.instance_menu_open = false;
        self.toast(
            i18n::tf(self.lang, Key::ToastSelected, &[("name", &name)]),
            ToastKind::Info,
        );
        self.arm_timers(tx);
    }

    pub fn toggle_instance_menu(&mut self, tx: &mut Tx) {
        self.instance_menu_open = !self.instance_menu_open;
        let _ = tx;
    }

    // --- Settings ---

    pub fn set_ram(&mut self, value: f32) {
        let ram = value.round().clamp(less_core::MIN_RAM_GB as f32, less_core::MAX_RAM_GB as f32) as u8;
        if let Some(instance) = self.selected_instance_mut() {
            instance.ram_gb = ram;
        }
        self.sync_active_instances();
        self.persist_profiles();
    }

    pub fn toggle_auto_console(&mut self, tx: &mut Tx) {
        self.auto_console = !self.auto_console;
        self.sync_active_settings();
        self.persist_profiles();
        let state = if self.auto_console { "enabled" } else { "disabled" };
        self.add_log(LogLevel::Info, format!("[Settings] Auto-open console {state}"));
        self.toast(i18n::tr(self.lang, Key::ToastSettingsSaved), ToastKind::Success);
        self.arm_timers(tx);
    }

    /// Toggles full re-verification of cached game files on every launch for this profile.
    pub fn toggle_verify_every_launch(&mut self, tx: &mut Tx) {
        self.verify_every_launch = !self.verify_every_launch;
        self.sync_active_settings();
        self.persist_profiles();
        let state = if self.verify_every_launch {
            "enabled"
        } else {
            "disabled"
        };
        self.add_log(
            LogLevel::Info,
            format!("[Settings] Re-verify game files every launch {state}"),
        );
        self.toast(i18n::tr(self.lang, Key::ToastSettingsSaved), ToastKind::Success);
        self.arm_timers(tx);
    }

    /// Returns `true` when the Java profile points to an existing executable file.
    pub fn java_profile_installed(profile: &JavaProfile) -> bool {
        profile
            .path
            .as_deref()
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .is_some_and(|path| Path::new(path).is_file())
    }

    /// Resolves the shared AppData root, honouring test/dev override.
    pub fn app_data_root(&self) -> std::result::Result<PathBuf, String> {
        match &self.launch_data_root {
            Some(root) => Ok(root.clone()),
            None => less_core::app_data_dir().map_err(|err| {
                format!("Cannot resolve LessLauncher AppData directory: {err}")
            }),
        }
    }

    /// Resolved per-instance game folder (`<AppData>/instances/<instance_id>`).
    pub fn instance_game_dir(&self, instance: &Instance) -> std::result::Result<PathBuf, String> {
        let root = self.app_data_root()?;
        less_launch::safe_join(&root.join("instances"), &instance.id)
            .map_err(|err| format!("invalid instance folder: {err}"))
    }

    /// Directory where downloaded JREs are installed (`<root>/runtime/jre`).
    ///
    /// Never silently falls back to the system temp directory. If the root cannot be resolved
    /// this returns an empty path so callers/UI do not perform unexpected writes.
    pub fn jre_install_root(&self) -> std::path::PathBuf {
        self.app_data_root()
            .map(|root| root.join("runtime").join("jre"))
            .unwrap_or_default()
    }

    /// Selects the target Java major version for the Java profile popup.
    ///
    /// Uses an already-downloaded runtime from app data automatically when one matches.
    pub fn set_java_profile_major(&mut self, index: usize, major: u32, tx: &mut Tx) {
        if index >= self.java_profiles.len() {
            return;
        }
        self.commit_java_draft_to(index);
        let downloaded = less_jre::scan_java_roots(std::slice::from_ref(&self.jre_install_root()));
        if let Some(profile) = self.java_profiles.get_mut(index)
            && !LessState::java_profile_installed(profile)
            && let Some(installation) =
                downloaded.into_iter().find(|item| item.major == Some(major))
        {
            profile.path = Some(installation.executable.to_string_lossy().into_owned());
        }
        self.assign_java_major(index, major);
        if self.java_dialog == Some(index)
            && let Some(profile) = self.java_profiles.get(index)
        {
            let name = profile.name.clone();
            let path = profile.path.clone().unwrap_or_default();
            self.java_name.replace_text(name);
            self.java_path.replace_text(path);
        } else {
            self.load_java_draft(self.active_java_profile);
        }
        self.sync_active_settings();
        self.persist_profiles();
        self.arm_timers(tx);
    }

    /// Applies a Java executable chosen from the native file picker.
    pub fn set_java_path_from_picker(&mut self, path: std::path::PathBuf, tx: &mut Tx) {
        let detected_major = path
            .parent()
            .and_then(|bin| bin.parent())
            .and_then(less_jre::inspect_java_home)
            .and_then(|installation| installation.major);
        let path = path.to_string_lossy().into_owned();
        self.java_path.replace_text(path.clone());
        self.commit_java_draft();
        let target = self.java_dialog.unwrap_or(self.active_java_profile);
        if let Some(major) = detected_major {
            if let Some(name) = self.assign_java_major(target, major)
                && self.java_dialog == Some(target)
            {
                self.java_name.replace_text(name);
            }
        }
        self.sync_active_settings();
        self.persist_profiles();
        self.add_log(
            LogLevel::Info,
            format!("[Settings] Selected Java executable {path}"),
        );
        self.arm_timers(tx);
    }

    /// Opens the Java profile popup for `index`.
    pub fn open_java_profile_dialog(&mut self, index: usize) {
        if index >= self.java_profiles.len() {
            return;
        }
        if let Some(current) = self.java_dialog {
            self.commit_java_draft_to(current);
        }
        self.java_dialog = Some(index);
        self.load_java_draft(index);
    }

    /// Closes the Java profile popup without saving the draft changes.
    pub fn close_java_profile_dialog(&mut self) {
        self.java_dialog = None;
        self.load_java_draft(self.active_java_profile);
    }

    /// Saves JVM arguments/path from the Java profile popup and persists settings.
    pub fn save_java_profile_dialog(&mut self, tx: &mut Tx) {
        let Some(index) = self.java_dialog else {
            return;
        };
        self.commit_java_draft_to(index);
        self.java_dialog = None;
        self.load_java_draft(self.active_java_profile);
        self.sync_active_settings();
        self.persist_profiles();
        let name = self
            .java_profiles
            .get(index)
            .map(|profile| profile.name.clone())
            .unwrap_or_default();
        self.add_log(LogLevel::Info, format!("[Settings] Saved Java profile {name}"));
        self.toast(i18n::tr(self.lang, Key::ToastSettingsSaved), ToastKind::Success);
        self.arm_timers(tx);
    }

    /// Makes `index` the active Java profile for launches.
    pub fn use_java_profile(&mut self, index: usize, tx: &mut Tx) {
        if index >= self.java_profiles.len() {
            return;
        }
        if self.java_dialog == Some(index) {
            self.commit_java_draft_to(index);
        }
        self.active_java_profile = index;
        self.load_java_draft(index);
        self.sync_active_settings();
        self.persist_profiles();
        let name = self.java_profiles[index].name.clone();
        self.add_log(LogLevel::Info, format!("[Settings] Active Java profile: {name}"));
        self.toast(i18n::tr(self.lang, Key::ToastSettingsSaved), ToastKind::Success);
        self.arm_timers(tx);
    }

    /// Adds a new Java profile and opens its popup.
    pub fn add_java_profile(&mut self, tx: &mut Tx) {
        if let Some(current) = self.java_dialog {
            self.commit_java_draft_to(current);
        }
        let mut seq = self.java_profiles.len() + 1;
        // Existing profiles may be downloading; indices stay stable as new profiles append.
        let id = loop {
            let candidate = format!("java-{seq}");
            if !self.java_profiles.iter().any(|profile| profile.id == candidate) {
                break candidate;
            }
            seq += 1;
        };
        let profile = JavaProfile::new(id, format!("Java profile {seq}"), 21, None);
        let name = profile.name.clone();
        self.java_profiles.push(profile);
        let index = self.java_profiles.len() - 1;
        self.java_dialog = Some(index);
        self.load_java_draft(index);
        self.sync_active_settings();
        self.persist_profiles();
        self.add_log(
            LogLevel::Info,
            format!("[Settings] Added Java profile {name}"),
        );
        self.arm_timers(tx);
    }

    /// Deletes the Java profile at `index` and closes its popup.
    ///
    /// If that profile is currently downloading, the download is cancelled immediately and the
    /// downloaded/partial runtime directory is removed.
    pub fn delete_java_profile(&mut self, index: usize, tx: &mut Tx) {
        if index >= self.java_profiles.len() {
            return;
        }
        let mut cancelled_dir = None;
        if let Some(job) = self.java_download.as_ref()
            && job.target == index
        {
            job.cancel.store(true, Ordering::SeqCst);
            cancelled_dir = Some(job.install_dir.clone());
        }
        if cancelled_dir.is_some() {
            self.java_download = None;
        } else if let Some(job) = self.java_download.as_mut()
            && job.target > index
        {
            job.target -= 1;
        }
        let name = self.java_profiles.remove(index).name;
        if let Some(dir) = cancelled_dir {
            let still_used = self.java_profiles.iter().any(|profile| {
                profile
                    .path
                    .as_deref()
                    .is_some_and(|path| Path::new(path).starts_with(&dir))
            });
            if !still_used {
                let _ = std::fs::remove_dir_all(&dir);
                if let Some(parent) = dir.parent() {
                    let _ = std::fs::remove_dir(parent);
                }
            }
        }
        if self.java_profiles.is_empty() {
            self.active_java_profile = 0;
            self.java_dialog = None;
            self.java_path.replace_text("");
            self.jvm_args.replace_text("");
        } else {
            if self.active_java_profile == index {
                self.active_java_profile = index.min(self.java_profiles.len() - 1);
            } else if self.active_java_profile > index {
                self.active_java_profile -= 1;
            }
            self.java_dialog = None;
            self.load_java_draft(self.active_java_profile);
        }
        self.sync_active_settings();
        self.persist_profiles();
        self.add_log(LogLevel::Info, format!("[Settings] Deleted Java profile {name}"));
        self.toast(i18n::tr(self.lang, Key::ToastSettingsSaved), ToastKind::Success);
        self.arm_timers(tx);
    }

    /// Detects an installed Java runtime matching the profile's major version.
    pub fn detect_java_for_dialog(&mut self, tx: &mut Tx) {
        let target = self.java_dialog.unwrap_or(self.active_java_profile);
        let major = self
            .java_profiles
            .get(target)
            .map(|profile| profile.major)
            .unwrap_or(21);
        let major_label = major.to_string();
        let extra_roots = [self.jre_install_root()];
        if let Some(path) = less_jre::find_java_for_major_in(major, &extra_roots) {
            let path = path.to_string_lossy().into_owned();
            self.java_path.replace_text(path.clone());
            self.commit_java_draft();
            self.sync_active_settings();
            self.persist_profiles();
            self.add_log(
                LogLevel::Info,
                format!("[System] Auto-detected Java {major} at {path}"),
            );
            self.toast(
                i18n::tr(self.lang, Key::SettingsAutoDetectToast),
                ToastKind::Success,
            );
        } else {
            self.add_log(
                LogLevel::Warn,
                format!("[System] No Java {major} installation found"),
            );
            self.toast(
                i18n::tf(
                    self.lang,
                    Key::SettingsJavaDetectNotFound,
                    &[("major", &major_label)],
                ),
                ToastKind::Warning,
            );
        }
        self.arm_timers(tx);
    }

    /// Starts downloading and installing a JRE for `major` in a background thread.
    ///
    /// The UI stays responsive; [`poll`] applies the result when the worker completes. Partial
    /// downloads and extraction staging live under `<root>/cache/tmp` and the installed runtime
    /// under `<root>/runtime/jre`.
    pub fn download_jre(&mut self, major: u32, tx: &mut Tx) {
        if self.java_download.is_some() {
            return;
        }
        let target = self.java_dialog.unwrap_or(self.active_java_profile);
        let major_label = major.to_string();
        let root = match self.app_data_root() {
            Ok(root) => root,
            Err(error) => {
                self.add_log(
                    LogLevel::Error,
                    format!("[JRE] Download failed: {error}"),
                );
                self.toast(
                    i18n::tf(
                        self.lang,
                        Key::SettingsJreDownloadFailed,
                        &[("major", &major_label), ("error", &error)],
                    ),
                    ToastKind::Warning,
                );
                self.arm_timers(tx);
                return;
            }
        };
        let install_root = root.join("runtime").join("jre");
        let scratch_root = root.join("cache").join("tmp");
        let platform = less_jre::JrePlatform::current();
        self.add_log(
            LogLevel::Info,
            i18n::tf(self.lang, Key::SettingsJreDownloading, &[("major", &major_label)]),
        );
        let slot: Arc<Mutex<Option<std::result::Result<PathBuf, String>>>> =
            Arc::new(Mutex::new(None));
        let worker_slot = slot.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = cancel.clone();
        let install_dir = install_root.join("adoptium").join(format!("java-{major}"));
        let worker_root = root.clone();
        std::thread::spawn(move || {
            let result = (|| -> less_error::Result<PathBuf> {
                less_core::ensure_app_data_layout(&worker_root)?;
                let provider = less_jre::Adoptium::new();
                let installation = less_jre::download_jre_cancellable_with_scratch(
                    &provider,
                    major,
                    &install_root,
                    &scratch_root,
                    platform,
                    &worker_cancel,
                )?;
                Ok(installation.executable)
            })()
            .map_err(|err| err.to_string());
            if let Ok(mut guard) = worker_slot.lock() {
                *guard = Some(result);
            }
        });
        self.java_download = Some(JavaDownloadJob {
            target,
            major,
            result: slot,
            cancel,
            install_dir,
        });
        self.arm_timers(tx);
    }

    fn finish_java_download(
        &mut self,
        target: usize,
        major: u32,
        result: std::result::Result<PathBuf, String>,
    ) {
        let major_label = major.to_string();
        match result {
            Ok(executable) => {
                let path = executable.to_string_lossy().into_owned();
                if let Some(profile) = self.java_profiles.get_mut(target) {
                    profile.path = Some(path.clone());
                }
                let renamed = self.assign_java_major(target, major);
                if self.java_dialog == Some(target) {
                    if let Some(name) = renamed {
                        self.java_name.replace_text(name);
                    }
                    self.java_path.replace_text(path.clone());
                    self.commit_java_draft_to(target);
                }
                self.sync_active_settings();
                self.persist_profiles();
                self.add_log(LogLevel::Info, format!("[JRE] Installed Java {major} at {path}"));
                self.toast(
                    i18n::tf(self.lang, Key::SettingsJreDownloaded, &[("major", &major_label)]),
                    ToastKind::Success,
                );
            }
            Err(error) => {
                self.add_log(LogLevel::Error, format!("[JRE] Download failed: {error}"));
                self.toast(
                    i18n::tf(
                        self.lang,
                        Key::SettingsJreDownloadFailed,
                        &[("major", &major_label), ("error", &error)],
                    ),
                    ToastKind::Warning,
                );
            }
        }
    }

    /// Checks the background JRE download and applies its result when finished.
    fn poll_java_download(&mut self) -> bool {
        let Some(job) = &self.java_download else {
            return false;
        };
        let outcome = {
            let mut guard = match job.result.lock() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            guard.take()
        };
        let Some(result) = outcome else {
            return false;
        };
        let job = self.java_download.take().expect("job checked above");
        self.finish_java_download(job.target, job.major, result);
        true
    }

    // --- Launch ---

    fn apply_update(&mut self, update: less_launch::LaunchUpdate) {
        let progress_only = update.kind == LaunchUpdateKind::Progress;
        if !progress_only {
            self.add_log(update.level, update.message.clone());
        }
        if update.kind == LaunchUpdateKind::Started {
            let name = self.launch.instance_name().to_string();
            self.toast(
                i18n::tf(self.lang, Key::ToastLaunched, &[("name", &name)]),
                ToastKind::Success,
            );
        } else if update.kind == LaunchUpdateKind::Failed {
            self.toast(update.message, ToastKind::Warning);
        }
    }

    /// Builds a real launch request from the active profile, instance and launch settings.
    pub fn build_launch_request(&self, inst: &Instance) -> LaunchRequest {
        let account = self.accounts.get(self.active_account);
        let auth = account
            .map(auth_for_account)
            .unwrap_or_else(|| less_launch::LaunchAuth::offline("Player", "offline-player"));
        let java_path = self
            .java_profiles
            .get(self.active_java_profile.min(self.java_profiles.len().saturating_sub(1)))
            .and_then(|profile| profile.path.as_deref())
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(PathBuf::from);
        let jvm_args = self
            .java_profiles
            .get(self.active_java_profile.min(self.java_profiles.len().saturating_sub(1)))
            .map(|profile| {
                profile
                    .jvm_args
                    .split_whitespace()
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let width = self.res_width.text.trim().parse::<u32>().ok();
        let height = self.res_height.text.trim().parse::<u32>().ok();
        let mut request = LaunchRequest::new(inst.clone(), auth)
            .with_ram_mb(u32::from(inst.ram_gb.max(1)) * 1024)
            .with_jvm_args(jvm_args)
            .with_verify_every_launch(self.verify_every_launch)
            .with_endpoints(self.launch_endpoints.clone())
            .with_microsoft_config(self.launch_microsoft.clone());
        if let Some(path) = java_path {
            request = request.with_java_path(path);
        }
        if let Some(root) = &self.launch_data_root {
            request = request.with_data_root(root.clone());
        }
        if let (Some(width), Some(height)) = (width, height) {
            if width > 0 && height > 0 {
                request = request.with_resolution(width, height);
            }
        }
        request
    }

    pub fn handle_launch(&mut self, tx: &mut Tx) {
        let phase = self.launch.phase();
        // Clicking while busy or running cancels/kills the activity immediately.
        if phase.is_busy() || phase.is_running() {
            if let Some(update) = self.launch.stop() {
                self.add_log(update.level, update.message);
            }
            self.toast(i18n::tr(self.lang, Key::ToastStopped), ToastKind::Info);
            self.arm_timers(tx);
            return;
        }
        let Some(inst) = self.selected_instance().cloned() else {
            self.toast(
                i18n::tr(self.lang, Key::LaunchNoInstance),
                ToastKind::Warning,
            );
            self.arm_timers(tx);
            return;
        };
        if self.real_launch {
            let request = self.build_launch_request(&inst);
            if let Some(update) = self.launch.begin_request(self.clock, request) {
                self.apply_update(update);
                self.arm_timers(tx);
            }
            return;
        }
        if let Some(update) = self.launch.begin(self.clock, &inst) {
            self.apply_update(update);
            self.arm_timers(tx);
        }
    }

    // --- Modpacks ---

    pub fn install_modpack(&mut self, index: usize, tx: &mut Tx) {
        let Some(pack) = self.modpacks.get(index).cloned() else {
            return;
        };
        if self.installed_packs.iter().any(|n| n == &pack.name) {
            self.toast(
                i18n::tf(self.lang, Key::ToastPackQueued, &[("name", &pack.name)]),
                ToastKind::Info,
            );
            self.arm_timers(tx);
            return;
        }
        self.add_log(
            LogLevel::Info,
            format!(
                "[Modpack] Queued {} ({} {}) for download...",
                pack.name, pack.loader, pack.version
            ),
        );
        self.installed_packs.push(pack.name.clone());
        self.toast(
            i18n::tf(self.lang, Key::ToastPackAdding, &[("name", &pack.name)]),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }

    // --- Accounts ---

    pub fn switch_account(&mut self, index: usize, tx: &mut Tx) {
        if index >= self.accounts.len() {
            return;
        }
        self.sync_active_settings();
        self.sync_active_instances();
        self.active_account = index;
        self.load_active_instances();
        self.load_active_settings();
        self.persist_profiles();
        let username = self.accounts[index].username.clone();
        self.add_log(LogLevel::Info, format!("[Auth] Switched active account to {username}"));
        self.toast(
            i18n::tf(self.lang, Key::ToastAccountSwitched, &[("name", &username)]),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }

    // --- Dialogs ---

    pub fn open_dialog(&mut self, dialog: Dialog) {
        self.dialog = dialog;
        self.dialog_error = None;
        match dialog {
            Dialog::CreateInstance => {
                let provider_id = less_instance::available_providers()
                    .first()
                    .map(|provider| provider.id())
                    .unwrap_or(VANILLA_PROVIDER_ID);
                self.reset_wizard(provider_id);
                if self.auto_fetch_manifest
                    && self.wizard_versions.is_none()
                    && self.wizard_manifest_job.is_none()
                {
                    self.start_manifest_fetch();
                }
            }
            Dialog::AddAccount => {
                self.draft_username.replace_text("");
                self.draft_account_kind = AccountKind::Offline;
            }
            Dialog::None => {}
        }
    }

    pub fn close_dialog(&mut self) {
        self.dialog = Dialog::None;
        self.dialog_error = None;
        self.wizard_select_open = None;
    }

    fn vanilla_provider(&self) -> VanillaMinecraftInstanceProvider {
        match &self.wizard_versions {
            Some(versions) if !versions.is_empty() => {
                VanillaMinecraftInstanceProvider::with_versions(versions.clone())
            }
            _ => VanillaMinecraftInstanceProvider::new(),
        }
    }

    fn wizard_definition_for(&self, provider_id: &str) -> Option<InstanceWizard> {
        if provider_id == VANILLA_PROVIDER_ID {
            Some(self.vanilla_provider().wizard())
        } else {
            less_instance::find_provider(provider_id).map(|provider| provider.wizard())
        }
    }

    /// Returns the wizard definition for the selected provider, with manifest versions applied
    /// to the vanilla Minecraft version argument when they are available.
    pub fn wizard_definition(&self) -> Option<InstanceWizard> {
        self.wizard_definition_for(&self.wizard_provider)
    }

    /// Starts fetching Minecraft release versions from Mojang's version manifest in a background
    /// thread. Results are applied on the next [`poll`].
    pub fn start_manifest_fetch(&mut self) {
        if self.wizard_manifest_job.is_some() || self.wizard_versions.is_some() {
            return;
        }
        let slot: Arc<Mutex<Option<std::result::Result<Vec<String>, String>>>> =
            Arc::new(Mutex::new(None));
        let worker_slot = slot.clone();
        std::thread::spawn(move || {
            let result = VanillaMinecraftInstanceProvider::fetch_release_versions()
                .map_err(|error| error.to_string());
            if let Ok(mut guard) = worker_slot.lock() {
                *guard = Some(result);
            }
        });
        self.wizard_manifest_job = Some(ManifestJob { result: slot });
        self.wizard_manifest_error = None;
    }

    /// Applies manifest release versions (newest first) and refreshes the open wizard while
    /// preserving the typed instance name. The version selection resets to the manifest's newest
    /// release.
    pub fn apply_manifest_versions(&mut self, versions: Vec<String>) {
        if versions.is_empty() {
            return;
        }
        let current_name = self
            .wizard_values
            .get(ARG_INSTANCE_NAME)
            .map(|edit| edit.text.clone());
        self.wizard_versions = Some(versions);
        self.wizard_manifest_error = None;
        if self.dialog == Dialog::CreateInstance && self.wizard_provider == VANILLA_PROVIDER_ID {
            self.reset_wizard(VANILLA_PROVIDER_ID);
            if let Some(name) = current_name {
                self.set_wizard_value(ARG_INSTANCE_NAME, &name);
            }
        }
    }

    fn poll_manifest_fetch(&mut self) -> bool {
        let Some(job) = &self.wizard_manifest_job else {
            return false;
        };
        let outcome = {
            let mut guard = match job.result.lock() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            guard.take()
        };
        let Some(result) = outcome else {
            return false;
        };
        self.wizard_manifest_job = None;
        match result {
            Ok(versions) if !versions.is_empty() => self.apply_manifest_versions(versions),
            Ok(_) => {
                self.wizard_manifest_error =
                    Some("version manifest contained no release versions".into());
            }
            Err(error) => self.wizard_manifest_error = Some(error),
        }
        true
    }

    /// Resets the instance-creation wizard to `provider_id` and populates its default values.
    pub fn reset_wizard(&mut self, provider_id: &str) {
        self.wizard_provider = provider_id.to_string();
        self.wizard_values.clear();
        self.wizard_select_open = None;
        self.dialog_error = None;
        if let Some(wizard) = self.wizard_definition_for(provider_id) {
            for argument in wizard.arguments {
                let mut edit = TextEdit::default();
                if provider_id == VANILLA_PROVIDER_ID && argument.id == ARG_INSTANCE_NAME {
                    edit.replace_text(&less_instance::random_instance_name());
                } else if let Some(default) = argument.default_value {
                    edit.replace_text(&default);
                }
                self.wizard_values.insert(argument.id.to_string(), edit);
            }
        }
    }

    /// Replaces the wizard's instance name with a new simple random suggestion.
    pub fn randomize_wizard_name(&mut self) {
        self.set_wizard_value(
            ARG_INSTANCE_NAME,
            &less_instance::random_instance_name(),
        );
    }

    /// Switches the instance-creation wizard to another registered provider.
    pub fn select_wizard_provider(&mut self, provider_id: &str) {
        self.reset_wizard(provider_id);
    }

    /// Sets one wizard argument value (used by tests and select-style wizard inputs).
    pub fn set_wizard_value(&mut self, arg_id: &str, value: &str) {
        self.wizard_values
            .entry(arg_id.to_string())
            .or_default()
            .replace_text(value);
    }

    /// Reads one wizard argument value as trimmed text.
    pub fn wizard_value(&self, arg_id: &str) -> Option<&str> {
        self.wizard_values
            .get(arg_id)
            .map(|edit| edit.text.trim())
    }

    pub fn cycle_draft_account_kind(&mut self) {
        self.draft_account_kind = match self.draft_account_kind {
            AccountKind::Offline => AccountKind::Microsoft,
            AccountKind::Microsoft => AccountKind::Offline,
        };
    }

    fn next_wizard_instance_id(&mut self, provider_id: &str) -> String {
        let mut seq = self.next_instance_seq.max(1);
        loop {
            let candidate = format!("{provider_id}-{seq}");
            seq += 1;
            if !self.instances.iter().any(|instance| instance.id == candidate) {
                self.next_instance_seq = seq;
                return candidate;
            }
        }
    }

    fn instance_creation_error(&self, error: &less_error::Error) -> String {
        match error {
            less_error::Error::MissingField(field) if field == "instance name" => {
                i18n::tr(self.lang, Key::ErrInstanceNameEmpty).to_string()
            }
            less_error::Error::MissingField(field) if field == "minecraft version" => {
                i18n::tr(self.lang, Key::ErrInstanceVersionRequired).to_string()
            }
            less_error::Error::MissingField(field) => i18n::tf(
                self.lang,
                Key::ErrInstanceWizardArgument,
                &[("field", field)],
            ),
            less_error::Error::InvalidInput(_) => {
                i18n::tr(self.lang, Key::ErrInstanceVersionUnsupported).to_string()
            }
            less_error::Error::Unsupported(_) => {
                i18n::tr(self.lang, Key::ErrInstanceProviderUnsupported).to_string()
            }
            other => other.to_string(),
        }
    }

    pub fn submit_create_instance(&mut self, tx: &mut Tx) {
        let Some(wizard) = self.wizard_definition() else {
            self.dialog_error = Some(
                i18n::tr(self.lang, Key::ErrInstanceProviderUnsupported).to_string(),
            );
            return;
        };
        let provider_id = self.wizard_provider.clone();
        let mut values = WizardValues::new();
        for argument in &wizard.arguments {
            let value = self
                .wizard_values
                .get(argument.id)
                .map(|edit| edit.text.trim().to_string())
                .unwrap_or_default();
            values.insert(argument.id.to_string(), value);
        }
        let id = self.next_wizard_instance_id(&provider_id);
        let spec_result = if provider_id == VANILLA_PROVIDER_ID {
            self.vanilla_provider().create_spec(&id, &values)
        } else if let Some(provider) = less_instance::find_provider(&provider_id) {
            provider.create_spec(&id, &values)
        } else {
            Err(less_error::Error::Unsupported(format!(
                "instance provider {provider_id} is not supported yet"
            )))
        };
        let spec = match spec_result {
            Ok(spec) => spec,
            Err(error) => {
                self.dialog_error = Some(self.instance_creation_error(&error));
                return;
            }
        };
        let instance = Instance {
            id: spec.id.clone(),
            name: spec.name.clone(),
            version: spec.minecraft_version.clone(),
            loader: spec.loader,
            provider: spec.provider.clone(),
            ram_gb: DEFAULT_RAM_GB,
            playtime_hours: 0.0,
            last_played: i18n::tr(self.lang, Key::InstanceNeverPlayed).into(),
            description: i18n::tr(self.lang, Key::InstanceNewDescription).into(),
        };
        let loader = instance.loader;
        let name = instance.name.clone();
        let version = instance.version.clone();
        let provider_id = instance.provider.clone();
        self.instances.push(instance);
        self.selected_instance = id;
        self.sync_active_instances();
        self.close_dialog();
        self.persist_profiles();
        self.add_log(
            LogLevel::Info,
            format!(
                "[Launcher] Created instance {name} (Minecraft {version}, {loader}, provider {provider_id})"
            ),
        );
        self.toast(
            i18n::tf(self.lang, Key::ToastInstanceCreated, &[("name", &name)]),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }

    pub fn submit_add_account(&mut self, tx: &mut Tx) {
        let username = self.draft_username.text.trim().to_string();
        if username.is_empty() {
            self.dialog_error = Some(i18n::tr(self.lang, Key::ErrAccountNameEmpty).into());
            return;
        }
        let id = self.next_account_seq;
        self.next_account_seq += 1;
        let kind = self.draft_account_kind;
        let mut account = Account::offline(id, &username);
        account.id = format!("acc-custom-{id}");
        account.kind = kind;
        if kind == AccountKind::Microsoft {
            account.uuid = format!("{id:08x}-0000-4000-8000-{id:012x}");
        }
        let username = account.username.clone();
        self.sync_active_settings();
        self.sync_active_instances();
        self.accounts.push(account);
        self.active_account = self.accounts.len() - 1;
        self.load_active_instances();
        self.load_active_settings();
        self.sync_active_settings();
        self.persist_profiles();
        self.close_dialog();
        if kind == AccountKind::Microsoft {
            self.add_log(
                LogLevel::Info,
                format!("[Auth] Added Microsoft account {username} (device-code sign-in at launch)"),
            );
        } else {
            self.add_log(LogLevel::Info, format!("[Auth] Added offline account {username}"));
        }
        self.toast(
            i18n::tf(self.lang, Key::ToastAccountAdded, &[("name", &username)]),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }

    pub fn clear_logs(&mut self) {
        self.logs.clear();
    }

    pub fn visible_logs(&self) -> impl Iterator<Item = &LogEntry> {
        self.logs.iter().filter(|l| self.log_filter.accepts(l.level))
    }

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

    pub fn filtered_modpacks(&self) -> Vec<(usize, &Modpack)> {
        self.modpacks
            .iter()
            .enumerate()
            .filter(|(_, m)| m.matches(self.modpack_filter) && m.matches_query(&self.modpack_query.text))
            .collect()
    }

    pub fn news(&self) -> Vec<less_core::NewsItem> {
        i18n::seed_news(self.lang)
    }

    pub fn installed(&self, name: &str) -> bool {
        self.installed_packs.iter().any(|n| n == name)
    }
}

fn refresh_seed_instances(instances: &mut [Instance], localized: &[Instance]) {
    for instance in instances {
        if let Some(seed) = localized.iter().find(|seed| seed.id == instance.id) {
            instance.name = seed.name.clone();
            instance.description = seed.description.clone();
            instance.last_played = seed.last_played.clone();
        }
    }
}

/// Called at the start of every frame. Returns true only when visible state changed.
pub fn poll(s: &mut LessState, t: f64, tx: &mut Tx) -> bool {
    s.clock = t;
    let mut dirty = false;
    if s.poll_java_download() {
        dirty = true;
    }
    if s.poll_manifest_fetch() {
        dirty = true;
    }
    let updates = s.launch.poll(t);
    if !updates.is_empty() {
        for update in updates {
            s.apply_update(update);
        }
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

/// Applies a named scene for snapshots and tests.
pub fn apply_scene(s: &mut LessState, scene: Scene) {
    match scene {
        Scene::Default | Scene::Onboarding => {}
        Scene::OnboardingError => {
            s.draft_username.replace_text("ab");
            s.onboarding_error = Some(i18n::username_error(s.lang, less_core::UsernameError::Length).to_string());
        }
        Scene::Home => {
            s.ensure_demo_profile();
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
    }
}


#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(state.logs.iter().any(|log| log.message.contains("player log line 9")));
    }
}
