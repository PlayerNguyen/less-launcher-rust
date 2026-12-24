//! Application state, actions and timer polling.

use std::time::Duration;

use less_core::{
    Account, AccountKind, DEFAULT_RAM_GB, Instance, Loader, LogEntry, LogFilter, LogLevel, Modpack,
    ModpackFilter, Nav, seed_accounts, seed_logs, validate_username,
};
use less_i18n::{self as i18n, Key, Lang};
use less_launch::{LaunchPhase, LaunchSession};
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
    AddAccountDialog,
    Launching,
    Running,
    MenuOpen,
    EmptyConsole,
}

pub struct LessState {
    pub lang: Lang,
    pub lang_select_open: bool,
    pub onboarded: bool,
    pub onboarding_error: Option<String>,
    pub nav: Nav,
    pub instances: Vec<Instance>,
    pub selected_instance: String,
    pub modpacks: Vec<Modpack>,
    pub installed_packs: Vec<String>,
    pub modpack_filter: ModpackFilter,
    pub modpack_query: TextEdit,
    pub accounts: Vec<Account>,
    pub active_account: usize,
    pub logs: Vec<LogEntry>,
    pub log_filter: LogFilter,
    pub instance_query: TextEdit,
    pub java_path: TextEdit,
    pub jvm_args: TextEdit,
    pub res_width: TextEdit,
    pub res_height: TextEdit,
    pub auto_console: bool,
    pub launch: LaunchSession,
    pub clock: f64,
    pub toast_seq: u64,
    pub toasts: Vec<Toast>,
    pub instance_menu_open: bool,
    pub dialog: Dialog,
    pub dialog_error: Option<String>,
    pub draft_name: TextEdit,
    pub draft_version: TextEdit,
    pub draft_loader: Loader,
    pub draft_username: TextEdit,
    pub draft_account_kind: AccountKind,
    pub next_instance_seq: u32,
    pub next_account_seq: u32,
}

