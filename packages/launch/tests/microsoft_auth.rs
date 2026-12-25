//! Microsoft device-code authentication against a local mock HTTP server.

use std::collections::HashMap;
use std::sync::atomic::AtomicBool;

use less_core::{Account, AccountKind};
use less_launch::auth::{
    MicrosoftAuthenticator, auth_for_account,
};
use less_launch::download::HttpClient;

mod common;
use common::MockServer;
use less_launch::{LaunchAuth, MicrosoftAuthConfig};

#[test]
fn device_code_flow_authenticates_xbox_xsts_minecraft_and_profile() {
    let server = MockServer::start(|base| {
        let mut routes = HashMap::new();
        routes.insert(
            "/device".to_string(),
            serde_json::json!({
                "device_code": "device-123",
                "user_code": "ABCD-EFGH",
                "verification_uri": format!("{base}/verify"),
                "expires_in": 60,
                "interval": 0,
                "message": "Enter ABCD-EFGH"
            })
            .to_string()
            .into_bytes(),
        );
        routes.insert(
            "/token".to_string(),
            serde_json::json!({
                "access_token": "ms-access-token",
                "refresh_token": "ms-refresh-token",
                "expires_in": 3600,
                "token_type": "Bearer"
            })
            .to_string()
            .into_bytes(),
        );
        routes.insert(
            "/xbox".to_string(),
            serde_json::json!({
                "Token": "xbl-token",
                "DisplayClaims": { "xui": [{ "uhs": "uhs-123" }] }
            })
            .to_string()
            .into_bytes(),
        );
        routes.insert(
            "/xsts".to_string(),
            serde_json::json!({
                "Token": "xsts-token",
                "DisplayClaims": { "xui": [{ "uhs": "uhs-123" }] }
            })
            .to_string()
            .into_bytes(),
        );
        routes.insert(
            "/minecraft".to_string(),
            serde_json::json!({ "access_token": "mc-access-token", "expires_in": 3600 })
                .to_string()
                .into_bytes(),
        );
        routes.insert(
            "/profile".to_string(),
            serde_json::json!({ "id": "uuid-alex", "name": "Alex" })
                .to_string()
                .into_bytes(),
        );
        routes
    });
    let base = server.base_url.clone();
    let config = MicrosoftAuthConfig {
        client_id: "test-client".into(),
        device_code_url: format!("{base}/device"),
        token_url: format!("{base}/token"),
        xbox_live_url: format!("{base}/xbox"),
        xsts_url: format!("{base}/xsts"),
        minecraft_login_url: format!("{base}/minecraft"),
        minecraft_profile_url: format!("{base}/profile"),
    };
    let authenticator = MicrosoftAuthenticator::new(HttpClient::new(), config);
    let mut shown_code = None;
    let session = authenticator
        .authenticate_device_code(
            |device| {
                shown_code = Some(device.user_code.clone());
                assert_eq!(device.device_code, "device-123");
            },
            &AtomicBool::new(false),
        )
        .unwrap();
    assert_eq!(shown_code.as_deref(), Some("ABCD-EFGH"));
    assert_eq!(session.username, "Alex");
    assert_eq!(session.uuid, "uuid-alex");
    assert_eq!(session.access_token, "mc-access-token");
    assert_eq!(session.refresh_token, "ms-refresh-token");

}

#[test]
fn account_mapping_uses_offline_credentials_or_device_flow() {
    let offline = Account::offline(1, "Steve");
    assert_eq!(
        auth_for_account(&offline),
        LaunchAuth::offline("Steve", &offline.uuid)
    );
    let microsoft = Account {
        id: "acc-ms".into(),
        username: "Alex".into(),
        kind: AccountKind::Microsoft,
        uuid: "uuid-alex".into(),
    };
    assert_eq!(auth_for_account(&microsoft), LaunchAuth::MicrosoftDeviceFlow);
}
