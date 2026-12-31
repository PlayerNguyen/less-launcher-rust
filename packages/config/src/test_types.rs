use super::*;

#[test]
fn update_prefs_defaults_and_legacy_config_fall_back() {
    let legacy: LauncherConfig = serde_json::from_str("{}").unwrap();
    assert!(!legacy.sidebar_compact);
    assert_eq!(legacy.updates, UpdatePrefs::default());
    assert!(legacy.updates.auto_check);
    assert_eq!(legacy.updates.check_interval_hours, 24);
    assert_eq!(legacy.updates.last_checked_at, None);
    assert_eq!(legacy.updates.last_seen_version, "");

    let mut config = LauncherConfig::default();
    config.updates.auto_check = false;
    config.updates.check_interval_hours = 0;
    config.updates.last_checked_at = Some(1_700_000_000);
    config.updates.last_seen_version = "0.1.0".into();
    let encoded = serde_json::to_string(&config).unwrap();
    let mut decoded: LauncherConfig = serde_json::from_str(&encoded).unwrap();
    assert!(!decoded.updates.auto_check);
    assert_eq!(decoded.updates.last_checked_at, Some(1_700_000_000));
    assert_eq!(decoded.updates.last_seen_version, "0.1.0");
    decoded.sanitize();
    assert_eq!(decoded.updates.check_interval_hours, 1);
}
