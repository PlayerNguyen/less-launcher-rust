//! Finalizing a successful Microsoft sign-in into a persisted profile.

use std::time::{SystemTime, UNIX_EPOCH};

use less_core::{Account, AccountKind, LogLevel};
use less_i18n::{self as i18n, Key};
use less_launch::MicrosoftSession;

use crate::state::{LessState, ToastKind};

pub(super) fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

impl LessState {
    pub(super) fn finish_microsoft_login(&mut self, session: MicrosoftSession) {
        let id = self.allocate_account_seq();
        let expires_at = if session.expires_in > 0 {
            now_unix().saturating_add(session.expires_in)
        } else {
            0
        };
        let account = Account {
            id: format!("acc-custom-{id}"),
            username: session.username.clone(),
            kind: AccountKind::Microsoft,
            uuid: session.uuid.clone(),
            access_token: session.access_token,
            refresh_token: session.refresh_token,
            xuid: session.xuid,
            client_id: self.launch_microsoft.client_id.trim().to_string(),
            token_expires_at: expires_at,
        };
        self.sync_general_config();
        self.sync_active_settings();
        self.sync_active_instances();
        self.accounts.push(account);
        self.active_account = self.accounts.len() - 1;
        self.load_active_instances();
        self.load_active_settings();
        self.sync_active_settings();
        self.persist_profiles();
        self.close_dialog();
        self.add_log(
            LogLevel::Info,
            format!("[Auth] Signed in as {} ({})", session.username, session.uuid),
        );
        self.toast(
            i18n::tf(self.lang, Key::ToastAccountAdded, &[("name", &session.username)]),
            ToastKind::Success,
        );
    }
}
