use super::*;

const DIGEST_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const DIGEST_B: &str = "BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB";

#[test]
fn parses_sha256sum_lines() {
    let text = format!(
        "# generated\n{DIGEST_A}  less-launcher-v0.2.0-windows-x64.zip\n{DIGEST_B} *less-launcher-v0.2.0-macos-universal.zip\nnot-a-digest  ignored.zip\n"
    );
    let checksums = parse_checksums(&text);
    let expected_b = DIGEST_B.to_ascii_lowercase();
    assert_eq!(checksums.len(), 2);
    assert_eq!(
        checksums
            .get("less-launcher-v0.2.0-windows-x64.zip")
            .map(String::as_str),
        Some(DIGEST_A)
    );
    assert_eq!(
        checksums
            .get("less-launcher-v0.2.0-macos-universal.zip")
            .map(String::as_str),
        Some(expected_b.as_str())
    );
    assert!(!checksums.contains_key("ignored.zip"));
}

#[test]
fn looks_up_checksum_or_errors() {
    let text = format!("{DIGEST_A}  archive.zip\n");
    assert_eq!(checksum_for(&text, "archive.zip").unwrap(), DIGEST_A);
    let error = checksum_for(&text, "other.zip").unwrap_err().to_string();
    assert!(error.contains("other.zip"));
}

#[test]
fn validates_sha256_hex_format() {
    assert!(is_sha256_hex(DIGEST_A));
    assert!(is_sha256_hex(&DIGEST_B.to_ascii_lowercase()));
    assert!(!is_sha256_hex("abc"));
    assert!(!is_sha256_hex(&format!("{DIGEST_A}0")));
    assert!(!is_sha256_hex(&format!("g{}", &DIGEST_A[1..])));
}
