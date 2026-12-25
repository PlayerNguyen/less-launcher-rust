use less_http_client::HttpClient;

use super::*;
use crate::MicrosoftAuthConfig;

#[test]
fn device_flow_requires_client_id() {
    let mut config = MicrosoftAuthConfig::default();
    config.client_id.clear();
    let authenticator = MicrosoftAuthenticator::new(HttpClient::new(), config);
    let err = authenticator.request_device_code().unwrap_err();
    assert!(err.to_string().contains("client id"));
}
