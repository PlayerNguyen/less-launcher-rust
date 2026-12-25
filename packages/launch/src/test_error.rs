use super::*;

#[test]
fn detects_cancellation_errors() {
    let err = check_cancelled(|| true).unwrap_err();
    assert!(is_cancelled(&err));
    assert!(!is_cancelled(&Error::Other("other".into())));
    assert!(check_cancelled(|| false).is_ok());
}
