use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use less_error::{Error, Result};

use crate::error::{check_cancelled, io_context};

use super::path::validate_entry_path;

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
