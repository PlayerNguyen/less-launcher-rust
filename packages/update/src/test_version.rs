use super::*;

#[test]
fn parses_tags_with_prefix_and_suffixes() {
    let version = Version::parse("v1.2.3").unwrap();
    assert_eq!(version.to_string(), "1.2.3");
    assert!(!version.is_prerelease());
    assert_eq!(Version::parse("1.2.3").unwrap(), version);
    assert_eq!(Version::parse("V0.0.1").unwrap().to_string(), "0.0.1");
    assert_eq!(
        Version::parse("v1.2.3-rc.1+build.9").unwrap().to_string(),
        "1.2.3-rc.1"
    );
    assert!(Version::parse("v0.1.0-rc.1").unwrap().is_prerelease());
    assert_eq!(Version::parse("  v2.0.0  ").unwrap().to_string(), "2.0.0");
}

#[test]
fn rejects_invalid_versions() {
    for raw in [
        "",
        "v1",
        "1.2",
        "1.2.x",
        "1.2.3-",
        "1.2.3-rc..1",
        "1.2.3-rc !",
    ] {
        assert!(
            Version::parse(raw).is_err(),
            "expected {raw:?} to be rejected"
        );
    }
}

#[test]
fn orders_versions_and_prereleases() {
    let ascending = [
        "0.0.1",
        "0.0.2",
        "0.1.0",
        "1.0.0-alpha",
        "1.0.0-alpha.1",
        "1.0.0-alpha.beta",
        "1.0.0-beta",
        "1.0.0-beta.2",
        "1.0.0-beta.11",
        "1.0.0-rc.1",
        "1.0.0",
    ];
    for pair in ascending.windows(2) {
        let left = Version::parse(pair[0]).unwrap();
        let right = Version::parse(pair[1]).unwrap();
        assert!(left < right, "expected {} < {}", pair[0], pair[1]);
    }
}

#[test]
fn detects_available_updates() {
    assert!(is_update_available("0.0.1", "v0.0.2").unwrap());
    assert!(is_update_available("0.1.0", "v0.2.0").unwrap());
    assert!(!is_update_available("0.0.1", "v0.0.1").unwrap());
    assert!(!is_update_available("0.2.0", "v0.1.9").unwrap());
    assert!(!is_update_available("0.1.0", "v0.1.0-rc.1").unwrap());
    assert!(is_update_available("0.1.0-rc.1", "v0.1.0").unwrap());
    assert!(
        Version::parse("0.1.0")
            .unwrap()
            .is_newer_than(&Version::parse("0.0.9").unwrap())
    );
    assert!(is_update_available("not-semver", "v0.1.0").is_err());
}
