use less_error::Result;

use super::*;

#[test]
fn verification_rejects_bad_checksums() {
    let err = validate_sha1("https://example.invalid/a", "aaa", "bbb").unwrap_err();
    assert!(err.to_string().contains("sha1 mismatch"));
    assert!(validate_sha1("https://example.invalid/a", "AAA", "aAa").is_ok());
}

fn validate_sha1(url: &str, expected: &str, actual: &str) -> Result<()> {
    verify_checksum(
        &ChecksumKind::Sha1(Some(expected.to_string())),
        actual,
        "",
        url,
    )
}
