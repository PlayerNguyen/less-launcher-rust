use super::*;

#[test]
fn formats_versions_for_each_environment() {
    assert_eq!(format_display_version("1.2.3", "production"), "v1.2.3");
    assert_eq!(format_display_version("v1.2.3", "prod"), "v1.2.3");
    assert_eq!(format_display_version("1.2.3", "development"), "v1.2.3-dev");
    assert_eq!(format_display_version("1.2.3", "debug"), "v1.2.3-dev");
    assert_eq!(format_display_version("1.2.3", "staging"), "v1.2.3-staging");
    assert_eq!(format_display_version("1.2.3", " QA Preview "), "v1.2.3-qa-preview");
    assert_eq!(format_display_version("v1.2.3-beta.1", "release"), "v1.2.3-beta.1");
    assert_eq!(format_display_version("", "production"), "v0.0.0");
}

#[test]
fn normalizes_version_and_environment_inputs() {
    assert_eq!(normalize_version("  v1.0.0  "), "1.0.0");
    assert_eq!(normalize_version("V2.0.0"), "2.0.0");
    assert_eq!(normalize_version("1.0.0"), "1.0.0");
    assert_eq!(normalize_environment("dev"), "development");
    assert_eq!(normalize_environment("Stage"), "staging");
    assert_eq!(normalize_environment("production"), "production");
    assert_eq!(normalize_environment("my env!"), "my-env");
}

#[test]
fn compile_time_metadata_is_consistent() {
    assert!(!version().is_empty());
    assert!(!build_env().is_empty());
    assert!(display().starts_with('v'));
    assert_eq!(display(), format_display_version(version(), build_env()));
    if let Ok(raw) = std::env::var("LESS_LAUNCHER_VERSION") {
        assert_eq!(version(), normalize_version(&raw));
    }
    if let Ok(raw) = std::env::var("LESS_LAUNCHER_BUILD_ENV") {
        assert_eq!(build_env(), normalize_environment(&raw));
    }
}
