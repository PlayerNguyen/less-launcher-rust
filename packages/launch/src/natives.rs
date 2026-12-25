//! Safe extraction of native library jars into a per-instance natives directory.
//!
//! Extraction stages under `<root>/cache/tmp`, rejects zip-slip/traversal entries, honours
//! `extract.exclude` prefixes and swaps the staged directory into place atomically.

use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use less_error::{Error, Result};
use less_minecraft::{LibraryKind, ResolvedVersion};

use crate::error::{check_cancelled, io_context};
use crate::model::LaunchStage;
use crate::paths::{AppPaths, safe_join};
use crate::reporter::Reporter;

/// One native jar to extract into the natives directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeArchive {
    pub path: PathBuf,
    pub excludes: Vec<String>,
}

/// Collects the native jars and extraction rules from a resolved version.
pub fn native_archives(resolved: &ResolvedVersion, root: &Path) -> Result<Vec<NativeArchive>> {
    let mut archives = Vec::new();
    for library in &resolved.libraries {
        if !matches!(library.kind, LibraryKind::Native { .. }) {
            continue;
        }
        let path = safe_join(root, &library.relative_path)?;
        archives.push(NativeArchive {
            path,
            excludes: library.extract_excludes.clone(),
        });
    }
    Ok(archives)
}

/// Extracts all native archives into `target`, staging under `<root>/cache/tmp`.
pub fn extract_natives(
    paths: &AppPaths,
    archives: &[NativeArchive],
    target: &Path,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<()> {
    if archives.is_empty() {
        // Still ensure an empty natives directory exists so `-Djava.library.path` is valid.
        fs::create_dir_all(target)?;
        return Ok(());
    }
    reporter.set_stage(LaunchStage::Extracting, true);
    reporter.emit(true);
    let staging = paths.scratch_path("natives");
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    fs::create_dir_all(&staging)?;
    let result = (|| -> Result<()> {
        for archive in archives {
            check_cancelled(|| cancel.load(Ordering::SeqCst))?;
            extract_archive(&archive.path, &staging, &archive.excludes, cancel)?;
        }
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        reporter.set_stage(LaunchStage::Installing, true);
        reporter.emit(true);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        if target.exists() {
            fs::remove_dir_all(target)
                .map_err(|err| io_context("cannot replace natives directory", target, &err))?;
        }
        fs::rename(&staging, target)
            .map_err(|err| io_context("cannot install natives into", target, &err))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }
    result
}

/// Extracts one jar archive, rejecting unsafe entry paths.
pub fn extract_archive(
    archive_path: &Path,
    dest: &Path,
    excludes: &[String],
    cancel: &AtomicBool,
) -> Result<()> {
    let file = fs::File::open(archive_path)
        .map_err(|err| io_context("cannot open native archive", archive_path, &err))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|err| {
        Error::Other(format!(
            "invalid native archive {}: {err}",
            archive_path.display()
        ))
    })?;
    for index in 0..zip.len() {
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        let mut entry = zip
            .by_index(index)
            .map_err(|err| Error::Other(format!("cannot read native entry: {err}")))?;
        let name = entry.name().to_string();
        let relative = validate_entry_path(&name)?;
        if is_excluded(&name, excludes) {
            continue;
        }
        let out_path = dest.join(&relative);
        if entry.is_dir() || name.ends_with('/') {
            fs::create_dir_all(&out_path)?;
            continue;
        }
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut out = fs::File::create(&out_path)
            .map_err(|err| io_context("cannot create native file", &out_path, &err))?;
        let mut buffer = [0u8; 64 * 1024];
        loop {
            check_cancelled(|| cancel.load(Ordering::SeqCst))?;
            let read = entry.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            out.write_all(&buffer[..read])?;
        }
        out.flush()?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Some(mode) = entry.unix_mode() {
                let _ = fs::set_permissions(&out_path, fs::Permissions::from_mode(mode));
            }
        }
    }
    Ok(())
}

/// Validates a zip entry path and returns a safe relative path.
///
/// Rejects absolute paths, drive prefixes, `..`, backslash traversal and NUL bytes. This protects
/// against zip-slip attacks from malicious jars.
pub fn validate_entry_path(name: &str) -> Result<PathBuf> {
    if name.is_empty() || name.contains('\0') || name.contains('\\') {
        return Err(Error::InvalidInput(format!(
            "unsafe native archive entry: {name:?}"
        )));
    }
    let path = Path::new(name);
    if path.is_absolute() {
        return Err(Error::InvalidInput(format!(
            "absolute native archive entry: {name}"
        )));
    }
    let mut relative = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => relative.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(Error::InvalidInput(format!(
                    "path traversal in native archive entry: {name}"
                )));
            }
        }
    }
    if relative.as_os_str().is_empty() {
        return Err(Error::InvalidInput(format!(
            "empty native archive entry: {name:?}"
        )));
    }
    Ok(relative)
}

fn is_excluded(name: &str, excludes: &[String]) -> bool {
    let normalized = name.trim_start_matches('/');
    excludes.iter().any(|exclude| {
        let exclude = exclude.trim_start_matches('/');
        if exclude.is_empty() {
            return false;
        }
        normalized == exclude
            || normalized.starts_with(exclude)
            || normalized
                .strip_prefix(exclude.trim_end_matches('/'))
                .is_some_and(|rest| rest.starts_with('/'))
    })
}

/// Reads the native test helper (also used by integration tests).
#[cfg(test)]
mod tests {
    use super::*;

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
        let mut reporter = Reporter::new(tx, crate::LaunchPhase::Resources, LaunchStage::Extracting);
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
}