impl Default for LessState {
    fn default() -> Self {
        let defaults = less_core::AppSettings::default();
        let mut java_path = TextEdit::default();
        java_path.replace_text(&defaults.java_path);
        let mut jvm_args = TextEdit::default();
        jvm_args.replace_text(&defaults.jvm_args);
        let mut res_width = TextEdit::default();
        res_width.replace_text(&defaults.width.to_string());
        let mut res_height = TextEdit::default();
        res_height.replace_text(&defaults.height.to_string());
        let lang = Lang::Vi;
        let instances = i18n::seed_instances(lang);
        let selected_instance = instances[0].id.clone();
        LessState {
            lang,
            lang_select_open: false,
            onboarded: false,
            onboarding_error: None,
            nav: Nav::Home,
            instances,
            selected_instance,
            modpacks: i18n::seed_modpacks(lang),
            installed_packs: Vec::new(),
            modpack_filter: ModpackFilter::All,
            modpack_query: TextEdit::default(),
            accounts: Vec::new(),
            active_account: 0,
            logs: seed_logs(),
            log_filter: LogFilter::All,
            instance_query: TextEdit::default(),
            java_path,
            jvm_args,
            res_width,
            res_height,
            auto_console: defaults.auto_open_console,
            launch: LaunchSession::new(),
            clock: 0.0,
            toast_seq: 0,
            toasts: Vec::new(),
            instance_menu_open: false,
            dialog: Dialog::None,
            dialog_error: None,
            draft_name: TextEdit::default(),
            draft_version: TextEdit::default(),
            draft_loader: Loader::Vanilla,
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

impl LessState {
    /// Gives demo/test states the sample accounts without going through onboarding.
    pub fn ensure_demo_profile(&mut self) {
        if self.onboarded {
            return;
        }
        self.accounts = seed_accounts();
        self.active_account = 0;
        self.next_account_seq = 3;
        self.onboarded = true;
        self.onboarding_error = None;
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
        self.add_log(LogLevel::Info, format!("[Auth] Created profile {username} (Offline)"));
        self.toast(
            i18n::tf(self.lang, Key::ToastWelcome, &[("name", &username)]),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }

    /// Switches the interface language and refreshes localized seed content.
    pub fn set_lang(&mut self, lang: Lang, tx: &mut Tx) {
        if self.lang == lang {
            return;
        }
        self.lang = lang;
        self.lang_select_open = false;
        let localized = i18n::seed_instances(lang);
        for inst in &mut self.instances {
            if let Some(seed) = localized.iter().find(|s| s.id == inst.id) {
                inst.name = seed.name.clone();
                inst.description = seed.description.clone();
                inst.last_played = seed.last_played.clone();
            }
        }
        self.modpacks = i18n::seed_modpacks(lang);
        self.toast(i18n::tr(lang, Key::ToastLanguageChanged), ToastKind::Success);
        self.arm_timers(tx);
    }

    pub fn selected_index(&self) -> usize {
        self.instances
            .iter()
            .position(|i| i.id == self.selected_instance)
            .unwrap_or(0)
    }

    pub fn selected_instance(&self) -> &Instance {
        &self.instances[self.selected_index()]
    }

    pub fn selected_instance_mut(&mut self) -> &mut Instance {
        let idx = self.selected_index();
        &mut self.instances[idx]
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
        if self.launch.phase().is_busy() || !self.toasts.is_empty() {
            tx.wake_after(Duration::from_millis(120));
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
        self.selected_instance_mut().ram_gb = ram;
    }

    pub fn toggle_auto_console(&mut self, tx: &mut Tx) {
        self.auto_console = !self.auto_console;
        let state = if self.auto_console { "enabled" } else { "disabled" };
        self.add_log(LogLevel::Info, format!("[Settings] Auto-open console {state}"));
        self.toast(i18n::tr(self.lang, Key::ToastSettingsSaved), ToastKind::Success);
        self.arm_timers(tx);
    }

    // --- Launch ---

    fn apply_update(&mut self, update: less_launch::LaunchUpdate) {
        let finished = update.phase == LaunchPhase::Running;
        self.add_log(update.level, update.message);
        if finished {
            let name = self.launch.instance_name().to_string();
            self.toast(
                i18n::tf(self.lang, Key::ToastLaunched, &[("name", &name)]),
                ToastKind::Success,
            );
        }
    }

    pub fn handle_launch(&mut self, tx: &mut Tx) {
        let phase = self.launch.phase();
        if phase.is_busy() {
            return;
        }
        if phase.is_running() {
            if let Some(update) = self.launch.stop() {
                self.add_log(update.level, update.message);
            }
            self.toast(i18n::tr(self.lang, Key::ToastStopped), ToastKind::Info);
            self.arm_timers(tx);
            return;
        }
        let inst = self.selected_instance().clone();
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
        self.active_account = index;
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
                self.draft_name.replace_text("");
                self.draft_version.replace_text("1.21.4");
                self.draft_loader = Loader::Vanilla;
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
    }

    pub fn cycle_draft_loader(&mut self) {
        self.draft_loader = self.draft_loader.next();
    }

    pub fn cycle_draft_account_kind(&mut self) {
        self.draft_account_kind = match self.draft_account_kind {
            AccountKind::Offline => AccountKind::Microsoft,
            AccountKind::Microsoft => AccountKind::Offline,
        };
    }

    pub fn submit_create_instance(&mut self, tx: &mut Tx) {
        let name = self.draft_name.text.trim().to_string();
        if name.is_empty() {
            self.dialog_error = Some(i18n::tr(self.lang, Key::ErrInstanceNameEmpty).into());
            return;
        }
        let version = match self.draft_version.text.trim() {
            "" => "1.21.4".to_string(),
            v => v.to_string(),
        };
        let id = format!("custom-{}", self.next_instance_seq);
        self.next_instance_seq += 1;
        let loader = self.draft_loader;
        let instance = Instance {
            id: id.clone(),
            name: name.clone(),
            version: version.clone(),
            loader,
            ram_gb: DEFAULT_RAM_GB,
            playtime_hours: 0.0,
            last_played: i18n::tr(self.lang, Key::InstanceNeverPlayed).into(),
            description: i18n::tr(self.lang, Key::InstanceNewDescription).into(),
        };
        self.instances.push(instance);
        self.selected_instance = id;
        self.close_dialog();
        self.add_log(
            LogLevel::Info,
            format!("[Launcher] Created instance {name} (Minecraft {version}, {loader})"),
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
        self.accounts.push(account);
        self.active_account = self.accounts.len() - 1;
        self.close_dialog();
        if kind == AccountKind::Microsoft {
            self.add_log(
                LogLevel::Info,
                format!("[Auth] Added Microsoft account {username} (OAuth simulated in MVP)"),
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

/// Called at the start of every frame. Returns true only when visible state changed.
pub fn poll(s: &mut LessState, t: f64, tx: &mut Tx) -> bool {
    s.clock = t;
    let mut dirty = false;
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
        Scene::AddAccountDialog => {
            s.ensure_demo_profile();
            s.nav = Nav::Accounts;
            s.open_dialog(Dialog::AddAccount);
        }
        Scene::Launching => {
            s.ensure_demo_profile();
            let inst = s.selected_instance().clone();
            if let Some(update) = s.launch.begin(0.0, &inst) {
                s.apply_update(update);
            }
        }
        Scene::Running => {
            s.ensure_demo_profile();
            let inst = s.selected_instance().clone();
            if let Some(update) = s.launch.begin(0.0, &inst) {
                s.apply_update(update);
            }
            for update in s.launch.poll(10.0) {
                s.apply_update(update);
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
    }
}
