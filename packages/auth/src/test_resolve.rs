use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use less_core::LogLevel;
use less_http_client::HttpClient;

use super::*;

#[derive(Default)]
struct RecordingObserver {
    lines: Mutex<Vec<String>>,
}

impl AuthObserver for RecordingObserver {
    fn log(&self, _level: LogLevel, message: &str) {
        self.lines.lock().unwrap().push(message.to_string());
    }
}

#[test]
fn offline_auth_builds_legacy_auth_info() {
    let observer = RecordingObserver::default();
    let info = resolve_auth(
        &HttpClient::new(),
        &LaunchAuth::offline("Steve", "uuid-steve"),
        &MicrosoftAuthConfig::default(),
        &AtomicBool::new(false),
        &observer,
    )
    .unwrap();
    assert_eq!(info.username, "Steve");
    assert_eq!(info.uuid, "uuid-steve");
    assert_eq!(info.user_type, "legacy");
    assert_eq!(info.access_token, "0");
}

#[test]
fn microsoft_auth_builds_msa_auth_info() {
    let observer = RecordingObserver::default();
    let info = resolve_auth(
        &HttpClient::new(),
        &LaunchAuth::Microsoft {
            username: "Alex".into(),
            uuid: "uuid-alex".into(),
            access_token: "token".into(),
            refresh_token: String::new(),
            xuid: "xuid-1".into(),
            client_id: "client".into(),
            expires_at: 0,
        },
        &MicrosoftAuthConfig::default(),
        &AtomicBool::new(false),
        &observer,
    )
    .unwrap();
    assert_eq!(info.user_type, "msa");
    assert_eq!(info.access_token, "token");
    assert_eq!(info.xuid, "xuid-1");
    assert_eq!(info.client_id, "client");
}
