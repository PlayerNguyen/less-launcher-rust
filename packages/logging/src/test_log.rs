use super::*;

fn temp_root(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "less-logging-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

#[test]
fn creates_file_and_appends_area_prefixed_lines() {
    let root = temp_root("factory");
    let factory = LogFactory::new(root.join("logs/client.log")).unwrap();
    let launcher = factory.create("[Launcher]");
    let game = factory.create("Game");
    launcher.info("hello");
    game.warn("stderr line");
    assert_eq!(game.format("stderr line"), "[Game] stderr line");
    let text = fs::read_to_string(factory.path()).unwrap();
    assert_eq!(
        text,
        "[INFO] [Launcher] hello\n[WARN] [Game] stderr line\n"
    );
    let _ = fs::remove_dir_all(&root);
}
