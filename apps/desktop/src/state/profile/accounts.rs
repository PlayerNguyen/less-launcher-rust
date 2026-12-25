//! Adding and switching accounts.

use less_core::{Account, LogLevel};
use less_i18n::{self as i18n, Key};
use rune::Tx;

use crate::state::{LessState, ToastKind};

impl LessState {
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
        if kind == less_core::AccountKind::Microsoft {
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
        if kind == less_core::AccountKind::Microsoft {
            self.add_log(
                LogLevel::Info,
                format!("[Auth] Added Microsoft account {username} (device-code sign-in at launch)"),
            );
        } else {
            self.add_log(
                LogLevel::Info,
                format!("[Auth] Added offline account {username}"),
            );
        }
        self.toast(
            i18n::tf(self.lang, Key::ToastAccountAdded, &[("name", &username)]),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }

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
        self.add_log(
            LogLevel::Info,
            format!("[Auth] Switched active account to {username}"),
        );
        self.toast(
            i18n::tf(self.lang, Key::ToastAccountSwitched, &[("name", &username)]),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }
}
