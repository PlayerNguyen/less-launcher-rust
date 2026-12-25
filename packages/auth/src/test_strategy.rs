use std::sync::atomic::AtomicBool;

use super::*;

#[test]
fn offline_authenticator_is_usable_as_strategy() {
    let authenticator: Box<dyn AccountAuthenticator> =
        Box::new(OfflineAuthenticator::new("Steve", "uuid-steve"));
    let info = authenticator
        .authenticate(&AtomicBool::new(false), &NoopAuthObserver)
        .unwrap();
    assert_eq!(info.username, "Steve");
}
