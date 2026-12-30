//! Microsoft device-code sign-in job lifecycle and polling.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use less_core::LogLevel;
use less_error::Error;
use less_http_client::HttpClient;
use less_i18n::{self as i18n, Key};
use less_launch::{MicrosoftAuthenticator, MicrosoftSession};
use rune::Tx;

use crate::state::{LessState, MicrosoftLoginJob};

fn take_slot<T>(slot: &Arc<Mutex<Option<T>>>) -> Option<T> {
    match slot.lock() {
        Ok(mut guard) => guard.take(),
        Err(poisoned) => poisoned.into_inner().take(),
    }
}

impl LessState {
    /// Starts the real Microsoft device-code sign-in on a background thread.
    pub fn start_microsoft_login(&mut self, tx: &mut Tx) {
        if self.microsoft_login.is_some() {
            return;
        }
        self.dialog_error = None;
        self.microsoft_login_code = None;
        if self.launch_microsoft.client_id.trim().is_empty() {
            self.dialog_error = Some(i18n::tr(self.lang, Key::ErrMicrosoftClientIdMissing).to_string());
            return;
        }
        let authenticator = MicrosoftAuthenticator::new(
            HttpClient::new(),
            self.launch_microsoft.clone(),
        );
        let result: Arc<Mutex<Option<std::result::Result<MicrosoftSession, String>>>> =
            Arc::new(Mutex::new(None));
        let code: Arc<Mutex<Option<less_launch::DeviceCodeResponse>>> =
            Arc::new(Mutex::new(None));
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_result = result.clone();
        let worker_code = code.clone();
        let worker_cancel = cancel.clone();
        std::thread::spawn(move || {
            let outcome = (|| -> less_error::Result<MicrosoftSession> {
                let device = authenticator.request_device_code()?;
                if worker_cancel.load(Ordering::SeqCst) {
                    return Err(Error::Other("Microsoft sign-in cancelled".into()));
                }
                if let Ok(mut guard) = worker_code.lock() {
                    *guard = Some(device.clone());
                }
                let token = authenticator.wait_for_device_token(&device, &worker_cancel)?;
                if worker_cancel.load(Ordering::SeqCst) {
                    return Err(Error::Other("Microsoft sign-in cancelled".into()));
                }
                authenticator.session_from_ms_token(token, &worker_cancel)
            })()
            .map_err(|error| error.to_string());
            if let Ok(mut guard) = worker_result.lock() {
                *guard = Some(outcome);
            }
        });
        self.microsoft_login = Some(MicrosoftLoginJob { result, code, cancel });
        self.add_log(LogLevel::Info, "[Auth] Requesting Microsoft device code...");
        self.arm_timers(tx);
    }

    /// Cancels an in-progress Microsoft sign-in and clears the shown code.
    pub fn cancel_microsoft_login(&mut self, tx: &mut Tx) {
        if self.microsoft_login.is_none() {
            return;
        }
        self.stop_microsoft_login();
        self.dialog_error = None;
        self.add_log(LogLevel::Info, "[Auth] Cancelled Microsoft sign-in");
        self.arm_timers(tx);
    }

    pub(crate) fn stop_microsoft_login(&mut self) {
        if let Some(job) = self.microsoft_login.take() {
            job.cancel.store(true, Ordering::SeqCst);
            self.microsoft_login_code = None;
        }
    }

    /// Polls the background device-code job and applies code/results to the dialog.
    pub(crate) fn poll_microsoft_login(&mut self, tx: &mut Tx) -> bool {
        let Some(job) = &self.microsoft_login else {
            return false;
        };
        let code_slot = job.code.clone();
        let result_slot = job.result.clone();
        if let Some(device) = take_slot(&code_slot) {
            let _ = tx.open_url_redacted(&device.verification_uri);
            self.add_log(
                LogLevel::Warn,
                format!(
                    "[Auth] Open {} and enter code {}",
                    device.verification_uri, device.user_code
                ),
            );
            self.microsoft_login_code = Some(device);
            return true;
        }
        let Some(result) = take_slot(&result_slot) else {
            return false;
        };
        self.microsoft_login = None;
        self.microsoft_login_code = None;
        match result {
            Ok(session) => self.finish_microsoft_login(session),
            Err(error) => {
                let message = if error.to_ascii_lowercase().contains("expired") {
                    i18n::tr(self.lang, Key::ErrMicrosoftLoginExpired).to_string()
                } else {
                    i18n::tf(
                        self.lang,
                        Key::ErrMicrosoftLoginFailed,
                        &[("error", &error)],
                    )
                };
                self.dialog_error = Some(message.clone());
                self.add_log(LogLevel::Error, format!("[Auth] {message}"));
            }
        }
        true
    }
}
