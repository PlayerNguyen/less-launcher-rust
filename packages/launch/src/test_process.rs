use less_minecraft::{AuthInfo, LaunchCommand, LaunchOptions, LaunchPaths};

use super::*;

fn temp_game_dir() -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!(
        "less-launch-process-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn spawn_and_wait(command: LaunchCommand, root: &std::path::Path) -> (ProcessExit, Vec<String>) {
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};

    let slot: ChildSlot = Arc::new(Mutex::new(None));
    let (tx, rx) = std::sync::mpsc::channel();
    let running = spawn_game(&command, root, slot, tx, None).unwrap();
    let exit = running
        .wait(Arc::new(AtomicBool::new(false)))
        .unwrap()
        .unwrap();
    let mut messages = Vec::new();
    while let Ok(update) = rx.try_recv() {
        messages.push(update.message);
    }
    (exit, messages)
}

#[cfg(unix)]
#[test]
fn spawns_directly_and_streams_both_output_streams() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    let root = temp_game_dir();
    let script = root.join("fake-java");
    fs::write(
        &script,
        "#!/bin/sh\necho \"out:$@\"\necho \"err-line\" >&2\nexit 3\n",
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    let command = LaunchCommand {
        java: script,
        jvm_args: vec![],
        main_class: "Main".into(),
        game_args: vec!["arg1".into()],
        classpath: Vec::new(),
    };
    let (exit, messages) = spawn_and_wait(command, &root);
    assert_eq!(exit.code, Some(3));
    assert!(!exit.success);
    assert!(
        messages
            .iter()
            .any(|m| m.contains("out:") && m.contains("arg1"))
    );
    assert!(messages.iter().any(|m| m.contains("err-line")));
    let _ = fs::remove_dir_all(&root);
}

#[cfg(windows)]
#[test]
fn spawns_without_console_window_and_streams_output() {
    use std::fs;
    use std::path::PathBuf;

    let root = temp_game_dir();
    let command = LaunchCommand {
        java: PathBuf::from("cmd.exe"),
        jvm_args: vec!["/C".into(), "echo".into(), "out".into()],
        main_class: "Main".into(),
        game_args: vec!["arg1".into()],
        classpath: Vec::new(),
    };
    let (exit, messages) = spawn_and_wait(command, &root);
    assert!(exit.success);
    assert!(
        messages
            .iter()
            .any(|m| m.contains("out") && m.contains("arg1"))
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn exit_descriptions_include_codes() {
    assert_eq!(
        ProcessExit {
            code: Some(0),
            success: true
        }
        .describe(),
        "exited normally with code 0"
    );
    assert_eq!(
        ProcessExit {
            code: Some(1),
            success: false
        }
        .describe(),
        "exited with code 1"
    );
}

#[allow(dead_code)]
fn _launch_options_compile(paths: LaunchPaths) -> LaunchOptions {
    LaunchOptions::new("1.21.4", paths).with_auth(AuthInfo::offline("Steve", "uuid"))
}
