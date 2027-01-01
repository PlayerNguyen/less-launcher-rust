//! End-to-end smoke tests: spawn the real `less-launcher` binary headlessly, verify app data
//! bootstrapping (`launcher.json`, `profile.json`) and render every scene to a PNG snapshot.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

use less_config::{ConfigStore, LauncherConfig};
use less_profile::{PROFILE_FILE_NAME, ProfileData, ProfileStore};

const BIN: &str = env!("CARGO_BIN_EXE_less-launcher");

const SCENES: &[&str] = &[
    "default",
    "onboarding",
    "profile-picker",
    "home",
    "home-empty",
    "onboarding-error",
    "instances",
    "discover",
    "discover-mods",
    "discover-list",
    "discover-loading",
    "accounts",
    "console",
    "settings",
    "settings-language-select",
    "settings-light",
    "settings-oled",
    "settings-instances",
    "settings-java",
    "settings-updates",
    "instance-settings",
    "titlebar-update-available",
    "titlebar-update-downloading",
    "release-notes-dialog",
    "create-dialog",
    "create-dialog-select",
    "create-dialog-loading",
    "create-dialog-offline",
    "create-dialog-error",
    "add-account-dialog",
    "launching",
    "launching-light",
    "running",
    "running-light",
    "menu-open",
    "empty-console",
    "compact-sidebar",
    "edit-dialog",
    "edit-dialog-advanced",
    "edit-dialog-error",
    "delete-dialog",
    "delete-dialog-light",
    "instance-actions-menu",
    "account-menu",
    "about-dialog",
    "logout-dialog",
    "delete-profile-dialog",
];

const WIDTH: u32 = 1360;
const HEIGHT: u32 = 860;

fn temp_root() -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("less-launcher-e2e-{}-{unique}", std::process::id()))
}

fn run_bin(args: &[&str], app_data_dir: &Path) -> Output {
    Command::new(BIN)
        .args(args)
        .env("LESS_LAUNCHER_DATA_DIR", app_data_dir)
        .output()
        .unwrap_or_else(|err| panic!("failed to spawn {BIN}: {err}"))
}

fn assert_png(path: &Path, scene: &str) {
    let bytes =
        fs::read(path).unwrap_or_else(|err| panic!("scene {scene}: cannot read PNG: {err}"));
    assert!(
        bytes.len() > 24,
        "scene {scene}: PNG too small ({} bytes)",
        bytes.len()
    );
    assert_eq!(
        &bytes[..8],
        &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a],
        "scene {scene}: invalid PNG signature"
    );
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    assert_eq!(
        (width, height),
        (WIDTH, HEIGHT),
        "scene {scene}: unexpected PNG dimensions {width}x{height}"
    );
}

#[test]
fn cli_lists_all_scenes() {
    let root = temp_root();
    let app_data = root.join("LessLauncher");
    let output = run_bin(&["--list-scenes"], &app_data);
    assert!(
        output.status.success(),
        "--list-scenes failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let listed: Vec<&str> = stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    for scene in SCENES {
        assert!(
            listed.contains(scene),
            "scene {scene:?} missing from --list-scenes output:\n{stdout}"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn renders_all_scenes_headlessly_and_bootstraps_app_data() {
    let root = temp_root();
    let app_data = root.join("LessLauncher");
    fs::create_dir_all(&root).unwrap();

    for scene in SCENES {
        let snap = root.join(format!("{scene}.png"));
        let snap_arg = snap.to_str().expect("temp snapshot path must be UTF-8");
        let output = run_bin(
            &[
                "--scene", scene, "--snap", snap_arg, "--size", "1360x860", "--scale", "1",
            ],
            &app_data,
        );
        assert!(
            output.status.success(),
            "scene {scene} exited with {:?}\nstdout:\n{}\nstderr:\n{}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
        assert_png(&snap, scene);
    }

    // The desktop startup bootstrap must create config + profile in app data.
    let config_path = app_data.join("launcher.json");
    let profile_path = app_data.join(PROFILE_FILE_NAME);
    assert!(config_path.is_file(), "missing {}", config_path.display());
    assert!(profile_path.is_file(), "missing {}", profile_path.display());

    let config = ConfigStore::new(&config_path).load().unwrap();
    let mut expected = LauncherConfig::default();
    expected.updates.last_seen_version = less_version::version().to_string();
    assert_eq!(config, expected);
    let profiles = ProfileStore::new(&profile_path).load().unwrap();
    assert_eq!(profiles, ProfileData::default());

    let _ = fs::remove_dir_all(&root);
}
