use std::fs;
use std::path::{Component, Path, PathBuf};

use less_error::{Error, Result};

pub(super) fn resolve_link_target(base_rel: &Path, link_rel: &str, target: &str) -> Result<()> {
    if target.is_empty()
        || target.starts_with('/')
        || target.starts_with('\\')
        || Path::new(target).is_absolute()
        || target.contains('\0')
    {
        return Err(Error::InvalidInput(format!(
            "unsafe runtime symlink target: {link_rel} -> {target}"
        )));
    }
    let parent = Path::new(link_rel).parent().unwrap_or_else(|| Path::new(""));
    let mut normalized = PathBuf::new();
    for component in parent.join(target).components() {
        match component {
            Component::Normal(part) => normalized.push(part),
            Component::CurDir => {}
            Component::ParentDir => {
                if !normalized.pop() {
                    return Err(Error::InvalidInput(format!(
                        "runtime symlink escapes root: {link_rel} -> {target}"
                    )));
                }
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(Error::InvalidInput(format!(
                    "unsafe runtime symlink target: {link_rel} -> {target}"
                )));
            }
        }
    }
    if !normalized.starts_with(base_rel) {
        return Err(Error::InvalidInput(format!(
            "runtime symlink escapes runtime directory: {link_rel} -> {target}"
        )));
    }
    Ok(())
}

pub(super) fn create_runtime_link(link_path: &Path, target: &str) -> Result<()> {
    if let Some(parent) = link_path.parent() {
        fs::create_dir_all(parent)?;
    }
    if link_path.symlink_metadata().is_ok() {
        let _ = fs::remove_file(link_path);
        let _ = fs::remove_dir_all(link_path);
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link_path)?;
    }
    #[cfg(windows)]
    {
        let resolved = link_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(target);
        let result = if resolved.is_dir() {
            std::os::windows::fs::symlink_dir(&resolved, link_path)
        } else {
            std::os::windows::fs::symlink_file(&resolved, link_path)
        };
        if result.is_err() && resolved.is_file() {
            fs::copy(&resolved, link_path)?;
        }
    }
    Ok(())
}
