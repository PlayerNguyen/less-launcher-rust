use std::fs;
use std::io::Write;
use std::path::Path;

use super::*;
use crate::asset::UpdateTarget;
use crate::test_support::TempDir;

fn write_zip(path: &Path, entries: &[(&str, &[u8])]) {
    let mut writer = zip::ZipWriter::new(fs::File::create(path).expect("create zip file"));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    entries.iter().for_each(|(name, bytes)| {
        writer.start_file(*name, options).expect("start zip entry");
        writer.write_all(bytes).expect("write zip entry");
    });
    writer.finish().expect("finish zip");
}

fn windows_archive(dir: &Path, payload: &[u8]) -> std::path::PathBuf {
    let archive = dir.join("update.zip");
    write_zip(&archive, &[("less-launcher.exe", payload)]);
    archive
}

#[test]
fn installs_windows_exe_and_keeps_backup() {
    let dir = TempDir::new("less-update-apply-win");
    let archive = windows_archive(dir.path(), b"new-binary");
    let current = dir.path().join("less-launcher.exe");
    fs::write(&current, b"old-binary").unwrap();
    let staging = dir.path().join("staging");

    let launch = install_update(&archive, &current, &staging, UpdateTarget::WindowsX64).unwrap();
    assert_eq!(launch, current);
    assert_eq!(fs::read(&current).unwrap(), b"new-binary");
    assert_eq!(
        fs::read(format!("{}.old", current.display())).unwrap(),
        b"old-binary"
    );

    cleanup_stale_backup(&current, UpdateTarget::WindowsX64);
    assert!(!dir.path().join("less-launcher.exe.old").exists());
}

#[test]
fn installs_macos_app_bundle_and_swaps_old_bundle() {
    let dir = TempDir::new("less-update-apply-mac");
    let archive = dir.path().join("update.zip");
    write_zip(
        &archive,
        &[
            (
                "Less Launcher.app/Contents/MacOS/less-launcher",
                b"new-mac-binary",
            ),
            ("Less Launcher.app/Contents/Info.plist", b"<plist/>"),
        ],
    );
    let current_app = dir.path().join("Less Launcher.app");
    let current_exe = current_app.join("Contents/MacOS/less-launcher");
    fs::create_dir_all(current_exe.parent().unwrap()).unwrap();
    fs::write(&current_exe, b"old-mac-binary").unwrap();
    fs::write(current_app.join("Contents/Info.plist"), b"old").unwrap();
    let staging = dir.path().join("staging");

    let launch = install_update(
        &archive,
        &current_exe,
        &staging,
        UpdateTarget::MacOsUniversal,
    )
    .unwrap();
    assert_eq!(launch, current_exe);
    assert_eq!(fs::read(&current_exe).unwrap(), b"new-mac-binary");
    assert_eq!(
        fs::read(current_app.join("Contents/Info.plist")).unwrap(),
        b"<plist/>"
    );
    let backup = dir.path().join("Less Launcher.app.old");
    assert_eq!(
        fs::read(backup.join("Contents/MacOS/less-launcher")).unwrap(),
        b"old-mac-binary"
    );

    cleanup_stale_backup(&current_exe, UpdateTarget::MacOsUniversal);
    assert!(!backup.exists());
}

#[test]
fn errors_when_archive_misses_expected_files() {
    let dir = TempDir::new("less-update-apply-missing");
    let archive = dir.path().join("update.zip");
    write_zip(&archive, &[("readme.txt", b"nothing")]);
    let current = dir.path().join("less-launcher.exe");
    let error = install_update(
        &archive,
        &current,
        &dir.path().join("staging"),
        UpdateTarget::WindowsX64,
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("less-launcher.exe"));

    let current_exe = dir.path().join("Other.app/Contents/MacOS/less-launcher");
    let error = install_update(
        &archive,
        &current_exe,
        &dir.path().join("staging-mac"),
        UpdateTarget::MacOsUniversal,
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains(".app"));
}

#[test]
fn ignores_unsafe_zip_entries() {
    let dir = TempDir::new("less-update-apply-unsafe");
    let archive = dir.path().join("update.zip");
    write_zip(
        &archive,
        &[("../escape.txt", b"bad"), ("less-launcher.exe", b"good")],
    );
    let current = dir.path().join("less-launcher.exe");
    let staging = dir.path().join("staging");
    install_update(&archive, &current, &staging, UpdateTarget::WindowsX64).unwrap();
    assert!(!dir.path().join("escape.txt").exists());
    assert_eq!(fs::read(&current).unwrap(), b"good");
}
