use less_minecraft::{AuthInfo, LaunchOptions, LaunchPaths};

use super::*;

#[cfg(unix)]
#[test]
fn spawns_directly_and_streams_both_output_streams() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};

    use less_minecraft::LaunchCommand;
    let root = std::env::temp_dir().join(format!(
        "less-launch-process-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&root).unwrap();
    let script = root.join("fake-java");
    fs::write(
        &script,
        "#!/bin/sh\necho \"out:$@\"\necho \"err-line\" >&2\nexit 3\n",
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    let slot: ChildSlot = Arc::new(Mutex::new(None));
    let (tx, rx) = std::sync::mpsc::channel();
    let command = LaunchCommand {
        java: script,
        jvm_args: vec![],
        main_class: "Main".into(),
        game_args: vec!["arg1".into()],
        classpath: Vec::new(),
    };
    let running = spawn_game(&command, &root, slot.clone(), tx, None).unwrap();
    let exit = running
        .wait(Arc::new(AtomicBool::new(false)))
        .unwrap()
        .unwrap();
    assert_eq!(exit.code, Some(3));
    assert!(!exit.success);
    let mut messages = Vec::new();
    while let Ok(update) = rx.try_recv() {
        messages.push(update.message);
    }
    assert!(messages.iter().any(|m| m.contains("out:") && m.contains("arg1")));
    assert!(messages.iter().any(|m| m.contains("err-line")));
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
