use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use less_paths::AppPaths;

use super::*;
use crate::natives::{NativeArchive, extract_archive, validate_entry_path};
use crate::reporter::Reporter;

fn temp_root(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "less-launch-natives-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

fn make_zip(path: &Path, entries: &[(&str, &[u8])]) {
    let file = fs::File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    for (name, data) in entries {
        zip.start_file(*name, options).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn rejects_path_traversal_and_absolute_entries() {
    assert!(validate_entry_path("../evil.so").is_err());
    assert!(validate_entry_path("lib/../../evil.so").is_err());
    assert!(validate_entry_path("/etc/evil").is_err());
    assert!(validate_entry_path("lib\\evil.so").is_err());
    let ok = validate_entry_path("lib/natives/linux/x64/libfoo.so").unwrap();
    assert_eq!(ok, PathBuf::from("lib/natives/linux/x64/libfoo.so"));
}

#[test]
fn extracts_valid_files_and_honours_excludes() {
    let root = temp_root("ok");
    fs::create_dir_all(&root).unwrap();
    let jar = root.join("native.jar");
    make_zip(
        &jar,
        &[
            ("META-INF/MANIFEST.MF", b"manifest"),
            ("libfoo.so", b"binary"),
            ("nested/data.txt", b"data"),
        ],
    );
    let dest = root.join("out");
    fs::create_dir_all(&dest).unwrap();
    let cancel = AtomicBool::new(false);
    extract_archive(&jar, &dest, &["META-INF/".to_string()], &cancel).unwrap();
    assert_eq!(fs::read(dest.join("libfoo.so")).unwrap(), b"binary");
    assert_eq!(fs::read(dest.join("nested/data.txt")).unwrap(), b"data");
    assert!(!dest.join("META-INF/MANIFEST.MF").exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn zip_slip_archive_is_rejected_without_writing_outside() {
    let root = temp_root("slip");
    fs::create_dir_all(&root).unwrap();
    let jar = root.join("evil.jar");
    // Create a zip containing a traversal entry (zip writer allows raw names).
    make_zip(&jar, &[("../escaped.txt", b"evil")]);
    let dest = root.join("out");
    fs::create_dir_all(&dest).unwrap();
    let cancel = AtomicBool::new(false);
    let err = extract_archive(&jar, &dest, &[], &cancel).unwrap_err();
    assert!(err.to_string().contains("path traversal"));
    assert!(!root.join("escaped.txt").exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn extract_natives_stages_under_cache_tmp_and_installs() {
    let root = temp_root("stage");
    let paths = AppPaths::from_root(&root).unwrap();
    let jar = paths.cache_tmp_dir().join("native.jar");
    make_zip(&jar, &[("lib/a.so", b"native")]);
    let target = paths.natives_dir("inst-1").unwrap();
    let cancel = AtomicBool::new(false);
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut reporter = Reporter::new(tx, crate::LaunchPhase::Resources, crate::LaunchStage::Extracting);
    extract_natives(
        &paths,
        &[NativeArchive {
            path: jar,
            excludes: Vec::new(),
        }],
        &target,
        &cancel,
        &mut reporter,
    )
    .unwrap();
    assert_eq!(fs::read(target.join("lib/a.so")).unwrap(), b"native");
    let leftovers: Vec<_> = fs::read_dir(paths.cache_tmp_dir())
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("natives-"))
        .collect();
    assert!(leftovers.is_empty(), "staging directory was not cleaned up");
    let _ = fs::remove_dir_all(&root);
}
