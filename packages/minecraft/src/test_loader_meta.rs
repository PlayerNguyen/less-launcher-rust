use super::*;

#[test]
fn parses_versions_from_maven_metadata() {
    let xml = "<metadata><versioning><versions><version>1.2.3</version><version>1.10.0</version></versions></versioning></metadata>";
    assert_eq!(parse_maven_versions(xml), vec!["1.2.3", "1.10.0"]);
}

#[test]
fn sorts_versions_naturally_newest_first() {
    let mut versions = vec!["21.4.9".into(), "21.4.161".into(), "21.4.22".into()];
    sort_newest_first(&mut versions);
    assert_eq!(versions, vec!["21.4.161", "21.4.22", "21.4.9"]);
}

#[test]
fn normalizes_prefixed_loader_versions_and_rejects_unsafe_tokens() {
    assert_eq!(
        normalize_loader_version("1.20.1-47.1.106", &["1.20.1-"]).unwrap(),
        "47.1.106"
    );
    assert_eq!(
        normalize_loader_version("21.4.161", &[]).unwrap(),
        "21.4.161"
    );
    assert!(normalize_loader_version("../1.0", &[]).is_err());
}
