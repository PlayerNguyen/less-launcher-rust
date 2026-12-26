use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use less_error::{Error, Result};
use zip::ZipArchive;

fn open_zip(archive: &Path) -> Result<ZipArchive<File>> {
    let file = File::open(archive)?;
    ZipArchive::new(file).map_err(|error| Error::Other(format!("invalid update zip: {error}")))
}

/// Extracts the archive and returns `dest_dir/<entry_name>` when that file exists.
pub(super) fn extract_entry(archive: &Path, entry_name: &str, dest_dir: &Path) -> Result<PathBuf> {
    extract_zip(archive, dest_dir)?;
    let candidate = dest_dir.join(entry_name);
    if candidate.is_file() {
        return Ok(candidate);
    }
    Err(Error::NotFound(format!(
        "{entry_name} not found in update archive {}",
        archive.display()
    )))
}

/// Extracts every safe entry of the archive into `dest_dir`, preserving directories.
pub(super) fn extract_zip(archive: &Path, dest_dir: &Path) -> Result<()> {
    let mut zip = open_zip(archive)?;
    for index in 0..zip.len() {
        let mut entry = zip
            .by_index(index)
            .map_err(|error| Error::Other(format!("cannot read update zip: {error}")))?;
        let Some(relative) = entry.enclosed_name() else {
            continue;
        };
        let dest = dest_dir.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(&dest)?;
            continue;
        }
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut out = File::create(&dest)?;
        io::copy(&mut entry, &mut out)?;
    }
    Ok(())
}
