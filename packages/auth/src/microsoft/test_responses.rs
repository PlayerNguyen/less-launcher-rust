use super::*;

#[test]
fn xbox_response_extracts_user_hash() {
    let response: XboxAuthResponse = serde_json::from_value(serde_json::json!({
        "Token": "xbl-token",
        "DisplayClaims": { "xui": [{ "uhs": "uhs-123" }] }
    }))
    .unwrap();
    assert_eq!(response.user_hash(), Some("uhs-123"));
}
