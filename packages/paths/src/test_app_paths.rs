use super::*;

fn temp_root(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "less-paths-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

#[test]
fn creates_standard_layout_under_root() {
    let root = temp_root("layout");
    let paths = AppPaths::from_root(&root).unwrap();
    for dir in [
        paths.versions_dir(),
        paths.libraries_dir(),
        paths.assets_dir(),
        paths.runtime_dir(),
        paths.instances_dir(),
        paths.cache_tmp_dir(),
        paths.logs_dir(),
    ] {
        assert!(dir.is_dir(), "missing {}", dir.display());
        assert!(dir.starts_with(&root));
    }
    let game = paths.game_dir("vanilla-1214").unwrap();
    assert_eq!(game, root.join("instances/vanilla-1214"));
    let scratch = paths.scratch_path("download");
    assert!(scratch.starts_with(root.join("cache/tmp")));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn unwritable_root_reports_clear_error() {
    let root = temp_root("file-as-dir");
    fs::write(&root, b"not a directory").unwrap();
    let err = AppPaths::from_root(&root).unwrap_err();
    let message = err.to_string();
    assert!(
        message.contains("not writable")
            || message.contains("i/o error")
            || message.contains("File exists"),
        "unexpected error: {message}"
    );
    let _ = fs::remove_file(&root);
}
