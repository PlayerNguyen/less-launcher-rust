use super::*;

#[test]
fn safe_join_rejects_traversal_and_absolute_paths() {
    let root = Path::new("/data/LessLauncher");
    assert_eq!(
        safe_join(root, "libraries/a/b.jar").unwrap(),
        root.join("libraries/a/b.jar")
    );
    assert!(safe_join(root, "../outside").is_err());
    assert!(safe_join(root, "libraries/../../outside").is_err());
    assert!(safe_join(root, "/etc/passwd").is_err());
    assert!(safe_join(root, "").is_err());
    assert!(safe_join(root, ".").is_err());
    assert!(safe_component("a/b", "instance").is_err());
    assert!(safe_component("..", "instance").is_err());
}
