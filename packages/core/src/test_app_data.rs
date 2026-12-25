use super::*;

fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: std::collections::HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect();
    move |key: &str| map.get(key).cloned()
}

#[test]
fn resolves_platform_directories() {
    assert_eq!(
        resolve_app_data_dir(
            AppPlatform::Windows,
            env(&[("APPDATA", r"C:\Users\Steve\AppData\Roaming")])
        )
        .unwrap(),
        PathBuf::from(r"C:\Users\Steve\AppData\Roaming").join(APP_DIR_NAME)
    );
    assert_eq!(
        resolve_app_data_dir(AppPlatform::MacOs, env(&[("HOME", "/Users/steve")])).unwrap(),
        PathBuf::from("/Users/steve")
            .join("Library")
            .join("Application Support")
            .join(APP_DIR_NAME)
    );
    assert_eq!(
        resolve_app_data_dir(
            AppPlatform::Linux,
            env(&[("XDG_DATA_HOME", "/home/steve/.local/share")])
        )
        .unwrap(),
        PathBuf::from("/home/steve/.local/share").join(APP_DIR_NAME)
    );
    assert_eq!(
        resolve_app_data_dir(AppPlatform::Linux, env(&[("HOME", "/home/steve")])).unwrap(),
        PathBuf::from("/home/steve")
            .join(".local")
            .join("share")
            .join(APP_DIR_NAME)
    );
}
